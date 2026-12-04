//! The command line: subcommands, options and inputs.

use clap::{Args, Parser, Subcommand};
use xetal_base::{Diagnostic, LANG_NAME};

use crate::Host;

/// Full `-V` / `--version` block: version, copyright, license,
/// repository, then build information from `build.rs`.
const VERSION: &str = concat!(
    env!("CARGO_PKG_VERSION"),
    "\nCopyright (c) 2026 Michael A Wright\n",
    "License: ",
    env!("CARGO_PKG_LICENSE"),
    "\nRepository: ",
    env!("CARGO_PKG_REPOSITORY"),
    "\n\nBuild Information:\n  Host: ",
    env!("BUILD_HOST"),
    "\n  Commit: ",
    env!("GIT_HASH"),
    "\n  Timestamp: ",
    env!("BUILD_TIMESTAMP"),
);

/// A terse, statically typed, functional array language in ASCII.
#[derive(Parser)]
#[command(
    name = LANG_NAME,
    bin_name = "xetal",
    version = VERSION,
    long_about = "A terse, statically typed, functional array language whose \
                  source is plain ASCII. An underlined letter makes a name a \
                  function (`r_ev` is reverse), `_digits` give its axes \
                  (`o_-_2` rotates along axis 2), and a quoted function is \
                  an operand (`'+ r_/ v` reduces v by plus).",
    after_long_help = include_str!("cli_help.txt"),
    override_usage = "xetal [OPTIONS] [SCRIPT]\n       xetal [OPTIONS] <COMMAND>"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,
    /// A script to run (`xetal FILE` is `xetal run FILE`; for shebangs).
    pub script: Option<String>,
    /// The words after SCRIPT, the program's own, verbatim (`[]ARGS`).
    #[arg(value_name = "ARGS", requires = "script", allow_hyphen_values = true)]
    pub script_args: Vec<String>,
    /// Where pictures shown with []S_HOW are written, as NAME-1.svg,
    /// NAME-2.svg, ... (default: XETAL_DRAW, else the current directory).
    #[arg(long, global = true, value_name = "DIR")]
    pub draw: Option<String>,
    /// Read the events a program waits for ([]E_VENT, and lines for
    /// []R_EAD and []K_EY) from this file instead of standard input, one
    /// per line (`tick 0.016`, `down 120 80`, `key Up`; blank lines and
    /// # comments skipped); the end of the file is the end of input.
    #[arg(long, global = true, value_name = "FILE")]
    pub events: Option<String>,
    /// Draw nested arrays in plain ASCII (. ' - | > v e) instead of box
    /// characters, as APL2's DISPLAY did on plain terminals.
    #[arg(long, global = true)]
    pub ascii: bool,
    /// Print every array result boxed, flat ones too, as APL2's DISPLAY
    /// draws it (what d_isplay gives).
    #[arg(long = "box", global = true)]
    pub boxed: bool,
    /// Set a configuration fact NAME, which a macro tests with
    /// `@ c_fg< "NAME"` (repeatable; `cli` holds at the command line).
    #[arg(long = "cfg", global = true, value_name = "NAME")]
    pub cfg: Vec<String>,
}

/// Source given inline with `-e` or as a file path.
#[derive(Args)]
pub struct Input {
    /// Source text to process.
    #[arg(
        short = 'e',
        long = "expr",
        conflicts_with = "file",
        allow_hyphen_values = true
    )]
    pub expr: Option<String>,
    /// Source file to process.
    pub file: Option<String>,
}

/// `eval` and `run` options: type-checked unless `--untyped`.
#[derive(Args)]
pub struct EvalArgs {
    #[command(flatten)]
    pub input: Input,
    /// Skip the type checker (for experiments such as the Y combinator).
    #[arg(long)]
    pub untyped: bool,
    /// Seed `r_oll!` so a run can be repeated (default: XETAL_SEED, else
    /// unpredictable).
    #[arg(long)]
    pub seed: Option<u64>,
    /// Show each statement pretty-printed, then its output (a notebook).
    #[arg(long)]
    pub echo: bool,
    /// With --echo, pause this many milliseconds after each statement.
    #[arg(long, requires = "echo", value_name = "MS")]
    pub delay: Option<u64>,
}

/// `doc` options: the cross-reference as JSON, as a site, or its doc
/// tests.
#[derive(Args)]
#[command(group(clap::ArgGroup::new("output").required(true).args(["json", "out", "test"])))]
pub struct DocArgs {
    #[command(flatten)]
    pub input: Input,
    /// Print the model as JSON: every item of the file, its imports and
    /// the system macros, with type, doc comment, source and uses.
    #[arg(long)]
    pub json: bool,
    /// Write the documentation as a static site into DIR: an index, a
    /// page per file with its items, its source drawn decorated, every
    /// name linked to its definition and its uses.
    #[arg(long, value_name = "DIR")]
    pub out: Option<String>,
    /// Run the file's `## >>` examples and compare what each prints
    /// with the output shown under it (each doc block one session).
    #[arg(long)]
    pub test: bool,
    /// More programs and libraries documented in the same site or model
    /// (each file once, however many of them import it).
    #[arg(conflicts_with = "test", value_name = "MORE")]
    pub more: Vec<String>,
}

/// `lint` options: levels (lints, groups or `all`), or the catalog.
#[derive(Args)]
pub struct LintArgs {
    #[command(flatten)]
    pub input: Input,
    /// Do not report these lints or groups (repeatable).
    #[arg(short = 'A', long = "allow", value_name = "LINT")]
    pub allow: Vec<String>,
    /// Report these lints or groups as warnings (repeatable).
    #[arg(short = 'W', long = "warn", value_name = "LINT")]
    pub warn: Vec<String>,
    /// Report these lints or groups as errors: the command fails
    /// (repeatable).
    #[arg(short = 'D', long = "deny", value_name = "LINT")]
    pub deny: Vec<String>,
    /// Print what a lint checks, why, and an example.
    #[arg(long, value_name = "LINT", conflicts_with = "list")]
    pub explain: Option<String>,
    /// List every lint: group, default level and summary.
    #[arg(long)]
    pub list: bool,
    /// Rewrite FILE with the fixes that can be made surely, then report
    /// what is left.
    #[arg(long, conflicts_with_all = ["list", "explain"])]
    pub fix: bool,
    /// Let --fix rewrite a file that is not committed as it is (git could
    /// not undo the fix).
    #[arg(long, requires = "fix")]
    pub allow_dirty: bool,
    /// How findings are written: text on stderr, or json (one object a
    /// line on stdout, for editors).
    #[arg(long, value_enum, default_value_t = LintFormat::Text)]
    pub format: LintFormat,
}

/// `xetal lint --format`.
#[derive(Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum LintFormat {
    Text,
    Json,
}

impl LintArgs {
    /// The driver's request; the program is read here (unless only the
    /// catalog is asked for).
    pub fn request(&self, host: &Host) -> Result<xetal_linter::Request, Diagnostic> {
        let catalog = self.list || self.explain.is_some();
        let (expr, file) = (self.input.expr.as_deref(), self.input.file.as_deref());
        let input = match catalog {
            true => None,
            false => Some((file.unwrap_or("-e").to_string(), host.input(expr, file)?)),
        };
        Ok(xetal_linter::Request {
            input,
            allow: self.allow.clone(),
            warn: self.warn.clone(),
            deny: self.deny.clone(),
            explain: self.explain.clone(),
            list: self.list,
            fix: self.fix,
            allow_dirty: self.allow_dirty,
            json: self.format == LintFormat::Json,
        })
    }
}

/// `render` options: decorated Unicode by default.
#[derive(Args)]
pub struct RenderArgs {
    #[command(flatten)]
    pub input: Input,
    /// Convert decorated Unicode back to raw ASCII (validated by lexing).
    #[arg(long)]
    pub raw: bool,
    /// Print LaTeX math for a post-processor (KaTeX, MathJax, pdflatex).
    #[arg(long, conflicts_with = "raw")]
    pub latex: bool,
    /// Color the decorated form for a terminal; text that does not lex
    /// is shown as typed, in red, and never stops the rendering.
    #[arg(long, conflicts_with_all = ["raw", "latex"])]
    pub color: bool,
    /// Print the decorated form as HTML spans for a web page (classes
    /// c-builtin, c-number, ...), escaped; like --color, text that does
    /// not lex is shown as typed.
    #[arg(long, conflicts_with_all = ["raw", "latex", "color"])]
    pub html: bool,
    /// With --color or --html, rainbow delimiters: each bracket colored
    /// by its depth, a pair alike, a bracket with no pair in red (with
    /// --html, the classes c-depth0 to c-depth3 and c-unmatched).
    #[arg(long)]
    pub rainbow: bool,
}

/// `data` options.
#[derive(Args)]
pub struct DataArgs {
    #[command(flatten)]
    pub input: Input,
    /// Print each entry's type (`name : type`) instead of its value.
    #[arg(long)]
    pub types: bool,
    /// Print the file as JSON, an object of its entries (objects as JSON
    /// objects, texts as strings), for tools in other languages.
    #[arg(long, conflicts_with = "types")]
    pub json: bool,
}

#[derive(Subcommand)]
pub enum Command {
    /// Print the token stream.
    Lex(Input),
    /// Print the decorated Unicode form (or --raw, --latex).
    Render(RenderArgs),
    /// Draw an annotated diagram (SVG) of a line of source from a notes
    /// file: the decorated line with callouts anchored to its tokens.
    Diagram(Input),
    /// Print the program after macro expansion (imports and names as
    /// written).
    Expand(Input),
    /// Document a program or library: every item of it, of what it
    /// imports and of the system macros (--json, or a site with --out),
    /// or run its examples (--test).
    Doc(DocArgs),
    /// Print the surface AST or an ambiguity report.
    Parse(Input),
    /// Print the canonical form.
    Fmt(Input),
    /// Print a library with its bare top-level functions written h:.
    Migrate(Input),
    /// Check a program against the lints (style, suspicious code, ...);
    /// findings on stderr, failing if any is denied.
    Lint(LintArgs),
    /// Print the Core IR.
    Core(Input),
    /// Print the inferred type of each top-level item.
    Type(Input),
    /// Show the values of a .xtln data file through the reader, which
    /// runs nothing (XN3): each entry's name and value, as `xetal run`
    /// would print it, or `--types`.
    Data(DataArgs),
    /// Type-check, evaluate and print each result.
    Eval(EvalArgs),
    /// Type-check and run a program file.
    Run {
        file: String,
        /// Skip the type checker.
        #[arg(long)]
        untyped: bool,
        /// Seed `r_oll!` (default: XETAL_SEED, else unpredictable).
        #[arg(long)]
        seed: Option<u64>,
        /// Show each statement pretty-printed, then its output (a notebook).
        #[arg(long)]
        echo: bool,
        /// With --echo, pause this many milliseconds after each statement.
        #[arg(long, requires = "echo", value_name = "MS")]
        delay: Option<u64>,
        /// Run the program in FILE first, silently, then this one as its
        /// continuation, showing only this one's output (org-babel sessions).
        #[arg(long, value_name = "FILE", conflicts_with_all = ["echo", "untyped"])]
        context: Option<String>,
        /// The words after FILE, the program's own, verbatim, options
        /// and `--` included; the program reads them as `[]ARGS` (QD10).
        #[arg(value_name = "ARGS", allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Start an interactive session.
    Repl,
    /// Serve the Debug Adapter Protocol on standard input and output,
    /// for an editor's debugger (VS Code, Emacs dape, Neovim nvim-dap;
    /// docs/debugging.md).
    Dap {
        /// One JSON message a line instead of Content-Length headers
        /// (for transcripts and tests).
        #[arg(long)]
        lines: bool,
    },
    /// Debug a file in the terminal: the source with the stop and
    /// breakpoints, the stack, variables, watches and the array viewer
    /// (F5 continue, F10 over, F11 in, Shift-F11 out, Shift-F5 back, F9
    /// a breakpoint, q quit; docs/debugging.md).
    Debug {
        /// The program to debug.
        file: String,
        /// The seed r_oll! draws from (the same seed, the same run).
        #[arg(long, default_value_t = 0)]
        seed: u64,
        /// A line the program reads with []R_EAD (repeat for each).
        #[arg(long, value_name = "LINE")]
        input: Vec<String>,
        /// Print the screen as text after the keys given with --keys.
        #[arg(long)]
        screen: bool,
        /// With --screen, the keys pressed (`<F10>`, `<S-F5>`, `n`, ...).
        #[arg(
            long,
            requires = "screen",
            value_name = "KEYS",
            allow_hyphen_values = true
        )]
        keys: Option<String>,
        /// With --screen, the screen's size as COLSxROWS.
        #[arg(
            long,
            requires = "screen",
            value_name = "COLSxROWS",
            default_value = "120x32"
        )]
        size: String,
    },
    /// Explore an expression in the terminal: typed as written beside
    /// its rendering, run again when typing pauses, every part with
    /// the value it had; the cursor's expression is in focus, Tab moves
    /// to the values, Ctrl-T draws them as the tree, Esc quits.
    Explore {
        /// The program to explore.
        file: String,
        /// Print the screen as text after the keys given with --keys
        /// and the pause after them.
        #[arg(long)]
        screen: bool,
        /// With --screen, the keys pressed (`<Tab>`, `<Down>`, `x`, ...).
        #[arg(
            long,
            requires = "screen",
            value_name = "KEYS",
            allow_hyphen_values = true
        )]
        keys: Option<String>,
        /// With --screen, the screen's size as COLSxROWS.
        #[arg(
            long,
            requires = "screen",
            value_name = "COLSxROWS",
            default_value = "120x32"
        )]
        size: String,
    },
    /// Edit a file: ASCII left, live decorated view right, types below
    /// (Ctrl-S save, Ctrl-R run, Ctrl-Q quit).
    Edit {
        /// The file to edit (created on the first save if missing).
        file: String,
        /// Print the screen as text after the keys given with --keys,
        /// instead of editing (the browser's terminal page shows the
        /// same screen after the same keys).
        #[arg(long)]
        screen: bool,
        /// With --screen, the keys pressed: characters type themselves,
        /// names in angle brackets are keys (`<C-r>`, `<Enter>`, `<Tab>`,
        /// `<F5>`, `<lt>` for a `<`).
        #[arg(
            long,
            requires = "screen",
            value_name = "KEYS",
            allow_hyphen_values = true
        )]
        keys: Option<String>,
        /// With --screen, the screen's size as COLSxROWS.
        #[arg(
            long,
            requires = "screen",
            value_name = "COLSxROWS",
            default_value = "100x32"
        )]
        size: String,
    },
}

impl Command {
    pub fn stage(&self) -> &'static str {
        match self {
            Command::Lex(_) => "lex",
            Command::Render(_) => "render",
            Command::Diagram(_) => "diagram",
            Command::Expand(_) => "expand",
            Command::Doc(_) => "doc",
            Command::Parse(_) => "parse",
            Command::Fmt(_) => "fmt",
            Command::Migrate(_) => "migrate",
            Command::Lint(_) => "lint",
            Command::Core(_) => "core",
            Command::Type(_) => "type",
            Command::Data(_) => "data",
            Command::Eval(_) => "eval",
            Command::Run { .. } => "run",
            Command::Repl => "repl",
            Command::Dap { .. } => "dap",
            Command::Edit { .. } => "edit",
            Command::Debug { .. } => "debug",
            Command::Explore { .. } => "explore",
        }
    }

    /// `xetal FILE ARGS...`: a bare script, run as `xetal run FILE
    /// ARGS...` is (for shebangs).
    pub fn script(file: String, args: Vec<String>) -> Command {
        Command::Run {
            file,
            untyped: false,
            seed: None,
            echo: false,
            delay: None,
            context: None,
            args,
        }
    }

    /// The name its source is reported by: the file's path, or `-e`.
    pub fn origin(&self) -> String {
        let input = match self {
            Command::Run { file, .. } => return file.clone(),
            Command::Eval(EvalArgs { input, .. })
            | Command::Render(RenderArgs { input, .. })
            | Command::Doc(DocArgs { input, .. })
            | Command::Data(DataArgs { input, .. }) => input,
            Command::Lex(i)
            | Command::Expand(i)
            | Command::Parse(i)
            | Command::Fmt(i)
            | Command::Migrate(i)
            | Command::Core(i)
            | Command::Type(i)
            | Command::Diagram(i) => i,
            _ => return "-e".into(),
        };
        input.file.clone().unwrap_or_else(|| "-e".into())
    }

    /// The source this command operates on, if it takes one, read from
    /// the host's files.
    pub fn source(&self, host: &Host) -> Option<Result<String, Diagnostic>> {
        match self {
            Command::Lex(i)
            | Command::Expand(i)
            | Command::Parse(i)
            | Command::Fmt(i)
            | Command::Migrate(i)
            | Command::Core(i)
            | Command::Type(i)
            | Command::Diagram(i)
            | Command::Eval(EvalArgs { input: i, .. }) => {
                Some(host.input(i.expr.as_deref(), i.file.as_deref()))
            }
            Command::Render(RenderArgs { input: i, .. })
            | Command::Doc(DocArgs { input: i, .. })
            | Command::Data(DataArgs { input: i, .. }) => {
                Some(host.input(i.expr.as_deref(), i.file.as_deref()))
            }
            Command::Run { file, .. } => Some(host.input(None, Some(file))),
            Command::Lint(_)
            | Command::Repl
            | Command::Dap { .. }
            | Command::Edit { .. }
            | Command::Debug { .. }
            | Command::Explore { .. } => None,
        }
    }
}
