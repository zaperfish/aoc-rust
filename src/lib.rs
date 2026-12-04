use std::fmt::Display;
use std::path::Path;
use std::path::PathBuf;
use std::time::{Duration, Instant};

pub type Solver = fn(&str) -> Option<String>;

// ---------------------------------------------------------------------------
// Macro Exports
// ---------------------------------------------------------------------------

/// Generates `main` for a day. Expects 'part_one' and 'part_two' functions.
#[macro_export]
macro_rules! solution {
    ($year:expr, $day:expr) => {
        #[allow(unused_imports)]
        use $crate::debug;

        fn main() {
            if let ::core::result::Result::Err(e) = $crate::run(
                match ::core::option_env!("CARGO_MANIFEST_DIR") {
                    ::core::option::Option::Some(dir) => ::std::path::Path::new(dir),
                    ::core::option::Option::None => ::std::path::Path::new("."),
                },
                $year,
                $day,
                |input: &str| part_one(input).map(|a| ::std::string::ToString::to_string(&a)),
                |input: &str| part_two(input).map(|a| ::std::string::ToString::to_string(&a)),
            ) {
                ::std::eprintln!("error: {e}");
                ::std::process::exit(1);
            }
        }
    };
}

/// 'eprintln!' which does not get compiled into release builds.
#[macro_export]
macro_rules! debug {
    ($($t:tt)*) => {{
        #[cfg(debug_assertions)]
        {
            eprintln!($($t)*);
        }
    }};
}

// ---------------------------------------------------------------------------
// EntryPoint
// ---------------------------------------------------------------------------

struct Puzzle {
    root: PathBuf,
    year: u16,
    day: u8,
    part_one: Solver,
    part_two: Solver,
}

pub fn run(
    root: &Path,
    year: u16,
    day: u8,
    part_one: Solver,
    part_two: Solver,
) -> Result<(), String> {
    let puzzle = Puzzle {
        root: root.to_path_buf(),
        year,
        day,
        part_one,
        part_two,
    };
    Cli::parse().command.execute(&puzzle)
}

// ---------------------------------------------------------------------------
// CLI
// ---------------------------------------------------------------------------

struct Cli {
    command: CliCommand,
}

enum CliCommand {
    Help,
    Run(Options),
}

#[derive(Debug, Default)]
enum Input {
    #[default]
    Puzzle,
    Stdin,
    File(PathBuf),
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Output {
    #[default]
    Pretty,
    Plain,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Part {
    #[default]
    Both,
    One,
    Two,
}

#[derive(Debug, Default)]
struct Options {
    input: Input,
    submit: bool,
    download: bool,
    part: Part,
    output: Output,
    bench: Option<Duration>,
}

const HELP: &str = "\
Usage: <DAY> [OPTIONS]
       cargo run [--release] --bin <DAY> -- [OPTIONS]

Options:
  -s, --submit        Submit the answer of the highest solved part
  -p, --part <PART>   Only run part 1 or 2
  -q, --quiet         Print the answer plainly
  -d, --download      Downloads the input to data/inputs/<DAY>.txt
  -f, --file <PATH>   Use the input file at <PATH> (- reads from stdin)
  -b, --bench [SECS]  Bench your solution with a given budget
  -h, --help          Print help

By default, the puzzle input is read from data/inputs/<DAY>.txt.

Examples:
    cargo run --bin day01 -- --download
    cargo run --release --bin day01 -- --submit
    cargo run --bin day01 -- -d -s
    echo \"someinput\" | cargo run --bin day01 -- -f -\
";

impl Cli {
    fn parse() -> Self {
        match Self::try_parse() {
            Ok(cli) => cli,
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(2);
            }
        }
    }

    fn try_parse() -> Result<Self, String> {
        let args: Vec<String> = std::env::args().skip(1).collect();
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        Ok(Cli {
            command: parse(&args, Options::default())?,
        })
    }
}

fn parse(args: &[&str], opts: Options) -> Result<CliCommand, String> {
    match args {
        [] => Ok(CliCommand::Run(opts)),
        ["-h" | "--help", ..] => Ok(CliCommand::Help),
        ["-s" | "--submit", rest @ ..] => parse(
            rest,
            Options {
                submit: true,
                ..opts
            },
        ),
        ["-p" | "--part", "1", rest @ ..] => parse(
            rest,
            Options {
                part: Part::One,
                ..opts
            },
        ),
        ["-p" | "--part", "2", rest @ ..] => parse(
            rest,
            Options {
                part: Part::Two,
                ..opts
            },
        ),
        ["-p" | "--part", other, ..] => return Err(format!("invalid part {other}")),
        ["-p" | "--part"] => return Err("--part needs 1 or 2".into()),
        ["-q" | "--quiet", rest @ ..] => parse(
            rest,
            Options {
                output: Output::Plain,
                ..opts
            },
        ),
        ["-d" | "--download", rest @ ..] => parse(
            rest,
            Options {
                download: true,
                ..opts
            },
        ),
        ["-f" | "--file", "-", rest @ ..] => parse(
            rest,
            Options {
                input: Input::Stdin,
                ..opts
            },
        ),
        ["-f" | "--file", path, rest @ ..] => parse(
            rest,
            Options {
                input: Input::File(PathBuf::from(path)),
                ..opts
            },
        ),
        ["-f" | "--file"] => Err("--file needs path".into()),
        ["-b" | "--bench", secs, rest @ ..] if parse_secs(secs).is_some() => parse(
            rest,
            Options {
                bench: parse_secs(secs),
                ..opts
            },
        ),
        ["-b" | "--bench", rest @ ..] => parse(
            rest,
            Options {
                bench: Some(Duration::from_secs(1)),
                ..opts
            },
        ),
        [other, ..] => Err(format!("unknown option {other}")),
    }
}

impl CliCommand {
    fn execute(self, puzzle: &Puzzle) -> Result<(), String> {
        let Puzzle {
            ref root,
            year,
            day,
            part_one,
            part_two,
        } = *puzzle;

        match self {
            CliCommand::Run(opts) => {
                if opts.download {
                    let path = root.join("data/inputs").join(format!("day{day:02}.txt"));
                    download(year, day, &path)?;
                }

                let input = match opts.input {
                    Input::Puzzle => get_input(root, year, day)?,
                    Input::Stdin => std::io::read_to_string(std::io::stdin())
                        .map_err(|e| format!("failed to read from stdin: {e}"))?,
                    Input::File(path) => std::fs::read_to_string(&path)
                        .map_err(|e| format!("failed to read from {}: {e}", path.display()))?,
                };

                let answers = Answers::solve(&input, &(part_one, part_two), opts.part);
                print_answers(&answers, opts.output, opts.part);

                if opts.submit {
                    let (part, answer) = answers.highest().ok_or("nothing to submit")?;
                    println!("\nSubmitting \"{answer}\" for part {part}:");
                    let res = submit(year, day, part, &answer)?;
                    println!("\n  {res}\n");
                }

                if let Some(budget) = opts.bench {
                    println!();
                    if opts.part != Part::Two {
                        println!("=== Bench Part 1 ===\n{}", bench(part_one, &input, budget))
                    }
                    if opts.part != Part::One {
                        println!("=== Bench Part 2 ===\n{}", bench(part_two, &input, budget))
                    }
                }
            }
            CliCommand::Help => {
                println!("{HELP}");
            }
        }
        Ok(())
    }
}

fn parse_secs(s: &str) -> Option<Duration> {
    s.parse::<f64>()
        .ok()
        .and_then(|f| Duration::try_from_secs_f64(f).ok())
}

fn print_answers(answers: &Answers, output: Output, part: Part) {
    match output {
        Output::Plain => {
            if part != Part::Two {
                if let Some(a) = &answers.part_one {
                    println!("{}", a)
                }
            }
            if part != Part::One {
                if let Some(a) = &answers.part_two {
                    println!("{}", a)
                }
            }
        }
        Output::Pretty => {
            if part != Part::Two {
                if let Some(a) = &answers.part_one {
                    println!("Part 1: {}", a);
                } else {
                    println!("Part 1: unsolved");
                }
            }
            if part != Part::One {
                if let Some(a) = &answers.part_two {
                    println!("Part 2: {}", a);
                } else {
                    println!("Part 2: unsolved");
                }
            }
        }
    }
}

fn get_input(root: &Path, _year: u16, day: u8) -> Result<String, String> {
    let path = root.join(format!("data/inputs/day{day:02}.txt"));
    std::fs::read_to_string(&path)
        .map_err(|e| format!("failed to read from {}: {e}", path.display()))
}

// ---------------------------------------------------------------------------
// Networking
// ---------------------------------------------------------------------------

const USER_AGENT: &str = "github.com/zaperfish/aoc-rust";

fn session() -> Result<String, String> {
    if let Ok(s) = std::env::var("ADVENT_OF_CODE_SESSION") {
        return Ok(s.trim().to_string());
    }
    let home = std::env::var_os("HOME").ok_or("HOME is not set")?;
    let path = std::path::Path::new(&home).join(".adventofcode.session");
    std::fs::read_to_string(&path)
        .map(|s| s.trim().to_string())
        .map_err(|e| format!("no session cookie found ({}: {e})", path.display()))
}

// ---------------------------------------------------------------------------
// Submitting
// ---------------------------------------------------------------------------

#[derive(Debug)]
enum SubmissionResult {
    Correct,
    Wrong(Option<String>),
    TooSoon(Option<String>),
    WrongLevel,
    Unknown,
}

impl From<&String> for SubmissionResult {
    fn from(html: &String) -> Self {
        if html.contains("That's the right answer") {
            SubmissionResult::Correct
        } else if html.contains("That's not the right answer") {
            let hint = if html.contains("too high") {
                Some("Too high".to_string())
            } else if html.contains("too low") {
                Some("Too low".to_string())
            } else {
                None
            };
            SubmissionResult::Wrong(hint)
        } else if html.contains("You gave an answer too recently") {
            let wait = html
                .split_once("You have")
                .and_then(|(_, rest)| rest.split_once("left"))
                .map(|(wait, _)| wait.trim().to_string());
            SubmissionResult::TooSoon(wait)
        } else if html.contains("You don't seem to be solving the right level") {
            SubmissionResult::WrongLevel
        } else {
            SubmissionResult::Unknown
        }
    }
}

impl Display for SubmissionResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SubmissionResult::Correct => {
                write!(f, "\x1b[92m*\\(^o^)/*\x1b[m That's the correct answer!")?;
            }
            SubmissionResult::Wrong(hint) => {
                write!(f, "\x1b[31m(>︿<)\x1b[m Wrong answer.",)?;
                if let Some(hint) = hint {
                    write!(f, " {hint}.")?;
                }
            }
            SubmissionResult::TooSoon(wait) => {
                write!(f, "(-.-) Too soon.",)?;
                if let Some(wait) = wait {
                    write!(f, " Please wait {wait}.")?;
                }
            }
            SubmissionResult::WrongLevel => {
                write!(f, "¯\\_(•_•)_/¯ You seem to be solving the wrong level.")?;
            }
            SubmissionResult::Unknown => {
                write!(f, "Could not deduce submission response from html",)?;
            }
        }
        Ok(())
    }
}

fn submit(year: u16, day: u8, part: u8, answer: &str) -> Result<SubmissionResult, String> {
    let session = session()?;
    let url = format!("https://adventofcode.com/{year}/day/{day}/answer");

    let output = std::process::Command::new("curl")
        .args([
            "--silent",
            "--show-error",
            "--fail",
            "--user-agent",
            USER_AGENT,
            "--cookie",
            &format!("session={session}"),
            "--data",
            &format!("level={part}"),
            "--data-urlencode",
            &format!("answer={answer}"),
            &url,
        ])
        .output()
        .map_err(|e| format!("could not run curl: {e}"))?;

    if !output.status.success() {
        return Err(format!(
            "request failed: {}",
            String::from_utf8_lossy(&output.stderr).trim(),
        ));
    }

    Ok(SubmissionResult::from(
        &String::from_utf8_lossy(&output.stdout).to_string(),
    ))
}

// ---------------------------------------------------------------------------
// Downloading
// ---------------------------------------------------------------------------

fn download(year: u16, day: u8, dst: &Path) -> Result<(), String> {
    if dst.exists() {
        return Ok(());
    }

    let session = session()?;
    build_dirs(dst)?;
    let url = format!("https://adventofcode.com/{year}/day/{day}/input");

    let output = std::process::Command::new("curl")
        .args([
            "--silent",
            "--show-error",
            "--fail",
            "--user-agent",
            USER_AGENT,
            "--cookie",
            &format!("session={session}"),
            "--output",
        ])
        .arg(dst)
        .arg(&url)
        .output()
        .map_err(|e| format!("could not run curl: {e}"))?;

    if !output.status.success() {
        let _ = std::fs::remove_file(dst);
        return Err(format!(
            "download failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    Ok(())
}

fn build_dirs(path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("could not create {}: {e}", parent.display()))?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Puzzle Solving
// ---------------------------------------------------------------------------

#[derive(Debug)]
struct Answers {
    part_one: Option<String>,
    part_two: Option<String>,
}

trait Solution {
    fn part_one(&self, input: &str) -> Option<String>;
    fn part_two(&self, input: &str) -> Option<String>;
}

impl Answers {
    fn solve<S>(input: &str, solution: &S, part: Part) -> Self
    where
        S: Solution,
    {
        let run_one = part != Part::Two;
        let run_two = part != Part::One;

        Self {
            part_one: if run_one {
                solution.part_one(input)
            } else {
                None
            },
            part_two: if run_two {
                solution.part_two(input)
            } else {
                None
            },
        }
    }

    fn highest(&self) -> Option<(u8, String)> {
        match self {
            Self {
                part_two: Some(a), ..
            } => Some((2, a.to_owned())),
            Self {
                part_one: Some(a),
                part_two: None,
            } => Some((1, a.to_owned())),
            Self {
                part_one: None,
                part_two: None,
            } => None,
        }
    }
}

impl<F1, F2, T1, T2> Solution for (F1, F2)
where
    F1: Fn(&str) -> Option<T1>,
    F2: Fn(&str) -> Option<T2>,
    T1: Display,
    T2: Display,
{
    fn part_one(&self, input: &str) -> Option<String> {
        self.0(input).map(|a| a.to_string())
    }

    fn part_two(&self, input: &str) -> Option<String> {
        self.1(input).map(|a| a.to_string())
    }
}

// ---------------------------------------------------------------------------
// Benching
// ---------------------------------------------------------------------------

struct Stats {
    runs: usize,
    min: Duration,
    max: Duration,
    mean: Duration,
    median: Duration,
}

impl Display for Stats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "{:<8}{:>10}", "runs:", self.runs)?;
        writeln!(f, "{:<8}{:>10.2?}", "min:", self.min)?;
        writeln!(f, "{:<8}{:>10.2?}", "max:", self.max)?;
        writeln!(f, "{:<8}{:>10.2?}", "mean:", self.mean)?;
        writeln!(f, "{:<8}{:>10.2?}", "median:", self.median)?;
        Ok(())
    }
}

fn bench(f: Solver, input: &str, budget: Duration) -> Stats {
    use std::hint::black_box;

    const MAX_RUNS: usize = 1000;
    let mut total = Duration::ZERO;
    let mut samples = Vec::new();

    // Warm-up. Pay for cold caches etc.
    black_box(f(black_box(input)));

    loop {
        let start = Instant::now();
        black_box(f(black_box(input)));
        let time = start.elapsed();

        total += time;
        samples.push(time);
        if total + samples.last().unwrap().clone() >= budget || samples.len() >= MAX_RUNS {
            break;
        }
    }
    samples.sort();

    Stats {
        min: samples.first().unwrap().clone(),
        max: samples.last().unwrap().clone(),
        mean: total / samples.len() as u32,
        median: samples[samples.len() / 2],
        runs: samples.len(),
    }
}
