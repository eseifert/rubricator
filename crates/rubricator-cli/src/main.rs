// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! `rubricator`: highlights code on the command line as Pygments'
//! `pygmentize` does, with its options, and writes what it writes.

use std::fmt::Write as _;
use std::io::{BufRead, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

mod escapes;

use clap::{ArgGroup, Parser};
use rubricator::{Formatter, Lexer, Options, Style};

/// Highlight an input file and write the result to an output file.
#[derive(Parser, Debug)]
#[command(
    name = "rubricator",
    version,
    group(ArgGroup::new("lexer").args(["l", "g"])),
    group(ArgGroup::new("mode").args(["S", "L", "N", "C", "H"]))
)]
#[allow(clippy::struct_excessive_bools, reason = "pygmentize's flags")]
struct Args {
    /// Specify the lexer to use (query names with -L). If not given and -g
    /// is not present, the lexer is guessed from the file name.
    #[arg(short = 'l', value_name = "LEXER")]
    l: Option<String>,
    /// Guess the lexer from the file contents, or pass through as plain text
    /// if nothing can be guessed.
    #[arg(short = 'g')]
    g: bool,
    /// Add a filter to the token stream (not supported yet).
    #[arg(short = 'F', value_name = "FILTER[:options]")]
    f_filters: Vec<String>,
    /// Specify the formatter to use (query names with -L). If not given, the
    /// formatter is guessed from the output file name, and defaults to the
    /// terminal formatter if the output is to the terminal or an unknown file
    /// extension.
    #[arg(short = 'f', value_name = "FORMATTER")]
    f: Option<String>,
    /// Give options to the lexer and formatter as a comma-separated list of
    /// key-value pairs. Example: `-O bg=light,python=cool`.
    #[arg(short = 'O', value_name = "OPTION=value[,OPTION=value,...]")]
    o_options: Vec<String>,
    /// Give a single option to the lexer and formatter: with this, options
    /// can have values with commas and equal signs.
    #[arg(short = 'P', value_name = "OPTION=value")]
    p: Vec<String>,
    /// Where to write the output. Defaults to standard output.
    #[arg(short = 'o', value_name = "OUTPUTFILE")]
    o: Option<PathBuf>,
    /// Where to read the input. Defaults to standard input.
    #[arg(value_name = "INPUTFILE")]
    input: Option<PathBuf>,
    /// Print more on errors (accepted for compatibility).
    #[arg(short = 'v')]
    v: bool,
    /// Process lines one at a time until EOF, rather than waiting to process
    /// the entire file (standard input only, with -l).
    #[arg(short = 's')]
    s: bool,
    /// Load custom lexers and formatters from Python files (not supported).
    #[arg(short = 'x')]
    x: bool,
    /// Output as JSON (only with -L).
    #[arg(long = "json")]
    json: bool,
    /// Print style definitions for STYLE for a formatter given with -f; -a
    /// gives the formatter's argument (selectors for HTML).
    #[arg(id = "S", short = 'S', value_name = "STYLE")]
    style: Option<String>,
    /// List lexers, formatters, styles or filters: give the ones you want
    /// (e.g. "styles"), or none for all.
    #[arg(id = "L", short = 'L', num_args = 0.., value_name = "WHAT")]
    list: Option<Vec<String>>,
    /// Print the name of the lexer for a file name alone ("text" if none).
    #[arg(id = "N", short = 'N', value_name = "FILENAME")]
    name_for: Option<String>,
    /// Print the name of the lexer guessed from standard input.
    #[arg(id = "C", short = 'C')]
    guess_from_input: bool,
    /// Print help on a lexer or formatter: TYPE (lexer, formatter) and NAME.
    #[arg(id = "H", short = 'H', num_args = 2, value_names = ["TYPE", "NAME"])]
    help_on: Option<Vec<String>>,
    /// The formatter's additional argument for -S.
    #[arg(short = 'a', value_name = "ARG", requires = "S")]
    a: Option<String>,
}

/// A failure: its message (none for one that has been reported) and the
/// exit status.
struct Failure(String, u8);

/// A failure as pygmentize reports it (`Error: ...`, status 1).
fn error(message: impl std::fmt::Display) -> Failure {
    Failure(format!("Error: {message}"), 1)
}

/// A wrong combination of options (status 2, with the usage).
fn usage(message: &str) -> Failure {
    Failure(
        format!("{message}\n\nFor more information, try '--help'."),
        2,
    )
}

fn main() -> ExitCode {
    let args = Args::parse();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(Failure(message, status)) => {
            if !message.is_empty() {
                eprintln!("{message}");
            }
            ExitCode::from(status)
        }
    }
}

/// The options of `-O` and `-P` (`_parse_options`): a name alone is `True`.
fn options(args: &Args) -> Vec<(String, String)> {
    let mut parsed: Vec<(String, String)> = Vec::new();
    let mut add = |name: &str, value: &str| {
        parsed.retain(|(n, _)| n != name);
        parsed.push((name.to_owned(), value.to_owned()));
    };
    for list in &args.o_options {
        if list.trim().is_empty() {
            continue;
        }
        for pair in list.split(',') {
            let pair = pair.trim();
            match pair.split_once('=') {
                Some((name, value)) => add(name.trim(), value.trim()),
                None => add(pair, "True"),
            }
        }
    }
    for pair in &args.p {
        match pair.split_once('=') {
            Some((name, value)) => add(name, value),
            None => add(pair, "True"),
        }
    }
    parsed
}

/// The value of an option, if given.
fn get<'a>(options: &'a [(String, String)], name: &str) -> Option<&'a str> {
    options
        .iter()
        .find(|(n, _)| n == name)
        .map(|(_, v)| v.as_str())
}

/// Whether an option is on (`get_bool_opt`).
fn on(options: &[(String, String)], name: &str) -> bool {
    get(options, name)
        .is_some_and(|v| matches!(v.to_lowercase().as_str(), "1" | "yes" | "true" | "on"))
}

/// The encoding of the input or the output an option names: UTF-8 (the
/// default) or Latin-1.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Encoding {
    Utf8,
    Latin1,
}

fn encoding(name: Option<&str>) -> Result<Option<Encoding>, Failure> {
    let Some(name) = name else {
        return Ok(None);
    };
    match name.to_lowercase().replace('_', "-").as_str() {
        "utf-8" | "utf8" | "guess" | "chardet" => Ok(Some(Encoding::Utf8)),
        "latin-1" | "latin1" | "iso-8859-1" | "iso8859-1" => Ok(Some(Encoding::Latin1)),
        _ => Err(error(format!(
            "unknown encoding: {name} (rubricator reads and writes UTF-8 and Latin-1)"
        ))),
    }
}

/// Bytes as text: in the encoding given, else UTF-8 if they are, else
/// Latin-1 (`guess_decode`); with the name of the encoding.
fn decode(bytes: Vec<u8>, encoding: Option<Encoding>) -> Result<(String, &'static str), Failure> {
    let latin1 = |bytes: &[u8]| bytes.iter().map(|&b| char::from(b)).collect();
    match encoding {
        Some(Encoding::Latin1) => Ok((latin1(&bytes), "latin1")),
        Some(Encoding::Utf8) => String::from_utf8(bytes)
            .map(|text| (text, "utf-8"))
            .map_err(|e| error(format!("cannot decode input: {e}"))),
        None => Ok(String::from_utf8(bytes)
            .map_or_else(|e| (latin1(e.as_bytes()), "latin1"), |text| (text, "utf-8"))),
    }
}

/// Text as bytes in the encoding of the output.
fn encode(text: &str, encoding: Option<Encoding>) -> Result<Vec<u8>, Failure> {
    match encoding {
        Some(Encoding::Latin1) => text
            .chars()
            .map(|c| {
                u8::try_from(u32::from(c))
                    .map_err(|_| error(format!("cannot encode {c:?} in Latin-1")))
            })
            .collect(),
        _ => Ok(text.as_bytes().to_vec()),
    }
}

fn run(args: &Args) -> Result<(), Failure> {
    if let Some(what) = &args.list {
        return list(what, args.json);
    }
    if let Some(help) = &args.help_on {
        return describe(help);
    }
    if args.json {
        return Err(usage("--json goes only with -L"));
    }
    let opts = options(args);
    let inencoding = encoding(get(&opts, "inencoding").or_else(|| get(&opts, "encoding")))?;
    let outencoding = encoding(get(&opts, "outencoding").or_else(|| get(&opts, "encoding")))?;
    if let Some(name) = &args.name_for {
        let alias = Lexer::for_filename(name)
            .map_or("text", |l| l.aliases().first().copied().unwrap_or("text"));
        println!("{alias}");
        return Ok(());
    }
    if args.guess_from_input {
        let (code, _) = decode(read_stdin()?, inencoding)?;
        let alias =
            Lexer::guess(&code).map_or("text", |l| l.aliases().first().copied().unwrap_or("text"));
        println!("{alias}");
        return Ok(());
    }
    if let Some(style) = &args.style {
        return style_defs(args, style, &opts);
    }
    if !args.f_filters.is_empty() {
        return Err(error("filters (-F) are not supported yet"));
    }
    if args.x && args.l.as_deref().is_some_and(|l| l.contains(".py")) {
        return Err(error(
            "custom lexers from Python files (-x) are not supported",
        ));
    }
    let mut lexer_options = Options::new();
    for (name, value) in &opts {
        lexer_options.set(name, value).map_err(error)?;
    }
    let (lexer, code, input_encoding) = input(args, inencoding)?;
    let formatter = formatter(args, &opts, input_encoding)?;
    let mut out: Box<dyn Write> = match &args.o {
        Some(path) => Box::new(
            std::fs::File::create(path).map_err(|e| error(format!("cannot open outfile: {e}")))?,
        ),
        None => Box::new(std::io::stdout().lock()),
    };
    if on(&opts, "full")
        && let Some(cssfile) = get(&opts, "cssfile").filter(|c| !c.is_empty())
        && args.f.as_deref().is_none_or(|f| f == "html")
    {
        write_css(
            &formatter,
            cssfile,
            args.o.as_deref(),
            on(&opts, "noclobber_cssfile"),
        )?;
    }
    let mut write = |text: String| -> Result<(), Failure> {
        match out
            .write_all(&encode(&text, outencoding)?)
            .and_then(|()| out.flush())
        {
            // The reader is gone (a pager quit): not an error.
            Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => Err(Failure(String::new(), 0)),
            Err(e) => Err(error(e)),
            Ok(()) => Ok(()),
        }
    };
    // pygmentize lets escapes out of the code for LaTeX
    // (`LatexEmbeddedLexer`).
    let escapes = escapes::delimiters(get(&opts, "escapeinside"))
        .filter(|_| formatter.info().name == "LaTeX");
    let format = |code: &str| match escapes {
        Some(delimiters) => {
            let tokens = escapes::tokens(lexer, code, &lexer_options, delimiters);
            formatter.format(tokens.iter().map(|(t, s)| (*t, s.as_str())))
        }
        None => formatter.format_highlighted(&lexer.tokens_with(code, &lexer_options)),
    };
    let result = if let Some(code) = code {
        write(format(&code))
    } else {
        // Line by line (for `tail -f`).
        let mut lock = std::io::stdin().lock();
        let mut line = Vec::new();
        loop {
            if lock.read_until(b'\n', &mut line).map_err(error)? == 0 {
                break Ok(());
            }
            let (text, _) = decode(std::mem::take(&mut line), inencoding)?;
            if let Err(e) = write(format(&text)) {
                break Err(e);
            }
        }
    };
    match result {
        Err(Failure(message, 0)) if message.is_empty() => Ok(()),
        other => other,
    }
}

/// The lexer and the code (none: lines of standard input, with `-s`): the
/// lexer of `-l`, else of the input file's name and code (or guessed from
/// the code with `-g`), else guessed from standard input.
/// Also the name of the input's encoding (that given, or guessed).
fn input(
    args: &Args,
    inencoding: Option<Encoding>,
) -> Result<(Lexer, Option<String>, Option<&'static str>), Failure> {
    let mut name = None;
    let mut lexer = match &args.l {
        Some(name) => Some(
            Lexer::by_name(name)
                .ok_or_else(|| error(format!("no lexer for alias '{name}' found")))?,
        ),
        None => None,
    };
    let mut code = None;
    if let Some(input) = &args.input {
        if args.s {
            return Err(Failure(
                "Error: -s option not usable when input file specified".to_owned(),
                2,
            ));
        }
        let bytes = std::fs::read(input).map_err(|e| error(format!("cannot read infile: {e}")))?;
        let (text, guessed) = decode(bytes, inencoding)?;
        name = Some(guessed);
        if lexer.is_none() {
            let path = input.to_string_lossy();
            lexer = match Lexer::for_filename_and_code(&path, &text) {
                Some(found) => Some(found),
                None if args.g => Some(Lexer::guess(&text).unwrap_or_else(text_lexer)),
                None => return Err(error(format!("no lexer for filename '{path}' found"))),
            };
        }
        code = Some(text);
    } else if !args.s {
        let (text, guessed) = decode(read_stdin()?, inencoding)?;
        name = Some(guessed);
        if lexer.is_none() {
            lexer = Some(Lexer::guess(&text).unwrap_or_else(text_lexer));
        }
        code = Some(text);
    } else if lexer.is_none() {
        return Err(Failure(
            "Error: when using -s a lexer has to be selected with -l".to_owned(),
            2,
        ));
    }
    Ok((lexer.unwrap_or_else(text_lexer), code, name))
}

/// Pygments' `TextLexer`.
fn text_lexer() -> Lexer {
    // `text` is always built.
    Lexer::by_name("text").unwrap_or_else(|| unreachable!("the text lexer is always built"))
}

fn read_stdin() -> Result<Vec<u8>, Failure> {
    let mut bytes = Vec::new();
    std::io::stdin().read_to_end(&mut bytes).map_err(error)?;
    Ok(bytes)
}

/// The formatter of `-f`, else of the output file's name, else for the
/// terminal (true color, 256 colors or 16, as the environment says), with
/// the options.
fn formatter(
    args: &Args,
    opts: &[(String, String)],
    input_encoding: Option<&str>,
) -> Result<Formatter, Failure> {
    let mut formatter = match (&args.f, &args.o) {
        (Some(name), _) => Formatter::by_name(name)
            .ok_or_else(|| error(format!("no formatter found for name '{name}'")))?,
        (None, Some(path)) => {
            let path = path.to_string_lossy();
            Formatter::for_filename(&path)
                .ok_or_else(|| error(format!("no formatter found for file name '{path}'")))?
        }
        (None, None) => {
            let colorterm = std::env::var("COLORTERM").unwrap_or_default();
            let term = std::env::var("TERM").unwrap_or_default();
            let name = if matches!(colorterm.as_str(), "truecolor" | "24bit") {
                "terminal16m"
            } else if term.contains("256") {
                "terminal256"
            } else {
                "terminal"
            };
            Formatter::by_name(name).ok_or_else(|| error("no terminal formatter"))?
        }
    };
    for (name, value) in opts {
        formatter.set(name, value).map_err(error)?;
    }
    // The encoding a document says it has, where none is given: the input's
    // for a file, the terminal's (UTF-8) for standard output.
    if get(opts, "outencoding")
        .or_else(|| get(opts, "encoding"))
        .is_none()
    {
        let given = get(opts, "inencoding");
        let named = if args.o.is_some() {
            given.or(input_encoding)
        } else {
            Some("utf-8")
        };
        if let Some(named) = named {
            formatter.set("encoding", named).map_err(error)?;
        }
    }
    Ok(formatter)
}

/// `-S STYLE -f FORMATTER [-a ARG]`: the style sheet.
fn style_defs(args: &Args, style: &str, opts: &[(String, String)]) -> Result<(), Failure> {
    let Some(name) = &args.f else {
        return Err(usage("-S needs a formatter (-f)"));
    };
    if args.l.is_some() || args.input.is_some() {
        return Err(usage("-S takes neither -l nor an input file"));
    }
    let mut formatter = Formatter::by_name(name)
        .ok_or_else(|| Failure(format!("no formatter found for name '{name}'"), 1))?;
    for (name, value) in opts {
        formatter.set(name, value).map_err(error)?;
    }
    formatter
        .set("style", style)
        .map_err(|e| Failure(e.to_string(), 1))?;
    let arg = args.a.as_deref().unwrap_or("");
    println!("{}", formatter.style_defs(Some(&[arg])));
    Ok(())
}

/// The style sheet file of a whole HTML document (`cssfile`), next to the
/// output file unless absolute, unless it exists and `noclobber_cssfile`.
fn write_css(
    formatter: &Formatter,
    cssfile: &str,
    output: Option<&Path>,
    noclobber: bool,
) -> Result<(), Failure> {
    let path = Path::new(cssfile);
    let path = if path.is_absolute() {
        path.to_path_buf()
    } else if let Some(dir) = output.and_then(Path::parent) {
        dir.join(path)
    } else {
        eprintln!(
            "Note: Cannot determine output file name, using current directory as base for the CSS file name"
        );
        path.to_path_buf()
    };
    if noclobber && path.exists() {
        return Ok(());
    }
    let css = format!(
        "/*\ngenerated by Pygments <https://pygments.org/>\nCopyright 2006-present by the Pygments team.\nLicensed under the BSD license, see LICENSE for details.\n*/\n{}\n",
        formatter.style_defs(Some(&["body"]))
    );
    std::fs::write(&path, css).map_err(|e| error(format!("Error writing CSS file: {e}")))
}

/// `-L [WHAT...]`: the lexers, formatters, filters and styles.
fn list(what: &[String], json: bool) -> Result<(), Failure> {
    const KINDS: [&str; 4] = ["lexer", "formatter", "filter", "style"];
    let mut kinds: Vec<&str> = Vec::new();
    for w in what {
        let kind = w.trim_end_matches('s');
        if !KINDS.contains(&kind) {
            return Err(usage(&format!("-L lists {}; not {w}", KINDS.join(", "))));
        }
        kinds.push(kind);
    }
    if kinds.is_empty() {
        kinds = KINDS.to_vec();
    }
    if json {
        println!("{}", list_json(&kinds));
        return Ok(());
    }
    println!(
        "rubricator version {}, Pygments' lexers, formatters and styles compiled to Rust.",
        env!("CARGO_PKG_VERSION")
    );
    for kind in kinds {
        let (title, mut items): (&str, Vec<(String, String, String)>) = match kind {
            "lexer" => (
                "Lexers",
                Lexer::all()
                    .map(|l| {
                        (
                            l.aliases().join(", "),
                            l.name().to_owned(),
                            patterns(&l.filenames().collect::<Vec<_>>()),
                        )
                    })
                    .collect(),
            ),
            "formatter" => (
                "Formatters",
                Formatter::all()
                    .map(|f| {
                        (
                            f.aliases.join(", "),
                            f.description.to_owned(),
                            patterns(f.filenames),
                        )
                    })
                    .collect(),
            ),
            "style" => (
                "Styles",
                Style::all()
                    .map(|s| {
                        (
                            s.name().to_owned(),
                            s.description().to_owned(),
                            String::new(),
                        )
                    })
                    .collect(),
            ),
            _ => ("Filters", Vec::new()),
        };
        println!();
        println!("{title}:");
        println!("{}", "~".repeat(title.len() + 1));
        if kind != "style" {
            items.sort();
        }
        for (names, text, files) in items {
            println!("* {names}:\n    {text} {files}");
        }
    }
    Ok(())
}

/// `(filenames *.py, *.pyw)`, or nothing.
fn patterns(filenames: &[&str]) -> String {
    if filenames.is_empty() {
        String::new()
    } else {
        format!("(filenames {})", filenames.join(", "))
    }
}

/// A JSON string.
fn json_string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c < ' ' => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A JSON list of strings.
fn json_list<'a>(items: impl IntoIterator<Item = &'a str>) -> String {
    let items: Vec<String> = items.into_iter().map(json_string).collect();
    format!("[{}]", items.join(", "))
}

/// `-L --json` (`_print_list_as_json`).
fn list_json(kinds: &[&str]) -> String {
    let mut parts = Vec::new();
    if kinds.contains(&"lexer") {
        let lexers: Vec<String> = Lexer::all()
            .map(|l| {
                format!(
                    "{}: {{\"aliases\": {}, \"filenames\": {}, \"mimetypes\": {}}}",
                    json_string(l.name()),
                    json_list(l.aliases().iter().copied()),
                    json_list(l.filenames()),
                    json_list(l.mimetypes())
                )
            })
            .collect();
        parts.push(format!("\"lexers\": {{{}}}", lexers.join(", ")));
    }
    if kinds.contains(&"formatter") {
        let formatters: Vec<String> = Formatter::all()
            .map(|f| {
                format!(
                    "{}: {{\"aliases\": {}, \"filenames\": {}, \"doc\": {}}}",
                    json_string(f.name),
                    json_list(f.aliases.iter().copied()),
                    json_list(f.filenames.iter().copied()),
                    json_string(f.description)
                )
            })
            .collect();
        parts.push(format!("\"formatters\": {{{}}}", formatters.join(", ")));
    }
    if kinds.contains(&"filter") {
        parts.push("\"filters\": {}".to_owned());
    }
    if kinds.contains(&"style") {
        let styles: Vec<String> = Style::all()
            .map(|s| {
                format!(
                    "{}: {{\"doc\": {}}}",
                    json_string(s.name()),
                    json_string(s.description())
                )
            })
            .collect();
        parts.push(format!("\"styles\": {{{}}}", styles.join(", ")));
    }
    format!("{{{}}}", parts.join(", "))
}

/// `-H TYPE NAME`: what a lexer or formatter is.
fn describe(help: &[String]) -> Result<(), Failure> {
    let [what, name] = help else {
        return Err(usage("-H takes a type and a name"));
    };
    match what.as_str() {
        "lexer" => {
            let lexer =
                Lexer::by_name(name).ok_or_else(|| Failure(format!("{what} not found!"), 1))?;
            println!("Help on the {} lexer:", lexer.name());
            println!("aliases: {}", lexer.aliases().join(", "));
            println!(
                "filenames: {}",
                lexer.filenames().collect::<Vec<_>>().join(", ")
            );
            println!(
                "mimetypes: {}",
                lexer.mimetypes().collect::<Vec<_>>().join(", ")
            );
            Ok(())
        }
        "formatter" => {
            let info = Formatter::all()
                .find(|f| f.aliases.contains(&name.as_str()))
                .ok_or_else(|| Failure(format!("{what} not found!"), 1))?;
            println!("Help on the {} formatter:", info.name);
            println!("{}", info.description);
            Ok(())
        }
        "filter" => Err(Failure(format!("{what} not found!"), 1)),
        _ => Err(usage("-H takes lexer, formatter or filter")),
    }
}
