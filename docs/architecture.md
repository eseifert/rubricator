# Architecture of rubricator

This document explains how rubricator works and why it works that way: the problem it solves, the concepts it is built on, the hard parts, and the trade-offs behind each decision. [design.md](design.md) is the short version; [format.md](format.md) describes the data format of the lexers; [performance.md](performance.md) has the figures.

## The problem

rubricator splits source code into tokens of [Pygments](https://pygments.org)' token types, exactly as Pygments' lexers do. Tools that highlight code as Pygments does (and as docutils and Sphinx do with it) can then use Pygments' style sheets, and their output does not change when they switch.

Pygments is written in Python and its lexers are, for the most part, tables of regular expressions that Python's `re` module runs. That makes it flexible and slow, and on some input very slow: a regular expression that backtracks can take quadratic or exponential time, and a few of Pygments' lexers do on input made for it. rubricator sets itself four goals at once:

1. **The same tokens.** Not similar tokens: identical ones, for every input, as far as Pygments itself is deterministic.
2. **Speed.** About a hundred times as fast as Pygments, on one core.
3. **Safety.** Time linear in the length of the code on any input, no panics, no `unsafe` code, so that untrusted code can be highlighted.
4. **Small to ship.** No dependencies at run time, no regular expression engine, and a binary small enough to embed.

The first goal rules out writing the lexers again by hand (there are about 600, and they change with Pygments). The second and third rule out running Pygments' regular expressions with a backtracking engine. What is left is to *compile* Pygments' lexers: to take their rules as data and turn them into something that gives the same answers without backtracking.

```mermaid
flowchart LR
    P["Pygments' lexers<br/>(Python classes)"] -->|"scripts/snapshot.py"| G["Snapshots<br/>grammars/NAME.toml"]
    O["Overrides<br/>grammars/NAME.override.toml"] --> GEN
    G --> GEN["Generator<br/>rubricator-gen"]
    GEN -->|"automata, actions"| D["Data<br/>generated/NAME.bin"]
    H["Hand-written parts<br/>src/custom"] --> L
    D -->|"embedded"| L["Library<br/>rubricator"]
    L -->|"tokens"| U["Hosts<br/>(rstx, ...)"]
```

## Pygments' model of a lexer

Most of Pygments' lexers are `RegexLexer`s. A `RegexLexer` has *states*, and each state has an ordered list of *rules*. A rule is a regular expression and an *action*: the token type of what it matched (or, with `bygroups`, a token type per group), and a change of the *stack of states* (push a state, pop one or more). The lexer starts in the state `root`, with the stack `[root]`.

At each position, the lexer tries the rules of the state on top of the stack in order, and the first rule whose regular expression matches there (as Python's `re.match` does: anchored at the position) wins. Its tokens are emitted, the stack changes, and the lexer goes on where the match ended. If no rule matches, a line end resets the stack to `[root]` and anything else becomes an error token of one character.

```mermaid
stateDiagram-v2
    direction LR
    [*] --> root
    root --> root: name, number, operator ...
    root --> dqs: rule for a double quote, push dqs
    dqs --> dqs: escape, string text
    dqs --> root: closing quote, pop
    root --> fromimport: from (push)
    fromimport --> root: import (pop)
```

The model has extensions that matter for rubricator:

- **`using`** lexes the match (or a group of it) with another lexer, or with the same lexer from another state: HTML lexes `<script>` with the JavaScript lexer.
- **`default`** is a rule that matches nothing and only changes the stack.
- **Callbacks** are Python functions in place of an action. Most are Pygments' helpers (`bygroups`, `using`); some are code of a lexer of its own (reStructuredText's code blocks, Ruby's here-documents).
- **`ExtendedRegexLexer`** passes a *context* to its callbacks, which may move the position and change the stack themselves. YAML tracks indentation this way.
- **`DelegatingLexer`** lexes with one lexer, then lexes what that one marked as "other" with a second lexer (templates in HTML).
- **`do_insertions`** splices tokens of one lexer into the token stream of another (console sessions: prompts from one, the code from Python).
- A few lexers are **hand-written Python** (`get_tokens_unprocessed` of their own): JSON, Makefile, sessions.

The tokens are what Pygments yields, then joined as docutils joins them: adjacent tokens of the same type become one, and the line end Pygments adds at the end goes again.

## Snapshots: Pygments' rules as data

Pygments builds a lexer's rules when its class is first used: it expands `include`s, resolves `inherit`, turns `words(...)` into regular expressions, and makes the states that `combined(...)` asks for. rubricator does not reimplement this. A script imports the Pygments version that the project pins and writes these *processed* rules of each lexer to a TOML file in the repository (`grammars/NAME.toml`), with the regular expressions as Pygments has them, in Python's syntax.

This has two benefits beyond saving work. The snapshots are reviewable: a Pygments update shows as a diff of rules. And they separate the two halves of the project: everything after the snapshots is pure Rust and needs no Python.

Where a lexer does more in Python than its rules say, an *override* file next to its snapshot, written by hand, names Rust code for it (`src/custom`): a *filter* of the tokens (C and C++ make known type names `Keyword.Type`, PHP and Lua mark builtins), *callbacks* with the context they share, or a whole lexer. The override also asks the snapshot script for the lists of words and the regular expressions that this Python code uses, which the generator then compiles too.

The trade-off is that hand-written parts must be kept in step with Pygments by hand. The snapshots keep this visible: a callback that changes in Pygments usually comes with a changed rule, and the fixtures (below) catch the rest.

## From Python's regular expressions to automata

This is the heart of rubricator, and the hardest part.

### The challenge: backtracking semantics without backtracking

A deterministic finite automaton (DFA) matches in one pass over the text, a constant amount of work per character, with no backtracking: exactly what speed and linear time need. But a DFA naturally answers "is there a match, and how long is the longest one?", while Python's `re` answers a different question: "which match does my backtracking search find first?" The two differ:

- **Alternatives are ordered.** `if|ifdef` matches `if` in `ifdef`, though `ifdef` is longer.
- **Rules are ordered.** The first rule of a state that matches wins, even if a later rule would match more.
- **Repeats are greedy or lazy**, and a lazy repeat stops at the first chance: `/\*.*?\*/` ends at the first `*/`.
- **Lookarounds** test what comes before or after the position without consuming it: `(?<=\.)`, `(?!\w)`, `(?=\s*\()`.
- **Backreferences** match what a group matched earlier: Rust's raw strings `r#"..."#`, the end of a here-document. No regular language has them.
- **Groups** must have the positions backtracking gives them, for `bygroups`.

rubricator's generator parses each pattern as Python's `re` parses it (its syntax, flags and character classes, including Python's notion of case folding and of `\w` and `\s` in Unicode) and builds one automaton per state, over all the rules of the state, that finds exactly the rule and the match end that Python's backtracking would find.

```mermaid
flowchart TD
    R["Rules of a state<br/>(Python regular expressions)"] --> PA["Parse as Python's re does<br/>syntax, flags, classes, case folding"]
    PA --> RW["Rewrites that keep the result<br/>(guards for lookbehinds)"]
    RW --> N["Nondeterministic automaton<br/>threads in the order re tries them"]
    N --> SC["Ordered subset construction<br/>(leftmost-first, looks as tests)"]
    SC --> M["Merge equivalent states"]
    M --> T["Tables: leaves, rows, decision trees"]
    SC -.->|"too large"| GT["Gate the largest rules<br/>(checked by a backtracking matcher)"]
    GT --> N
```

### Ordered threads

The nondeterministic automaton (a Thompson construction) is built so that its *threads* are in the order Python would try them: alternatives left to right, greedy repeats "once more" before "stop", lazy repeats the other way round, and the rules of the state in their order. The deterministic automaton is made by an *ordered subset construction*: each of its states is a list of threads in priority order, not a set. When the thread of highest priority reaches the end of a rule, that rule matches, and the threads of lower priority after it are dropped; threads of higher priority that are still running may yet win with a match that ends later.

A consequence is that the automaton often knows a match only *one character late*: it must see the next character to know that no thread of higher priority goes on. A state of the automaton therefore records the rule that matched *before its last character* (a *delayed* match), and the automaton runs until no thread is left, remembering the best match so far. This costs no backtracking: the text is read once, and the last match recorded is the answer.

```mermaid
flowchart LR
    S0(("start")) -->|"i"| S1(("i"))
    S1 -->|"f"| S2(("if<br/>rule 1 matched"))
    S2 -->|"d"| S3(("ifd<br/>still rule 1"))
    S2 -->|"other letter"| S4(("rule 2 only"))
    S3 -->|"e, f"| S5(("ifdef<br/>rule 1 wins"))
    S0 -->|"other letter"| S4
    S4 -->|"letter"| S4
```

The figure shows the idea for a state with two rules, `if|ifdef` (rule 1) and `[a-z]+` (rule 2): after `if`, rule 1 has matched, but the automaton goes on, because the thread for `ifdef` has higher priority than stopping; rule 2 is behind both and can only win where rule 1 is out.

### Classes of characters

Patterns tell apart far fewer characters than Unicode has. The generator groups characters into *atoms*, classes that no pattern of a state tells apart (for Python's root state, about 80). The automaton has a transition per atom, not per character. An ASCII character finds its atom in a table of 128 bytes; any other character by a search in a sorted list of runs.

### Lookarounds

Lookarounds are where a DFA and backtracking differ most, and the generator handles them in three ways, from cheap to expensive:

```mermaid
flowchart TD
    LA["A lookaround or assertion"] --> Q1{"One character<br/>before or after?"}
    Q1 -->|"yes"| IN["Inside the automaton:<br/>the class of the previous character<br/>is part of the state; the next character<br/>is read anyway (one character late)"]
    Q1 -->|"no"| Q2{"A few short sequences<br/>of characters?"}
    Q2 -->|"yes"| SEQ["Tested as sequences<br/>(ahead of or behind the position)"]
    Q2 -->|"no"| AUT["An automaton of its own,<br/>run where the test is needed"]
    SEQ --> TR["Tests sit in decision trees<br/>between states of the automaton"]
    AUT --> TR
```

A test is made *where the automaton needs it*, not at every position: the automaton's states are decision trees whose inner nodes are tests, and a test is placed at the first step where its outcome changes what happens next. Tests that are only needed after some character are deferred to the transitions on that character. This matters a lot in practice: JavaScript's lexer became about 65% faster when its lookahead tests moved to the transitions that need them.

The generator also rewrites a rule where that saves tests: a rule that starts with long lookbehinds followed by a short pattern `R` is matched as `(?=R)` first, which holds or fails cheaply, then the lookbehinds. Ruby's rule for regular expression literals tests twenty lookbehinds (`(?<=\.gsub\s)`, ...) after every space; with the guard, only where a `/` follows. That made Ruby's lexer three and a half times as fast.

### Gates: where automata cannot go

Two kinds of rules do not fit into a DFA:

- **Rules with backreferences** match languages that are not regular.
- **Some rules make the automaton too large.** C's rule for a function definition (a type, a name, a parameter list, comments anywhere, then `{`) has so many ways to interleave with the other rules of the state that its automaton would grow past any reasonable size; even alone, it has more than twenty thousand states.

Such a rule becomes a *gate*: the automaton of the state has a prefix of the rule in its place (as much of it as fits, or what comes before the first backreference). If the automaton finds the gate, a backtracking matcher checks the whole rule as Python's `re` would; if that fails, an automaton of the rules after it goes on. The backtracking matcher takes steps from the same budget as everything else (see *Linear time*), so it cannot run away; it skips ways that would fail at their first character, which makes it cheap where it is called.

### Groups

The automaton finds the rule and the end of its match, but `bygroups` needs the position of each group. Groups are found afterwards, from the match alone, by the cheapest method that is exact:

```mermaid
flowchart TD
    M["A rule with groups matched<br/>from start to end"] --> L{"Fixed widths, runs of a set,<br/>at most one rest?"}
    L -->|"yes"| LAY["Layout: positions follow<br/>from the bounds of the match"]
    L -->|"no"| B{"Short match?<br/>(steps × length small)"}
    B -->|"yes"| BB["Bounded backtracking:<br/>Python's order, never a step<br/>at a position twice"]
    B -->|"no"| PIKE["Pike VM: all threads in step,<br/>stops once the groups are settled"]
    G["A gate"] --> MARKS["Groups from the backtracking<br/>matcher that checked it"]
```

Most rules with groups are a *layout*: `(def)(\s+)` or `([rR]?)(")` has pieces of fixed width and runs of characters whose ends follow from the match, so no matching is needed. The others go to a backtracking matcher that marks each step at each position it has tried (it never tries one twice, which keeps it linear), or, for long matches, to a Pike VM that runs all threads in step.

## Tables and data

### The tables of an automaton

An automaton has *leaves* (its states proper) and *tree nodes* (tests). A leaf has the rule it matched before its last character, the rule that matches if the text ends there, and its transitions: one next state per atom. Stored naively, that is a full row per leaf, and lexers with long keyword lists have thousands of leaves.

```mermaid
flowchart LR
    S["Leaf s, atom a"] --> H{"s hot?"}
    H -->|"plain"| PL["Tight loop:<br/>dense row only"]
    H -->|"hot"| DR["Dense row of s,<br/>entry a"]
    H -->|"cold"| EX{"a is the<br/>exception?"}
    EX -->|"yes"| TO["The exception's<br/>next state"]
    EX -->|"no"| SR["Shared row + a"]
    S --> ST{"Characters that<br/>stay in s?"}
    ST -->|"yes"| SK["Skip them in a<br/>tight pass first"]
```

The layout of the tables follows from how they are used:

- **Shared rows with an exception.** Most leaves of a keyword trie have the same row except for one character. A leaf has the row of a shared table plus at most one exception, which keeps the tables of keyword lists small.
- **Hot leaves have dense rows.** The leaves near the start of a token (found breadth first from the start) run most; they get rows of their own, laid out a power of two apart so that finding a row is a shift.
- **Plain leaves first.** Hot leaves that record no match and have no characters that lead back to themselves are stepped through in the tightest loop the engine has.
- **Skipping.** A leaf that most characters lead back to (identifiers, whitespace, string contents, comments) has a table of those bytes, and the engine skips them in one pass instead of stepping.
- **Terminal leaves last.** Leaves that lead nowhere end the run without another step.

Equivalent states are merged (Moore minimization), and states are numbered so that the most important questions ("is it plain? is it terminal?") are comparisons of the number.

### A lexer as data

The generator writes each lexer as data: its automata, the programs of its rules with groups, its looks, and, per state, how it finds its rule and what each rule does. Hand-written filters, callbacks and contexts, and other lexers, are named, not linked. The format ([format.md](format.md)) uses varints and writes "none" as zero; after a short header, the whole is compressed with a small LZ77 (the rows of automata repeat much of each other), which takes the data of all lexers to about a quarter.

```mermaid
flowchart TD
    subgraph blob["NAME.bin"]
        HD["RBLX, version"]
        subgraph z["compressed"]
            NM["names, filter, context"]
            TK["token types"]
            WD["word lists"]
            CS["sets and classes of characters"]
            AU["automata"]
            PR["programs for groups"]
            LK["looks"]
            STS["states: automaton, gates,<br/>default rule, actions"]
            PT["patterns for hand-written parts"]
        end
    end
```

This was not the first design. The history explains the trade-off:

| | Lexers as Rust code | Tables as Rust statics | Data (now) |
|---|---|---|---|
| How | a `match` arm per state of each automaton | the automata as `static` tables, one loop runs them | a binary format, decoded when first used |
| Build of the library | minutes | 15 seconds | 2 seconds |
| Binary (all lexers) | large | 8.2 MB | 2.0 MB |
| Speed | fast | fastest: tables are constants in each state's loop | 0 to 30% slower than tables, by language |
| Loading at run time | no | no | yes |

Tables as statics let the compiler specialize the loop for each state, with every address and size a constant; that is what the data version gives up. In return, the library is a quarter of the size, builds in seconds, and a lexer can come from a file. With hundreds of lexers to come, size and build time won.

## The library at run time

### Finding a lexer

A *registry* (generated) lists the lexers, each behind its Cargo feature, by Pygments' names and aliases; it also knows Pygments' file name patterns and MIME types. A lexer is one of four kinds: Pygments' plain-text lexer, data, hand-written, or delegating to two others.

```mermaid
sequenceDiagram
    participant Host
    participant Lexer
    participant Data as Data (OnceLock)
    participant Interp as Interpreter
    Host->>Lexer: Lexer::by_name("python")
    Host->>Lexer: highlight(code)
    Lexer->>Lexer: prepare the text as Pygments does
    Lexer->>Data: grammar()
    alt first use
        Data->>Data: decompress, decode, check
    end
    Data-->>Lexer: &Grammar
    Lexer->>Interp: lex(grammar, text)
    Interp-->>Lexer: tokens, joined as docutils joins them
    Lexer-->>Host: Highlighted
```

The data of a lexer is decoded once, the first time it is used, behind a `OnceLock`: an unused lexer costs only its compressed bytes. Decoding takes at most a few milliseconds.

### The interpreter

One interpreter runs every lexer from its data: it follows Pygments' `RegexLexer.get_tokens_unprocessed` (and the extended version) over the states of the grammar.

```mermaid
flowchart TD
    S["Top of the stack: state"] --> F{"Budget left?"}
    F -->|"no"| TXT["Rest of the text as one plain token"]
    F -->|"yes"| SC{"Next character rules out<br/>all but the default rule?"}
    SC -->|"yes"| DEF["Default rule: change the stack"] --> S
    SC -->|"no"| RUN["Run the state's automaton"]
    RUN --> GA{"A gate?"}
    GA -->|"yes"| BT["Check it by backtracking,<br/>else the rules after it"]
    GA -->|"no"| R
    BT --> R{"Rule found?"}
    R -->|"no"| NM["No match: line end resets the stack,<br/>else an error token"] --> S
    R -->|"a token, no stack change"| TOK["Emit the token"] --> RUN
    R -->|"other action"| ACT["Groups, using, callbacks,<br/>then pops and pushes"] --> S
```

Two details carry most of its speed:

- **Staying in a state.** Most tokens leave the stack as it is. The interpreter runs a state's automaton again and again while the state stays, and the rules that only give a token (most of them) take it from a table of the state instead of going through their actions.
- **Not entering states that would be left at once.** Many states end with Pygments' `default('#pop')`: JavaScript enters `slashstartsregex` after an operator, which nearly always matches nothing and leaves again. Where the rules before the default one all need a character that is not next, the generator knows it from their patterns, and the push is skipped.

The cost that remains, compared with the tables as statics, is a fixed amount of work per token: the interpreter reads from data what was a constant in specialized code. Lexers with short tokens and frequent changes of state (TeX, JavaScript, YAML) feel it most.

### Hand-written parts

Callbacks, filters and contexts are Rust functions, found by name when the data is decoded. A callback gets one value with everything it may need: the match and its groups, the text, the position and the stack (which an `ExtendedRegexLexer`'s callbacks change), the context, and the values its Python closure had. Ruby's here-document callback runs the interpreter again on the rest of the line, with the same context, as Pygments' does.

```mermaid
sequenceDiagram
    participant I as Interpreter
    participant C as Callback (Rust)
    participant X as Context (YAML indentation)
    I->>C: call with the match, groups, position, stack, context, args
    C->>X: read and update the levels of indentation
    C-->>I: tokens emitted, position moved, stack changed
    I->>I: go on from the new position and state
```

### Lexers that use lexers

`using` lexes a part of the match with another lexer, one level deeper; nesting has a limit (32 levels), beyond which the text is plain. Delegating lexers and sessions put tokens of several lexers together as Pygments' `do_insertions` does: the code is collected into one text, lexed in one go, and the other tokens are spliced back in where they were.

```mermaid
flowchart LR
    T["html+django text"] --> DJ["Django lexer"]
    DJ -->|"template tokens"| OUT["Tokens"]
    DJ -->|"tokens of type Other"| CODE["Collected HTML"]
    CODE --> HT["HTML lexer"]
    HT -->|"spliced back in place"| OUT
```

### Loading lexers at run time

Because a lexer is data, a host can leave lexers out of its build and load their data when needed (`LoadedLexer::from_bytes`). The data must be of the same version of rubricator, and may only name hand-written parts and lexers that are built in.

## Safety

Highlighting untrusted code safely is a goal, not an afterthought. It rests on four layers:

```mermaid
flowchart TD
    A["No unsafe code<br/>(forbidden in the workspace)"] --> B["No panics<br/>(no indexing or unwrap in library code;<br/>every access to a table is checked)"]
    B --> C["Linear time<br/>(a budget of steps per byte of code)"]
    C --> D["Data checked when decoded<br/>(format, names, memory, no loops)"]
    D --> E["Verified: fixtures, corpora,<br/>hostile input, fuzzing"]
```

### Linear time

Automata read each character once, but a lexer runs an automaton at every token, and an automaton may read ahead before it knows the match (an unclosed string or comment is read to the end of the text, then the match turns out to be short). Repeated at every position, that is quadratic; Pygments does this on some input. rubricator counts the steps of its automata, matchers and lookarounds against a budget of 64 steps per byte of code (plus a constant). When the budget is used up, the rest of the code becomes one plain token. Real code uses a small fraction of it; a test feeds every lexer units of hostile input (unclosed quotes, comments, here-documents, repeated thousands of times) and checks that time grows linearly.

The trade-off: on input made to exhaust the budget, the tail of the code is not highlighted. That is a deliberate choice of bounded time over completeness.

### Untrusted data

Since data can come from a file, decoding is a security boundary. It checks the format, that every name (token types, hand-written parts, other lexers) exists, and that the decision trees and lookarounds cannot test themselves again in a circle (which would never end). It limits what the data may decompress to and what the decoded tables may take, so that a small file cannot ask for gigabytes. Everything else is safe by construction: every access is bounds-checked, and the budget bounds the time. Data that passes the checks but is wrong gives wrong tokens, never a panic or a hang.

## Verification

"The same tokens as Pygments" is only as good as its checking:

```mermaid
flowchart LR
    PY["Pinned Pygments"] -->|"generates"| FX["Fixtures: samples, real files,<br/>corner cases per lexer"]
    FX --> CI["CI: tokens identical"]
    PY -->|"tokens of"| CO["Large corpora<br/>(CPython, Go, Linux, ...)"]
    CO --> DIFF["Differential check<br/>(outside CI)"]
    HOS["Hostile input"] --> LIN["Linear-time test"]
    FZ["Fuzzing: highlight, lookups,<br/>hand-written parts, data"] --> CI
```

- **Fixtures** (in the repository, generated with the pinned Pygments): sample files, real source files and snippets made of each grammar's own corner cases, with Pygments' tokens; CI checks that regenerating them changes nothing, and that rubricator's tokens are identical.
- **Corpora** outside CI: the standard libraries of CPython and Go, the Linux kernel, the JDK, Node.js, Boost, crates and more, more than 84,000 files, compared with Pygments token for token before changes that could affect the tokens.
- **Hostile input** for linear time, and **fuzzing** of highlighting, lookups, the hand-written parts and the loading of data.

## Performance

Performance work on rubricator is measured in cycles and instructions per byte (with `perf` and `callgrind`), not wall time, which varies too much on a laptop. Three lessons shaped the design:

- **The cost is per token, not per character.** Characters are cheap: a tight loop, a table lookup each, and long runs skipped in one pass. A token costs the start of a run, the end of a match, the dispatch of the rule and the push of the token. Languages with short tokens are slower in bytes per second.
- **Grammar shapes matter more than engine tweaks.** The largest gains came from where Pygments' rules make the automaton do needless work: lookahead tests at every position, lookbehinds tested before what follows them, states entered only to be left, rules that send common code through the backtracking matcher.
- **Specialized code is faster than data, but not by much.** Tables as constants in a loop per state were up to 30% faster than the interpreter for some languages and about the same for others; data won on size, build time and flexibility.

[performance.md](performance.md) has the figures by language and against Pygments, tree-sitter and syntect.

## Trade-offs at a glance

| Decision | Gained | Given up |
|---|---|---|
| Compile Pygments' rules, do not port lexers | exactly Pygments' tokens; all lexers from one generator | a generator that must model Python's `re` exactly |
| Snapshots of processed rules in the repository | reviewable updates, no Python at build time | regenerating when Pygments changes |
| Automata with ordered threads | linear time, no backtracking | a complex construction; some rules need gates |
| Gates with a budgeted backtracking matcher | rules with backreferences and huge rules work | those rules cost more |
| A budget of steps | linear time on any input | on hostile input, the tail is plain text |
| Lexers as compressed data | a quarter of the size, builds in seconds, loading at run time | 0 to 30% speed against specialized code |
| Hand-written parts in Rust | callbacks, filters and whole lexers Pygments writes in Python | kept in step with Pygments by hand |
