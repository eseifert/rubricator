# The data of a lexer

`rubricator-gen` writes the lexer of each grammar as data (`crates/rubricator/src/generated/NAME.bin`), which the library embeds and decodes when the lexer is first used (`crates/rubricator/src/data.rs`). The generator's side is `crates/rubricator-gen/src/model.rs`. The format is internal: it changes with the library (the version byte says which), and data of another version is not read.

## Encoding

- Numbers are unsigned LEB128 varints (7 bits a byte, the lowest first).
- *ids* are numbers that may be none (`u16::MAX`), written plus one, so that none is 0; most entries of the tables are none and take a byte.
- *flags* are a byte, 0 or 1; *masks* of ASCII characters are 16 bytes (a `u128`, little-endian, bit c for character c).
- *texts* are a length and UTF-8 bytes; *lists* are a length and their items.
- Kinds of items (steps, looks, actions, ...) start with a byte that says which.

After the header's first five bytes (`RBLX` and the version, 4), the rest is compressed (LZ77): its length, then pieces, each a number `t`: if `t` is even, `t / 2 + 1` bytes as they are follow; if odd, a distance follows, and the piece is the `t / 2 + 4` bytes that start that far back (which may overlap the piece). The rows of the automata repeat much of each other: the data of all lexers takes about a quarter of the space it would take otherwise, and decoding a lexer takes a few milliseconds, once.

## Layout

| Part | Content |
|---|---|
| Header | `RBLX`, the version (4), then (compressed) the grammar's name, Pygments' name of the lexer and its aliases, whether it is an `ExtendedRegexLexer`'s (flag), the name of its filter and of its context (empty if none) |
| Tokens | The token types it gives, by the names of the variants of `Token` |
| Words | Lists of words of the lexer's Python code (for its filter) |
| Sets | Sets of characters: a mask of ASCII characters and ranges of others (start, length) |
| Atoms | Classes of characters: one byte per ASCII character, and runs of other characters (distance from the last run's start, class) |
| Automata | Per automaton: its classes, its start states, the first terminal leaf, the leaves (rule matched before the last character, rule matched at the end of the text, the class of the exception and its next state, the start of the row, the mask of characters that keep the leaf), the decision trees (look, next state if it holds, if not), the masks of characters that keep leaves, the shared rows, the rows of the hot leaves, and their width, number and the number of plain ones |
| Programs | Per rule with groups: its first step, its number of slots, its steps (set, split, save, look, backreference, lookahead with a backreference, match, fail), and per step the slots that settle there |
| Looks | Assertions (start, line start, end, end or final line end, line end, `\b`), a character after or before in a set, an automaton ahead of or a number of characters behind the position, or a few short sequences (characters of sets, line and text ends) ahead of or behind it, each negated or not |
| States | Per state: its name; how it finds its rule (an automaton, or one with gates the backtracking matcher checks, each with its program and the automaton of the rules after it); the rule that wins where the next character is none of a mask (Pygments' `default`); and per rule its action |
| Patterns | Per pattern of the lexer's Python code that hand-written parts use: its name, its automaton, the program of the backtracking matcher if any, and how its groups are found |

An action has its tokens (nothing, a token, another lexer with a stack of states, `bygroups`, or a callback by name, with the values its closure has), then pops and pushes; a push may depend on the next character (the pushed state's default rule would pop it at once). Groups are found by the backtracking matcher that checked the rule, from the bounds of the match (pieces of fixed width, runs of a set, the rest), or by a program.

## Checks

Decoding rejects data that does not follow the format (compressed data that stands for more than 256 MiB, or more than 4096 bytes per byte, included), names a token type, filter, callback, context or lexer that the library does not have, or has decision trees or lookarounds that could test themselves again (which would never end). Every access to the tables is checked besides, and the budget of steps bounds the time on any input, so that data that passes but is wrong gives wrong tokens, not a panic or a hang.
