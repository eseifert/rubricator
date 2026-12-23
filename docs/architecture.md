# Architecture of rubricator

This document explains how rubricator works and why it works that way: the problem it solves, the concepts it is built on, the hard parts, and the trade-offs behind each decision. [design.md](design.md) is the short version, [format.md](format.md) describes the data format of the lexers, and [performance.md](performance.md) has the figures.

## The problem

rubricator splits source code into tokens of [Pygments](https://pygments.org)' token types, exactly as Pygments' lexers do. Tools that highlight code as Pygments does (and as docutils and Sphinx do with it) can then use Pygments' style sheets, and their output does not change when they switch.

Pygments is written in Python, and its lexers are, for the most part, tables of regular expressions that Python's `re` module runs. That makes it flexible but slow, and on some input very slow: a regular expression that backtracks can take quadratic or exponential time, and a few of Pygments' lexers do on input made for it. rubricator sets itself four goals at once:

| Goal | Meaning |
|---|---|
| The same tokens | identical ones, for every input, as far as Pygments is deterministic |
| Speed | about a hundred times as fast as Pygments, on one core |
| Safety | linear time on any input, no panics, no `unsafe` code, so that untrusted code can be highlighted |
| Small to ship | no dependencies at run time, no regular expression engine, a small binary |

The goals narrow the design down quickly. The first rules out writing the lexers again by hand: there are about 600 of them, and they change with Pygments. The second and third rule out running Pygments' regular expressions with a backtracking engine. What is left is to *compile* Pygments' lexers: to take their rules as data and turn them into something that gives the same answers without backtracking.

```mermaid
flowchart LR
    P["Pygments' lexers<br/>(Python classes)"] -->|"scripts/snapshot.py"| G["Snapshots<br/>grammars/NAME.toml"]
    O["Overrides<br/>grammars/NAME.override.toml"] --> GEN
    G --> GEN["Generator<br/>rubricator-gen"]
    GEN -->|"automata, actions"| D["Data<br/>NAME.bin, in the library<br/>and data crates"]
    H["Hand-written parts<br/>src/custom"] --> L
    D -->|"embedded"| L["Library<br/>rubricator"]
    L -->|"tokens"| U["Hosts<br/>(rstx, ...)"]
```

## Pygments' model of a lexer

Most of Pygments' lexers are `RegexLexer`s. A `RegexLexer` has *states*, and each state has an ordered list of *rules*. A rule is a regular expression and an *action*: the token type of what it matched (or, with `bygroups`, a token type per group), and a change of the *stack of states*. The lexer starts with the stack `[root]`.

At each position, the lexer tries the rules of the state on top of the stack in order, and the first rule whose regular expression matches there (anchored at the position, as `re.match` does) wins. Its tokens are emitted, the stack changes, and the lexer goes on where the match ended. If no rule matches, a line end resets the stack to `[root]`, and anything else becomes an error token of one character.

```mermaid
stateDiagram-v2
    direction LR
    state "root" as top
    [*] --> top
    top --> top: name, number, operator ...
    top --> dqs: rule for a double quote, push dqs
    dqs --> dqs: escape, string text
    dqs --> top: closing quote, pop
    top --> fromimport: from (push)
    fromimport --> top: import (pop)
```

Pygments extends this model in ways that rubricator must follow as well:

| Extension | What it does | Example |
|---|---|---|
| `using` | lexes the match (or a group) with another lexer, or the same one from another state | `<script>` in HTML with the JavaScript lexer |
| `default` | a rule that matches nothing and only changes the stack | JavaScript's `slashstartsregex` |
| Callbacks | Python code in place of an action | reStructuredText's code blocks, Ruby's here-documents |
| `ExtendedRegexLexer` | callbacks get a context, move the position and change the stack themselves | YAML's indentation |
| `DelegatingLexer` | lexes with one lexer, then what it marked as "other" with a second | templates in HTML |
| `do_insertions` | splices tokens of one lexer into another's stream | console sessions: prompts, then Python code |
| Hand-written lexers | Python code of their own | JSON, Makefile, sessions |

The tokens are what Pygments yields (`Lexer::tokens`), or joined as docutils joins them (`Lexer::highlight`): adjacent tokens of the same type become one, and the line end that Pygments adds at the end goes again. Joining happens as tokens are added, so the joined stream takes no second pass.

## Snapshots: Pygments' rules as data

Pygments builds a lexer's rules when its class is first used: it expands `include`s, resolves `inherit`, turns `words(...)` into regular expressions, and makes the states that `combined(...)` asks for. rubricator does not reimplement this. A script imports the Pygments version that the project pins and writes these *processed* rules of each lexer to `grammars/NAME.toml`, with the regular expressions as Pygments has them, in Python's syntax.

Snapshots have two benefits beyond saving work. They are reviewable: a Pygments update shows as a diff of rules. And they make a clean cut between the two halves of the project, so that everything after the snapshots is Rust and needs no Python.

Where a lexer does more in Python than its rules say, an *override* (`grammars/NAME.override.toml`, written by hand) describes it as data or names Rust code for it:

| Override | Example |
|---|---|
| changes of token types by lists of words (data) | C and C++ make known type names `Keyword.Type`; PHP, Swift, Common Lisp, Elixir and others mark builtins and keywords; JSON-LD is the JSON lexer with its keywords as decorators |
| what the lexer's own options do (data) | PHP's `startinline` starts in PHP code, C's `stdlibhighlighting` switches a list of type names, PHP's `disabledmodules` leaves out modules' functions, C#'s `unicodelevel` gives other rules (snapshot as helpers made with the option) |
| a filter of the tokens (Rust) | Lua splits dotted names that are not builtins, Vim takes abbreviations of its commands, Modula-2 follows the dialect a comment names |
| callbacks, with the context they share | Ruby's here-documents, YAML's indentation |
| a whole lexer | JSON, Makefile, ERB, sessions |
| words and patterns that this code uses | C's type names, the Makefile's patterns |

The price is that hand-written parts must follow Pygments by hand. The snapshots keep this visible, since a callback that changes in Pygments usually comes with a changed rule, and the fixtures catch the rest.

## From Python's regular expressions to automata

This is the heart of rubricator, and its hardest part.

### The challenge: backtracking semantics without backtracking

A deterministic finite automaton (DFA) matches in one pass over the text, a constant amount of work per character, with no backtracking: exactly what speed and linear time need. But a DFA naturally answers the question "is there a match, and how long is the longest one?", while Python's `re` answers a different one: "which match does my backtracking search reach first?" The answers differ in many places:

- **Ordered alternatives:** `if|ifdef` matches `if` in `ifdef`, though `ifdef` is longer.
- **Ordered rules:** the first rule of a state that matches wins, even if a later one matches more.
- **Greedy and lazy repeats:** `/\*.*?\*/` ends at the first `*/`.
- **Lookarounds** test text before or after the position without consuming it: `(?<=\.)`, `(?!\w)`, `(?=\s*\()`.
- **Backreferences** match what a group matched earlier, as in Rust's raw strings `r#"..."#` and here-documents; no regular language has them. Conditional groups, as Evoque's `(?(4)%)`, match one thing if a group matched and another if not.
- **Groups** must have the positions that backtracking gives them, for `bygroups`.

The generator therefore parses each pattern exactly as `re` does (its syntax, flags and Unicode classes, Python's case folding, its `\w` and `\s`) and builds one automaton per state, over all the rules of the state, that finds exactly the rule and the match end that Python's backtracking would find.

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

The nondeterministic automaton (a Thompson construction) is built so that its *threads* come in the order Python would try them: alternatives left to right, a greedy repeat's "once more" before its "stop", a lazy repeat the other way round, and the rules of the state in their order. The deterministic automaton is made by an *ordered subset construction*, in which each state is a list of threads in priority order rather than a set. When the thread of highest priority reaches the end of a rule, that rule matches and the threads below it are dropped; threads above it that are still running may yet win with a match that ends later.

As a consequence, the automaton often knows a match only one character late: it has to see the next character to know that no thread of higher priority goes on. A state therefore records the rule that matched *before its last character* (a *delayed* match), and the automaton runs until no thread is left, remembering the best match so far. None of this backtracks: the text is read once, and the last match recorded is the answer.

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

The figure shows this for a state with two rules, `if|ifdef` (rule 1) and `[a-z]+` (rule 2). After `if`, rule 1 has matched, but the automaton goes on, because the thread for `ifdef` ranks above stopping; rule 2 ranks below both and can only win where rule 1 is out.

### Classes of characters

Patterns tell apart far fewer characters than Unicode has. The generator groups characters into *atoms*, classes that no pattern of a state tells apart (Python's root state has about 80), and the automaton has a transition per atom rather than per character. An ASCII character finds its atom in a table of 128 bytes; any other character by a search in a sorted list of runs.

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

A test is made *where the automaton needs it*, not at every position. The automaton's states are decision trees whose inner nodes are tests, and a test is placed at the first step where its outcome changes what happens next; tests that only matter after some character are deferred to the transitions on that character. This matters a lot in practice: JavaScript's lexer became about 65% faster when its lookahead tests moved to the transitions that need them.

The generator also rewrites a rule where that saves tests. A rule that starts with long lookbehinds followed by a short pattern `R` is matched as `(?=R)` first, which holds or fails cheaply, and only then are the lookbehinds tested. Ruby's rule for regular expression literals tested twenty lookbehinds (`(?<=\.gsub\s)`, ...) after every space; with the guard, it tests them only where a `/` follows, which made Ruby's lexer three and a half times as fast.

### Gates: where automata cannot go

Three kinds of rules do not fit into a DFA, or not well. Rules with backreferences or conditional groups match languages that are not regular (Rust's raw strings, here-documents, Evoque's tags). And some rules make the automaton too large: C's rule for a function definition (a type, a name, a parameter list, comments anywhere, then `{`) has so many ways to interleave with the other rules of its state that the automaton would grow past any reasonable size; even alone, it has more than twenty thousand states. The third kind repeats something up to a large number of times: Pygments bounds many repeats, so that a rule that fails does not read a long line again from each of its characters (reStructuredText's `` `.{1,500}?`__? ``, TypeScript's `[\w?.$]{1,100}`). An automaton has to count, with a state for each number, and where several such rules go on at once, for each pair of numbers. Most states still fit; where one does not, its rules with such bounds become gates first.

Such a rule becomes a *gate*:

1. The state's automaton has a prefix of the rule in its place: as much of it as fits, or what comes before the first backreference, always without the large bounds (`.+` for `.{1,500}`), so that it need not count. Such a gate may read further ahead than the rule does, so rules whose automata fit keep their bounds, but for JavaScript's and TypeScript's (`gate_bounds` in their override files): counting the characters of each name made TypeScript's data three times as large, and lexing a tenth slower.
2. If the automaton finds the gate, a backtracking matcher checks the whole rule, as `re` would. A rule that is a gate only for its large bounds needs no check where its match is short: a match of at most as many bytes as the least of the bounds cannot go past any of them, so it is the rule's match too.
3. If that fails, an automaton of the rules after it goes on.

The backtracking matcher takes its steps from the same budget as everything else (see *Linear time*), so it cannot run away, and it skips ways that would fail at their first character, which keeps it cheap where it is called. It also runs lookaheads with backreferences, whose groups keep what the lookahead matched (Luau's `type` before a long comment `--[==[ ... ]==]`), and are as they were again when it goes back before the lookahead.

Where gates do not make a state's automata small enough, long lists of words become gates too: Pygments' `words(...)` turns a list of thousands of names into one alternation, whose automaton is a tree of all their letters, and multiplied with the other rules of the state, that grows past any limit (MATLAB's 2,500 builtins, LilyPond's lists of properties and commands). The automaton has a run of the characters of the words in place of the list, which matches wherever the rule does. Where the rule is the list and a word boundary after it, a word of the list that matches is the whole run of word characters there, so a lookup in a hash table of the words checks the run; other rules with lists the backtracking matcher checks. States that fit without these gates keep their automata.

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

| Method | When | Cost |
|---|---|---|
| Layout | `(def)(\s+)`, `([rR]?)(")`: pieces of fixed width and runs (also a character and a run of a superset, `[a-zA-Z_]\w*`, and any part that what follows cannot start with, as a run of its characters, `\d+(?:_\d+)*`); a group of such pieces (Make's `([!?:+]?=)`); a greedy run right before the rest where the rest can do without its characters (`([ \t]*)(.*\n)`); for matches of ASCII characters only, where sets are apart only there (`\s` and `\w` share U+00A0) | no matching at all |
| Bounded backtracking | other short matches | linear: each step at each position at most once |
| Pike VM | long matches | linear, all threads in step |
| Marks | gates | already found by the matcher that checked the rule |

## Tables and data

### The tables of an automaton

An automaton has *leaves*, its states proper, and *tree nodes*, its tests. A leaf has the rule it matched before its last character, the rule that matches if the text ends there, and its transitions: one next state per atom. Stored naively, that is a full row per leaf, and lexers with long keyword lists have thousands of leaves. The layout of the tables follows from how the engine uses them:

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
| Shared rows with one exception | the leaves of a keyword trie differ in one character; keeps keyword lists small |
| Dense rows for hot leaves | leaves near the start of a token run most; their rows are a power of two apart, so finding one is a shift |
| Plain leaves first | hot leaves that record no match and do not lead back to themselves run in the tightest loop |
| Skip tables | identifiers, whitespace, strings and comments are skipped in one pass |
| Terminal leaves last | a leaf that leads nowhere ends the run without another step |
| Numbering | "is it plain?" and "is it terminal?" are comparisons of the number |

Equivalent states are merged beforehand (Moore minimization).

### A lexer as data

The generator writes each lexer as data: its automata, the programs of its rules with groups, its looks, and, per state, how it finds its rule and what each rule does. Hand-written filters, callbacks and contexts, and other lexers, are named rather than linked. The format uses varints and writes "none" as zero, and after a short header the whole is compressed with a small LZ77; since the rows of automata repeat much of each other, that takes the data of all lexers to about a quarter.

```mermaid
flowchart TD
    subgraph blob["NAME.bin"]
        HD["RBLX, version"]
        subgraph z["compressed"]
            NM["names, filter, context"]
            TK["token types"]
            WD["word lists,<br/>changes of token types"]
            CS["sets and classes of characters"]
            AU["automata"]
            PR["programs for groups"]
            LK["looks"]
            STS["states: automaton, gates,<br/>default rule, actions"]
            PT["patterns for hand-written parts"]
        end
    end
```

### From compiled tables to data

Data was not the first design. The first prototypes generated each lexer as Rust code, a `match` arm per state of each automaton, which took minutes to compile. Version 0.1.0 generated Rust `static` tables instead, which one loop ran: the compiler saw every table as a constant and specialized the loop for it. It was fast, but each lexer was Rust source the compiler had to build, and the source of 48 lexers already filled 14 MB. Hundreds of lexers would not fit that design, so 0.2.0 turned every lexer into data that the library decodes when the lexer is first used.

```mermaid
flowchart LR
    subgraph v1["0.1.0: compiled tables"]
        direction TB
        G1["grammars"] --> R1["Rust statics<br/>(14 MB of source)"]
        R1 --> C1["rustc"]
        C1 --> B1["binary: every lexer's<br/>tables as constants"]
    end
    subgraph v2["0.2.0: data"]
        direction TB
        G2["grammars"] --> D2["NAME.bin, compressed<br/>(5 MB for 248 lexers)"]
        D2 --> B2["binary: bytes, decoded<br/>on first use"]
        F2["a file at run time"] --> L2["LoadedLexer::from_bytes"]
    end
```

Measured on the same machine, with 0.1.0's 48 lexers against the same lexers in 0.2.0 (its default features) and against all of 0.2.0's 248:

| | 0.1.0 (48 lexers) | 0.2.0, default (the same 48) | 0.2.0, all 248 |
|---|---:|---:|---:|
| Generated source | 14.4 MB | | 5.2 MB |
| Release build of the library | 15.6 s | 2.0 s | 2.3 s |
| Debug build of the library | 14.6 s | | 2.0 s |
| Binary (a small program, stripped) | 7.7 MB | 1.9 MB | 5.8 MB |
| Cost of a lexer at start | none | its first use: 0.3 ms typically, 2 ms for Python, 8 ms for C++, at most 12 ms | |
| Lexers loaded at run time | no | yes | yes |

Most of the gain comes from three things. The compiler no longer builds megabytes of tables: including bytes costs it almost nothing, so the build barely grows with the number of lexers. The data is compressed, and since the rows of automata repeat much of each other, it takes about a quarter of the space; each of the 200 lexers beyond the default adds about 20 KB to a binary, where a lexer of 0.1.0 took about 150 KB. And a lexer that is not used costs only those bytes, because it is decoded only when it is first used. At 0.1.0's costs, 248 lexers would have made a binary of about 40 MB from about 75 MB of generated source.

Data also made new things possible. A lexer can come from a file at run time (`LoadedLexer::from_bytes`), checked as untrusted input, so that a program can leave lexers out of its build and load them when it needs them. With 0.1.0, each lexer had to be compiled in.

The cost is speed. The specialized loops of 0.1.0 had every address and size of a state's tables as constants, which the interpreter of data cannot have: against compiled tables with the same improvements, data takes 1 to 29% more cycles per byte, depending on the language. 0.2.0 made up most of that with other work on speed, so against 0.1.0 as released, most languages are faster (fastest of five rounds, same corpora; [performance.md](performance.md) describes them):

| Language | 0.1.0 | 0.2.0 | Change |
|---|---:|---:|---:|
| Python | 81 MiB/s | 97 MiB/s | +20% |
| Go | 92 MiB/s | 107 MiB/s | +16% |
| Rust | 95 MiB/s | 106 MiB/s | +12% |
| C | 40 MiB/s | 55 MiB/s | +39% |
| C++ | 43 MiB/s | 64 MiB/s | +48% |
| JavaScript | 74 MiB/s | 70 MiB/s | −6% |
| Ruby | 19 MiB/s | 67 MiB/s | ×3.6 |
| Lua | 92 MiB/s | 82 MiB/s | −11% |
| TeX/LaTeX | 164 MiB/s | 165 MiB/s | +1% |
| reStructuredText | 55 MiB/s | 67 MiB/s | +22% |
| YAML | 53 MiB/s | 44 MiB/s | −15% |
| Makefile | 13 MiB/s | 23 MiB/s | +77% |

Decoded data also lives on each process' heap, where 0.1.0's constant tables were read-only pages that the system loaded on demand and shared between processes. With size, build time and loading at run time on one side and a few percent of speed on the other, data won.

## The library at run time

### Finding a lexer

A generated *registry* lists the lexers by Pygments' names and aliases, each behind its Cargo feature, and knows Pygments' file name patterns and MIME types. The data of the lexers on by default is in the library, that of the others in data crates that their features enable ([why](design.md#data-crates)). A lexer is one of five kinds: one token for the whole text (Pygments' plain-text and output lexers), data, hand-written, another lexer with changes of token types (JSON-LD), or delegating to two others. The data of a lexer is decoded once, the first time it is used, behind a `OnceLock`, so that an unused lexer costs only its compressed bytes; decoding takes a few milliseconds.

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
    Interp-->>Lexer: tokens, joined as docutils joins them (or not, for tokens(code))
    Lexer-->>Host: Highlighted
```

### The interpreter

One interpreter runs every lexer from its data, following Pygments' `RegexLexer.get_tokens_unprocessed` (and the extended version) over the states of the grammar.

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

Two details carry most of its speed. Most tokens leave the stack as it is, so the interpreter runs a state's automaton again and again while the state stays, and the rules that only give a token (most of them) take it from a table of the state instead of going through their actions. And it avoids entering states that would be left at once: many states end with Pygments' `default('#pop')`, as JavaScript's `slashstartsregex`, which it enters after every operator and which nearly always matches nothing there. Where the rules before the default one all need a character that is not next (which the generator knows from their patterns), the push is skipped.

What remains, compared with the tables as statics, is a fixed amount of work per token, because the interpreter reads from data what specialized code had as constants. Lexers with short tokens and frequent changes of state, such as TeX, JavaScript and YAML, feel this most.

### Hand-written parts

Callbacks, filters and contexts are Rust functions, found by name when the data is decoded. A filter sees all the tokens of its lexer (those of its rules and of the lexers they use, not joined), as a lexer's own `get_tokens_unprocessed` sees them. Most change each token as it comes, maybe keeping some state (Modula-2's dialect): while a lexer runs, the context keeps a stage for it, its filter and its changes of token types, which every token it adds goes through, innermost first; a token of a type that no stage changes goes straight to the list. A filter that looks ahead (Inform 6 decides what `in` is from the tokens after it) or matches the lexer's patterns (TADS 3's `#if 0` blocks) gets all the tokens at once instead, and adds the tokens it makes of them. Where a lexer's Python code only changes the types of tokens by lists of words (as most do that have a `get_tokens_unprocessed` of their own), the changes are data instead: a list of rules (token types, a list of words, the new type), of which the first that applies gives a token its type, after the filter if there is one, as a subclass's method comes after its base class's. Such lexers need no Rust of their own, and can be loaded at run time. A callback gets one value with everything it may need: the match and its groups, the text, the position and the stack (which an `ExtendedRegexLexer`'s callbacks change), the context, and the values its Python closure had. Ruby's here-document callback, for example, runs the interpreter again on the rest of the line with the same context, as Pygments' does.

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

`using` lexes a part of the match with another lexer, one level deeper; nesting has a limit of 32 levels, beyond which the text is plain. Delegating lexers and sessions put the tokens of several lexers together as Pygments' `do_insertions` does: the code is collected into one text, lexed in one go, and the other tokens are spliced back in where they were. Pieces of code that follow each other in the text (a Makefile's lines between its directives) stay one run, and as the tokens come in order, each finds its place in the text by moving forward over the runs, not by a search.

```mermaid
flowchart LR
    T["html+django text"] --> DJ["Django lexer"]
    DJ -->|"template tokens"| OUT["Tokens"]
    DJ -->|"tokens of type Other"| CODE["Collected HTML"]
    CODE --> HT["HTML lexer"]
    HT -->|"spliced back in place"| OUT
```

### Styles

Pygments' styles are kept as Pygments writes them: each style's colors and its rules, a token type and a definition such as `bold #f00 bg:#fff`, in a table that `scripts/gen_styles.py` generates. The library resolves them as Pygments' `StyleMeta` does, a type's rule added to its parent's unless it says `noinherit`, when a formatter asks; the table costs nothing in a program that does not use styles, as the linker leaves it out. The HTML formatter writes their style sheets as Pygments' `get_style_defs` does, byte for byte, and the tokens as its `HtmlFormatter` does: into one text, the lines of which it remembers by where they end, so that line numbers, highlighted lines and anchors wrap them in one pass each, and with the `span` of each token type made once. The terminal formatters take the same styles and turn their colors into escape sequences (the nearest of xterm's 256 colors, or the colors as they are), made once per token type. The Typst formatter, which Pygments does not have, writes code mode: the text of each run of tokens that look alike is a Typst string in a `raw` element, so that its spaces are kept and the document's settings for code (its font and size) apply, wrapped in `text`, `underline` and `highlight` as the style says, with a `linebreak()` after each line; it expands tabs itself, as `raw` would count their columns from the start of each token, not of the line. A style is resolved once per process, into the style of each type it has; each formatter makes what it writes before a token's text (a `span`, an escape sequence, a LaTeX command) once per token type, and escapes text in runs, copying the plain stretches between the characters it must escape at once. Their output grows by an eighth once it holds more than 64 KiB, as Python's buffers do, rather than doubling, so that it takes about as much memory as it is long; `Formatter::format_highlighted` copies the code whole for the plain text formatter, as the tokens are pieces of it.

### Options

`Options` holds the options all of Pygments' lexers take, which prepare the code before it is lexed, and those of the lexers' own options that rubricator takes, each checked as Pygments checks it. The lexers do not look up their own options by name: their data says what an option does (a state to start in, a change of a list of words, a grammar of other rules), and the few hand-written lexers that take options read them where Pygments' code does. The options go where Pygments passes them, to the lexer chosen, both lexers of one that delegates, the code of a session and `using(this)`; lexers that Pygments makes anew (`using` with another lexer, code blocks) get the defaults. Where no own option is set, as almost always, checking for one costs a test per lex.

A list of words that options change is kept as Pygments builds it, from named sources: C's types from four lists, PHP's functions from 129 modules, Luau's builtins from Luau's and Roblox's. The snapshot groups its words in pieces, each of the words of the same sources, so that a word of two sources is kept once and still counts for both. Each option has a say on some sources or all: a switch turns them on or off, a list names those to leave out or to keep, and two kinds of list add or remove words. With the options' defaults this gives the list Pygments makes, which the snapshot checks against the lexer's own attribute; the library makes it so when it decodes the data, and makes it again only for a text whose options set one of those options, once for all the lexes of that text (C lexes parts of its code thousands of times). Filters, changes of token types and hand-written lexers all take the lists so made.

Because a lexer is data, a host can also leave lexers out of its build and load their data when needed (`LoadedLexer::from_bytes`). The data must be of the same version of rubricator, and may only name hand-written parts and lexers that are built in.

## Safety

Highlighting untrusted code safely is a goal, not an afterthought, and it rests on several layers:

```mermaid
flowchart TD
    A["No unsafe code<br/>(forbidden in the workspace)"] --> B["No panics<br/>(no indexing or unwrap in library code;<br/>every access to a table is checked)"]
    B --> C["Linear time<br/>(a budget of steps per byte of code)"]
    C --> D["Data checked when decoded<br/>(format, names, memory, no loops)"]
    D --> E["Verified: fixtures, corpora,<br/>hostile input, fuzzing"]
```

### Linear time

Automata read each character once, but a lexer runs an automaton at every token, and an automaton may read far ahead before it knows the match: an unclosed string or comment is read to the end of the text, and then the match turns out to be short. Repeated at every position, that is quadratic, and Pygments does exactly this on some input.

rubricator therefore counts the steps of its automata, matchers and lookarounds against a budget of 64 steps per byte of code (plus a constant). When the budget is used up, the rest of the code becomes one plain token. Real code uses a small fraction of it; a test feeds every lexer units of hostile input (unclosed quotes, comments, here-documents, repeated thousands of times) and checks that time grows linearly.

The trade-off is deliberate: on input made to exhaust the budget, the tail of the code is not highlighted. Bounded time wins over completeness.

### Untrusted data

Since data can come from a file, decoding is a security boundary. It checks:

| Check | Against |
|---|---|
| format and version | garbage, data of another version |
| names of token types, hand-written parts and other lexers | references to what is not built in |
| decision trees and lookarounds | tests that test themselves again, which would never end |
| sizes | a small file that asks for gigabytes: at most 16 MiB decompressed, 32 MiB of decoded tables |

Everything else is safe by construction, through checked accesses and the budget: data that passes the checks but is wrong gives wrong tokens, never a panic or a hang.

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

| Check | Where | What |
|---|---|---|
| Fixtures | CI | samples, real files and snippets of each grammar's corner cases, with Pygments' tokens; regenerating them changes nothing, and rubricator's tokens are identical |
| Corpora | outside CI | public projects at pinned versions for 23 languages, about 36,000 files (CPython, Go, Linux, the JDK, ASP.NET Core, ...), and files at hand for other languages, token for token ([compatibility.md](compatibility.md)) |
| Hostile input | CI | linear time for every lexer |
| Fuzzing | CI (briefly), locally (longer) | highlighting, lookups, hand-written parts, loading data |

## Performance

Performance work on rubricator is measured in cycles and instructions per byte, with `perf` and `callgrind`, because wall time varies too much on a laptop. Three lessons shaped the design.

The cost is per token, not per character. Characters are cheap: a tight loop with a table lookup each, and long runs skipped in one pass. A token costs the start of a run, the end of a match, the dispatch of the rule and the push of the token, so languages with short tokens are slower in bytes per second.

Grammar shapes matter more than engine tweaks. The largest gains came from finding where Pygments' rules make the automaton do needless work: lookahead tests at every position, lookbehinds tested before what follows them, states entered only to be left again, and rules that send common code through the backtracking matcher.

Specialized code is faster than data, but not by much. Tables as constants in a loop per state were up to 29% faster than the interpreter for some languages and about as fast for others, and data won on size, build time and flexibility ([From compiled tables to data](#from-compiled-tables-to-data)).

[performance.md](performance.md) has the figures by language, and against Pygments, tree-sitter and syntect.

## Trade-offs at a glance

| Decision | Gained | Given up |
|---|---|---|
| Compile Pygments' rules, do not port lexers | exactly Pygments' tokens; all lexers from one generator | a generator that must model Python's `re` exactly |
| Snapshots of processed rules in the repository | reviewable updates, no Python at build time | regenerating when Pygments changes |
| Automata with ordered threads | linear time, no backtracking | a complex construction; some rules need gates |
| Gates with a budgeted backtracking matcher | rules with backreferences and huge rules work | those rules cost more |
| A budget of steps | linear time on any input | on hostile input, the tail is plain text |
| Lexers as compressed data | a quarter of the size, builds in seconds, loading at run time | 1 to 29% speed against specialized code; decoding on first use |
| Hand-written parts in Rust | callbacks, filters and whole lexers Pygments writes in Python | kept in step with Pygments by hand |
