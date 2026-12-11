# Architecture of rubricator

How rubricator works and why: the problem, the concepts it is built on, the hard parts, and the trade-offs behind each decision.

| Document | Content |
|---|---|
| [design.md](design.md) | the design in short |
| this document | the design at length |
| [format.md](format.md) | the data format of the lexers |
| [performance.md](performance.md) | the figures |

## The problem

rubricator splits source code into tokens of [Pygments](https://pygments.org)' token types, exactly as Pygments' lexers do, so that tools can highlight as Pygments (and docutils and Sphinx with it) does, with Pygments' style sheets.

Pygments itself:

- is written in Python; its lexers are mostly tables of regular expressions that Python's `re` runs;
- is flexible, but slow;
- can take quadratic or exponential time on some input, because backtracking regular expressions do.

rubricator's goals, all at once:

| Goal | Meaning |
|---|---|
| The same tokens | identical ones, for every input, as far as Pygments is deterministic |
| Speed | about a hundred times as fast as Pygments, on one core |
| Safety | linear time on any input, no panics, no `unsafe` code: untrusted code can be highlighted |
| Small to ship | no dependencies at run time, no regular expression engine, a small binary |

What follows from the goals:

- **Same tokens** rules out writing about 600 lexers again by hand, and keeping them in step with Pygments.
- **Speed and safety** rule out running Pygments' regular expressions with a backtracking engine.
- What is left is to **compile** Pygments' lexers: take their rules as data and turn them into something that gives the same answers without backtracking.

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

Most of Pygments' lexers are `RegexLexer`s:

- A lexer has **states**; each state has an ordered list of **rules**.
- A rule is a regular expression and an **action**: the token type of the match (or, with `bygroups`, one per group) and a change of the **stack of states** (push, pop).
- The lexer starts with the stack `[root]`.
- At each position, it tries the rules of the state on top of the stack in order; the **first rule that matches** there (anchored, as `re.match`) wins.
- The rule's tokens are emitted, the stack changes, and the lexer goes on where the match ended.
- Where no rule matches, a line end resets the stack to `[root]`; any other character becomes an error token.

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

Extensions of the model that rubricator must support:

| Extension | What it does | Example |
|---|---|---|
| `using` | lexes the match (or a group) with another lexer, or the same one from another state | `<script>` in HTML with the JavaScript lexer |
| `default` | a rule that matches nothing and only changes the stack | JavaScript's `slashstartsregex` |
| Callbacks | Python code in place of an action | reStructuredText's code blocks, Ruby's here-documents |
| `ExtendedRegexLexer` | callbacks get a context, move the position and change the stack themselves | YAML's indentation |
| `DelegatingLexer` | lexes with one lexer, then what it marked as "other" with a second | templates in HTML |
| `do_insertions` | splices tokens of one lexer into another's stream | console sessions: prompts, then Python code |
| Hand-written lexers | Python code of their own | JSON, Makefile, sessions |

The tokens are joined as docutils joins them: adjacent tokens of the same type become one, and the line end that Pygments adds at the end goes again.

## Snapshots: Pygments' rules as data

Pygments builds a lexer's rules when its class is first used. rubricator does not reimplement this; a script imports the pinned Pygments and writes the *processed* rules of each lexer to `grammars/NAME.toml`:

- `include`s expanded, `inherit` resolved;
- `words(...)` turned into regular expressions;
- the states that `combined(...)` makes;
- the regular expressions as Pygments has them, in Python's syntax.

Why snapshots:

- **Reviewable:** a Pygments update shows as a diff of rules.
- **A clean cut:** everything after the snapshots is Rust and needs no Python.

Where a lexer does more in Python than its rules say, an **override** (`grammars/NAME.override.toml`, written by hand) names Rust code for it:

| Override | Example |
|---|---|
| a filter of the tokens | C and C++ make known type names `Keyword.Type`; PHP and Lua mark builtins |
| callbacks, with their shared context | Ruby's here-documents, YAML's indentation |
| a whole lexer | JSON, Makefile, sessions |
| words and patterns for that code | C's type names, the Makefile's patterns |

Trade-off: hand-written parts must follow Pygments by hand. The snapshots keep changes visible, and the fixtures catch the rest.

## From Python's regular expressions to automata

The heart of rubricator, and the hardest part.

### The challenge: backtracking semantics without backtracking

A deterministic finite automaton (DFA) reads each character once, with no backtracking: exactly what speed and linear time need. But a DFA answers a different question than Python's `re`:

| A DFA naturally finds | Python's `re` finds |
|---|---|
| whether there is a match, and its longest end | the match its backtracking search reaches first |

Where they differ:

- **Ordered alternatives:** `if|ifdef` matches `if` in `ifdef`, though `ifdef` is longer.
- **Ordered rules:** the first rule of a state that matches wins, even if a later one matches more.
- **Greedy and lazy repeats:** `/\*.*?\*/` ends at the first `*/`.
- **Lookarounds** test text before or after without consuming it: `(?<=\.)`, `(?!\w)`, `(?=\s*\()`.
- **Backreferences** match what a group matched earlier (Rust's raw strings `r#"..."#`, here-documents); no regular language has them.
- **Groups** must have the positions backtracking gives them, for `bygroups`.

The generator parses each pattern exactly as `re` does (syntax, flags, Unicode classes, Python's case folding, its `\w` and `\s`) and builds one automaton per state, over all its rules, that finds the rule and match end Python's backtracking finds.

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

- The nondeterministic automaton (a Thompson construction) keeps its **threads in the order Python tries them**: alternatives left to right, a greedy repeat's "once more" before "stop" (lazy: the other way round), the rules of the state in order.
- The **ordered subset construction** makes each state of the DFA a *list* of threads in priority order, not a set.
- When the highest thread reaches the end of a rule, that rule matches; threads below it are dropped; threads above it may still win with a later end.
- So a match is often known **one character late**: a state records the rule matched *before its last character* (a delayed match), and the automaton runs until no thread is left, keeping the best match so far.
- No backtracking: the text is read once, and the last match recorded is the answer.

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

The figure: rule 1 is `if|ifdef`, rule 2 is `[a-z]+`. After `if`, rule 1 has matched, but the automaton goes on: the thread for `ifdef` ranks above stopping. Rule 2 ranks below both.

### Classes of characters

- Patterns tell apart far fewer characters than Unicode has.
- The generator groups characters into **atoms**: classes no pattern of the state tells apart (Python's root state has about 80).
- The automaton has a transition per atom: an ASCII character finds its atom in a table of 128 bytes, any other by a search in a list of runs.

### Lookarounds

Lookarounds are where a DFA and backtracking differ most. Three ways, from cheap to expensive:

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

- A test is made **where the automaton needs it**, not at every position: states are decision trees whose inner nodes are tests, placed at the first step where the outcome matters.
- Tests needed only after some character are **deferred** to the transitions on that character. JavaScript's lexer became about 65% faster when its lookaheads moved there.
- **Guards:** a rule that starts with long lookbehinds followed by a short pattern `R` is matched as `(?=R)` first. Ruby's rule for regular expression literals tested twenty lookbehinds after every space; with the guard, only where a `/` follows: three and a half times as fast.

### Gates: where automata cannot go

| Kind of rule | Why no DFA | Example |
|---|---|---|
| with backreferences | not a regular language | Rust's raw strings, here-documents |
| huge | too many ways to interleave with the other rules; even alone, more than twenty thousand states | C's function definitions |

Such a rule becomes a **gate**:

1. The state's automaton has a prefix of the rule in its place (as much as fits, or what comes before the first backreference).
2. If the automaton finds the gate, a backtracking matcher checks the whole rule as `re` would.
3. If that fails, an automaton of the rules after it goes on.

The backtracking matcher takes its steps from the budget (see *Linear time*), and skips ways that fail at their first character.

### Groups

The automaton finds the rule and the end of its match; `bygroups` needs each group's position. Groups are found afterwards, by the cheapest exact method:

```mermaid
flowchart TD
    M["A rule with groups matched<br/>from start to end"] --> L{"Fixed widths, runs of a set,<br/>at most one rest?"}
    L -->|"yes"| LAY["Layout: positions follow<br/>from the bounds of the match"]
    L -->|"no"| B{"Short match?<br/>(steps × length small)"}
    B -->|"yes"| BB["Bounded backtracking:<br/>Python's order, never a step<br/>at a position twice"]
    B -->|"no"| PIKE["Pike VM: all threads in step,<br/>stops once the groups are settled"]
    G["A gate"] --> MARKS["Groups from the backtracking<br/>matcher that checked it"]
```

| Method | When | Cost |
|---|---|---|
| Layout | `(def)(\s+)`, `([rR]?)(")`: fixed widths and runs | no matching |
| Bounded backtracking | other short matches | linear: each step at each position once |
| Pike VM | long matches | linear, all threads in step |
| Marks | gates | already found by the matcher that checked the rule |

## Tables and data

### The tables of an automaton

- An automaton has **leaves** (its states proper) and **tree nodes** (tests).
- A leaf has: the rule it matched before its last character, the rule that matches if the text ends there, and one next state per atom.
- Stored naively, that is a full row per leaf; lexers with long keyword lists have thousands of leaves.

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

| Layout | Why |
|---|---|
| Shared rows with one exception | leaves of a keyword trie differ in one character; keeps keyword lists small |
| Dense rows for hot leaves | leaves near the start of a token run most; rows a power of two apart, so finding one is a shift |
| Plain leaves first | hot leaves that record no match and do not lead back to themselves run in the tightest loop |
| Skip tables | identifiers, whitespace, strings and comments are skipped in one pass |
| Terminal leaves last | a leaf that leads nowhere ends the run without another step |
| Equivalent states merged | Moore minimization |
| Numbering | "plain?" and "terminal?" are comparisons of the number |

### A lexer as data

- The generator writes each lexer as data: automata, programs for groups, looks, and per state how it finds its rule and what each rule does.
- Hand-written parts and other lexers are **named**, not linked.
- Varints, "none" written as zero; after a short header, an **LZ77** compression (rows repeat much of each other) takes the data of all lexers to about a quarter.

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

Three designs, in order:

| | Lexers as Rust code | Tables as Rust statics | Data (now) |
|---|---|---|---|
| How | a `match` arm per state of each automaton | `static` tables, one loop runs them | a binary format, decoded when first used |
| Build of the library | minutes | 15 seconds | 2 seconds |
| Binary (all lexers) | large | 8.2 MB | 2.0 MB |
| Speed | fast | fastest: tables are constants in each state's loop | 0 to 30% slower than tables, by language |
| Loading at run time | no | no | yes |

Trade-off: statics let the compiler specialize the loop per state, every address and size a constant; data gives that up. In return: a quarter of the size, builds in seconds, lexers from files. With hundreds of lexers to come, size and build time won.

## The library at run time

### Finding a lexer

- A generated **registry** lists the lexers by Pygments' names and aliases, each behind its Cargo feature; it also knows Pygments' file name patterns and MIME types.
- A lexer is one of four kinds: plain text, data, hand-written, or delegating to two others.
- A lexer's data is decoded **once, on first use**, behind a `OnceLock`: an unused lexer costs only its compressed bytes; decoding takes a few milliseconds.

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

### The interpreter

One interpreter runs every lexer from its data, as Pygments' `RegexLexer.get_tokens_unprocessed` (and the extended version) does.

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

What makes it fast:

- **Staying in a state:** most tokens leave the stack as it is; the interpreter runs the state's automaton again and again, and rules that only give a token take it from a table of the state.
- **Not entering states that would be left at once:** where the rules before a `default('#pop')` all need a character that is not next (known from their patterns), the push is skipped.

What it costs: a fixed amount of work per token, reading from data what was a constant in specialized code. Lexers with short tokens and frequent changes of state (TeX, JavaScript, YAML) feel it most.

### Hand-written parts

- Callbacks, filters and contexts are Rust functions, found **by name** when the data is decoded.
- A callback gets one value with everything it may need: match, groups, text, position, stack, context, and the values its Python closure had.
- Ruby's here-document callback runs the interpreter again on the rest of the line, with the same context, as Pygments' does.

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

- `using` lexes part of a match with another lexer, one level deeper; beyond 32 levels the text is plain.
- Delegating lexers and sessions put tokens together as `do_insertions` does: the code is collected, lexed in one go, and the other tokens are spliced back in place.

```mermaid
flowchart LR
    T["html+django text"] --> DJ["Django lexer"]
    DJ -->|"template tokens"| OUT["Tokens"]
    DJ -->|"tokens of type Other"| CODE["Collected HTML"]
    CODE --> HT["HTML lexer"]
    HT -->|"spliced back in place"| OUT
```

### Loading lexers at run time

- A host can leave lexers out of its build and load their data when needed (`LoadedLexer::from_bytes`).
- The data must be of the same version, and may name only hand-written parts and lexers built in.

## Safety

Highlighting untrusted code safely is a goal, not an afterthought:

```mermaid
flowchart TD
    A["No unsafe code<br/>(forbidden in the workspace)"] --> B["No panics<br/>(no indexing or unwrap in library code;<br/>every access to a table is checked)"]
    B --> C["Linear time<br/>(a budget of steps per byte of code)"]
    C --> D["Data checked when decoded<br/>(format, names, memory, no loops)"]
    D --> E["Verified: fixtures, corpora,<br/>hostile input, fuzzing"]
```

### Linear time

The problem:

- Automata read each character once, but a lexer runs an automaton at every token.
- An automaton may read ahead before it knows the match: an unclosed string is read to the end of the text, then the match turns out short.
- Repeated at every position, that is quadratic; Pygments does this on some input.

The solution:

- Automata, matchers and lookarounds count their steps against a **budget of 64 steps per byte** of code (plus a constant).
- When it is used up, the rest of the code becomes one plain token.
- Real code uses a small fraction; a test feeds every lexer hostile input (unclosed quotes, comments, here-documents, repeated thousands of times) and checks that time grows linearly.

Trade-off: on input made to exhaust the budget, the tail is not highlighted; bounded time wins over completeness.

### Untrusted data

Data can come from a file, so decoding is a security boundary:

| Check | Against |
|---|---|
| format and version | garbage, data of another version |
| names of token types, hand-written parts, other lexers | references to what is not built in |
| decision trees and lookarounds | tests that test themselves again (would never end) |
| sizes | a small file that asks for gigabytes: decompressed at most 16 MiB, decoded tables at most 32 MiB |

Everything else is safe by construction (checked accesses, the budget): wrong data that passes gives wrong tokens, never a panic or a hang.

## Verification

```mermaid
flowchart LR
    PY["Pinned Pygments"] -->|"generates"| FX["Fixtures: samples, real files,<br/>corner cases per lexer"]
    FX --> CI["CI: tokens identical"]
    PY -->|"tokens of"| CO["Large corpora<br/>(CPython, Go, Linux, ...)"]
    CO --> DIFF["Differential check<br/>(outside CI)"]
    HOS["Hostile input"] --> LIN["Linear-time test"]
    FZ["Fuzzing: highlight, lookups,<br/>hand-written parts, data"] --> CI
```

| Check | Where | What |
|---|---|---|
| Fixtures | CI | samples, real files and snippets of each grammar's corner cases, with Pygments' tokens; regenerating them changes nothing, rubricator's tokens are identical |
| Corpora | outside CI | more than 84,000 files (CPython, Go, Linux, the JDK, Node.js, Boost, crates, ...), token for token |
| Hostile input | CI | linear time for every lexer |
| Fuzzing | CI (short), locally (long) | highlighting, lookups, hand-written parts, loading data |

## Performance

Measured in cycles and instructions per byte (`perf`, `callgrind`); wall time varies too much on a laptop. Lessons that shaped the design:

| Lesson | Consequence |
|---|---|
| The cost is per token, not per character | characters run in tight loops and long runs are skipped; languages with short tokens are slower in bytes per second |
| Grammar shapes matter more than engine tweaks | the largest gains came from needless work in Pygments' rules: lookaheads at every position, lookbehinds before what follows, states entered only to be left, rules that send common code through the backtracking matcher |
| Specialized code is faster than data, but not by much | tables as constants per state were up to 30% faster for some languages, about the same for others; data won on size, build time and flexibility |

[performance.md](performance.md) has the figures by language, and against Pygments, tree-sitter and syntect.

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
