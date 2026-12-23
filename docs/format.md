# The data of a lexer

`rubricator-gen` writes the lexer of each grammar as data (`NAME.bin`, from `crates/rubricator-gen/src/model.rs`: in `crates/rubricator/src/generated` for the lexers on by default, in `crates/rubricator-data-*/src` for the others), which the library decodes when the lexer is first used, or when `LoadedLexer::from_bytes` loads it (`crates/rubricator/src/data.rs`). The format is internal: it changes with the library, the version byte says which, and data of another version is not read.

## Encoding

- Numbers are unsigned LEB128 varints (7 bits a byte, the lowest first).
- *ids* are numbers that may be none (`u16::MAX`), written plus one, so that none is 0; most entries of the tables are none and take a byte.
- *flags* are a byte, 0 or 1; *masks* of ASCII characters are 16 bytes (a `u128`, little-endian, bit c for character c).
- *texts* are a length and UTF-8 bytes; *lists* are a length and their items.
- Kinds of items (steps, looks, actions, ...) start with a byte that says which.

## Compression

```mermaid
flowchart LR
    H["RBLX + version (10)<br/>5 bytes, as they are"] --> B["Base lexer: its grammar's name<br/>(empty if none), the checksum<br/>of its body"]
    B --> N["Length of what it stands for,<br/>number of sequences"]
    N --> T["Four codes: the length of each<br/>symbol's, 4 bits"]
    T --> S["Sequences, in bits"]
    S --> R["Run: its length,<br/>then its bytes"]
    S --> P["Repeat: its length (4 or more),<br/>its distance (or one of<br/>the last three)"]
```

The body (everything after the header) is compressed as LZ77 does, into sequences: a run of bytes as they are, then a repeat of bytes before, from a distance back (it may overlap what it makes, and reach into the base's body), or none at the end. Each part is a symbol of a Huffman code of its own, written in the data: bytes (256 symbols), lengths of runs and of repeats (numbers 0 to 3 as they are, then four symbols per power of two, by the two bits after the highest, followed by the bits below them), and distances (the last three distances used, which start as 1, 4 and 8 and move to the front when used, then numbers as for lengths). The codes are canonical (by length, then by symbol), at most 11 bits long, so that a table of 2048 entries decodes each symbol; their bits are read the lowest first, and the last byte is padded with zeros.

The rows of the automata repeat much of each other, so the compressed data of all lexers takes about a sixth of the space it would take otherwise (7.1 of 44.7 MB, with bases); decoding a lexer takes a few milliseconds, once.

Many lexers are near-copies of another (CUDA, Arduino and SWIG of C++; NumPy of Python), whose lists of words differ, which changes their automata throughout. So a lexer's data may name a *base* lexer, and is compressed as if it followed the base's body (everything after the header, decompressed): its repeats reach back into the base, and CUDA's data takes 0.5 KB instead of 240 KB. The checksum (FxHash's mixing over eight bytes at a time, after the length) makes sure that the base has the body the data was compressed after. A base may have a base, three deep at most. The generator chooses bases so that no build carries data it does not use but for near-copies: a base comes with the lexer anyway (the lexer's feature enables the base's, as for the lexers of one module), or the lexer is a near-copy of it, saving at least three quarters of what a build would carry besides, from the library or its own data crate; the data of a base is built with the features of the lexers it is the base of.

## Layout

| Part | Content |
|---|---|
| Header | `RBLX`, the version (10), the base lexer's grammar and the checksum of its body (if it has a base), then (compressed) the grammar's name, Pygments' name of the lexer and its aliases, whether it is an `ExtendedRegexLexer`'s (flag), the name of its filter and of its context (empty if none), the names of the states of the stack it starts with (none: `root`), the states its own options put on top of that (each the option's name, the value, a switch `true` or `false` or a choice, and the state's name), and the grammars of the rules its own options give it in place of its own (each the option's name, the value and the grammar's name, which the library looks up among the lexers built: none, and the lexer keeps its rules) |
| Tokens | The token types it gives, by the names of the variants of `Token` |
| Words | Lists of words of the lexer's Python code (for its filter and its changes of token types); a list that the lexer's own options change has the words of all its sources, piece by piece |
| Sourced lists | The lists of words that the lexer's own options change: per list its place, the names of its sources, its pieces (where each ends in the list, from the end of the one before, and the sources it is of: a word of several sources is in a piece of those), and the options (each its name, kind: 0 a switch, 1 sources to leave out, 2 sources to keep, 3 words to add, 4 words to remove; whether a switch is inverted (flag), the switch's default (flag), the default list, of names of sources or of words, and the sources it has a say on, none: all). A source is on if each option that has a say on it lets it be; a piece, if one of its sources is; the list has the words of the pieces that are on, with those added and without those removed. The library makes each such list with the options' defaults when it decodes the data, and again for a text whose options set one of them |
| Remaps | Changes of token types, in order (the first that applies to a token gives its type): the token types they apply to (none: any), the list of words (none: any text), whether the text is lowercased (flag), the characters stripped from its end, the text it must contain, and the new type |
| Sets | Sets of characters: a mask of ASCII characters and ranges of others (start, length) |
| Atoms | Classes of characters: one byte per ASCII character, and runs of other characters (distance from the last run's start, class) |
| Automata | Per automaton: its classes, its start states, the first terminal leaf, the leaves (rule matched before the last character, rule matched at the end of the text, the class of the exception and its next state, the start of the row, the mask of characters that keep the leaf), the decision trees (look, next state if it holds, if not), the masks of characters that keep leaves, the shared rows, the rows of the hot leaves, and their width, number and the number of plain ones |
| Programs | Per rule with groups: its first step, its number of slots, its steps (set, split, save, look, backreference, lookahead with a backreference, conditional group, match, fail), per step the slots that settle there, and a layout for matches of ASCII characters only, if it has one |
| Looks | Assertions (start, line start, end, end or final line end, line end, `\b`), a character after or before in a set, an automaton ahead of or a number of characters behind the position, or a few short sequences (characters of sets, line and text ends) ahead of or behind it, each negated or not |
| States | Per state: its name; how it finds its rule (an automaton, or one with gates, each checked by the backtracking matcher with its program, by a list of words, or by the program only where the match is longer than a number of bytes, with the automaton of the rules after it); the rule that wins where the next character is none of a mask (Pygments' `default`); and per rule its action |
| Patterns | Per pattern of the lexer's Python code that hand-written parts use: its name, its automaton, the program of the backtracking matcher if any, how its groups are found, and for a pattern searched for, a text that every match has (empty if none), with which the library skips texts that lack it |

An action:

| Part | Content |
|---|---|
| Tokens | nothing, a token, this or another lexer with the stack of states Pygments gives it (none: the lexer's start), `bygroups`, or a callback by name (with the values its closure has) |
| Groups | found by the backtracking matcher that checked the rule, from the bounds of the match (pieces of fixed width, runs of a set, the rest, and spans: groups of the pieces after them), or by a program |
| Stack | pops, then pushes; a push may depend on the next character (the pushed state's default rule would pop it at once) |

## Checks

Decoding rejects data that:

- does not follow the format (as codes longer than 11 bits, more codes than their lengths allow, a symbol without a code, bits beyond its end or left after the sequences);
- stands for more than 16 MiB, or more than 4096 bytes per byte of it and of its base's body;
- would make decoded tables of more than 32 MiB;
- names a token type, filter, callback, context, list of words or lexer that the library or the data does not have;
- names a base lexer that is not built in, whose body has another checksum, or that is the fourth base in a row (which also ends cycles);
- has decision trees or lookarounds that could test themselves again (which would never end).

Every access to the tables is checked besides, and the budget of steps bounds the time on any input: data that passes but is wrong gives wrong tokens, never a panic or a hang.
