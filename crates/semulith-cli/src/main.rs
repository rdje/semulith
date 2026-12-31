//! User commands and report presentation (`docs/ARCHITECTURE.md` §4): this
//! binary calls the core and verification APIs and never duplicates behaviour
//! they own.
//!
//! Commands:
//!
//! - `semulith check-examples [--root DIR]` — run the graph and report checker
//!   (`P1-LAB.7`, T004) over the frozen `examples/` JSONL records: schema
//!   validation (the PACKAGE_CHECKS rows re-derived in Rust per RUST-01) and
//!   then the `docs/EVIDENCE_AND_GATES.md` §3 graph invariants. Prints the
//!   verdict report. Exit codes: 0 — no defects (the gate line reads `passed`
//!   or `incomplete`; `incomplete` is the honest state of the deliberately
//!   `planned` fixture evidence); 1 — the bundle is rejected, every finding
//!   named; 2 — the command could not run (usage, unreadable inputs).
//! - `semulith run <elf> [--profile NAME] [--steps N] [--base ADDR] [--size BYTES]
//!   [--trace-stores] [--trace-walks] [--events FILE]` — (`--events FILE`, rv64gc only, also writes the run's
//!   event stream to FILE: every boundary crossing and every retired step, `semulith-events-v1`,
//!   `LAB-BENCH.2` slice a; the printed trace is unchanged) — (`--trace-walks`, rv64gc only, follows the step
//!   trace with every page-table read that crossed the boundary, `P4-SYSTEM.14` a51-7) —
//!   execute a
//!   freestanding guest under the laboratory environment (`P1-LAB.8`, T006). The profile
//!   is a runtime selection (`P4-SYSTEM.2` slice h, the route flip): `rv64i-lab-v0` by
//!   default — byte-exact with the pre-flip CLI — or `rv64gc-lab-v0` through the
//!   privileged engine (delivery composition; the rv64i-scoped commands refuse the
//!   rv64gc profile by name). The rv64i run itself:
//!   load the ELF's PT_LOAD segments into the declared region, run the
//!   definitional interpreter for at most `steps` steps, and print one
//!   normalized observation per step — the same `(pc, word, writes, trap)`
//!   vocabulary `scripts/compare_traces.py` reduces the reference models to,
//!   so every model is compared through the one parser. With `--trace-stores`
//!   the step trace is followed by the run's data-store crossings, one
//!   `mem[W,0xADDR] <- 0xVALUE` line per successful store in execution order
//!   (the runner records every boundary crossing; the flag surfaces them — an
//!   observability option, not a semantics one; a faulted store wrote nothing
//!   and prints nothing, its trap already carried by the step). Exit codes: 0 — the
//!   run stopped on a trap or the step budget (a target observation, not an
//!   error); 1 — the model reported a model error or an undefined case; 2 —
//!   usage, unreadable inputs, or an ELF the loader refuses.
//! - `semulith board run <elf> [--board NAME] [--steps N] [--serial-input TEXT] [--serial-script FILE] [--serial-live FILE] [--frames FILE] [--disk FILE] [--disk-read-only FILE] [--design NAME@ADDRESS[:SOURCE]] [--simulator COMMAND] [--by-radio FILE] [--save-data FILE] [--other-machine COMMAND] [--network-record FILE] [--network-replay FILE] [--restarts N] [--boot-rom FILE] [--console uart|usb] [--serial-rate N] [--snapshot-after N] [--snapshot FILE] [--resume FILE] [--stop-at ADDRESS] [--save DIRECTORY] [--assembled]`
//!   and `semulith board probe` — run a program on `netboard-lab-v0`, `virtboard-lab-v0`, `computer-lab-v0`, `oddboard-lab-v0`,
//!   `clockboard-lab-v0`, `hifive1b-lab-v0`, `pico-lab-v0`, `pico-2-lab-v0`, `uno-r3-lab-v0` or
//!   `microbit-v2-lab-v0`, or the
//!   first one's firmware probes (`P5-BOARD.16`, `P5-BOARD.15`; the module `board` has the details).
//! - `semulith demo [--guest NAME] [--mutate NAME] [--json]` — run a tracked guest
//!   under the real or a mutated model (`LAB-BENCH.1`) and print the full
//!   observation trace with the judgement: the pinned expectation verdict, and —
//!   for mutated models — the first divergence against the clean run. Text for
//!   humans; `--json` emits the same shape the browser bench consumes. Exit
//!   codes: 0 — expectations met; 1 — a designated mutant broke them (the
//!   detector working, not an error); 2 — usage or an unknown name.
//!   The RV64GC demo supports text and two control models; its `--json` path
//!   refuses explicitly because the structured demo report is scalar-scoped.
//! - `semulith bundle --guest NAME [--mutate NAME] [--profile NAME]` — record the replay bundle
//!   (`P1-LAB.10`): run the guest under the named model and write the input bundle
//!   JSON (algorithm pins, platform, image digest, the recorded event choice, the
//!   step bound, and the recorded result) to stdout. Exit codes: 0 — recorded;
//!   2 — usage or an unknown name. RV64GC records a complete input checkpoint,
//!   trace and final CPU/environment receipt for production or a declared control model.
//! - `semulith replay <file.json> [--profile NAME]` — re-derive a recorded bundle's result from its
//!   recorded inputs (G-REPLAY). Identity is checked first — definition pins, then
//!   the image digest — and a drifted result is reported at the first differing
//!   observation. Exit codes: 0 — the replay is identical; 1 — a named mismatch or
//!   a refused identity; 2 — usage, unreadable input, or a malformed bundle.
//! - `semulith reduce --guest NAME --mutate NAME [--profile NAME]` — minimize the guest against the
//!   differential while retaining the original first divergence exactly (EVD-02),
//!   and print the retaining program, divergence and search status. Exit codes:
//!   0 — minimized; 1 — the case has no first-divergence to retain (the census
//!   class: a wrong behaviour observations cannot see); 2 — usage or an unknown
//!   name. RV64GC writes a replayable JSON pair to stdout and a summary to stderr;
//!   `--evaluations=2..512` bounds search, including original/final verification.
//! - `semulith snapshot <elf> --at N [--profile NAME] [--steps N] [--base ADDR] [--size BYTES]` —
//!   record the mid-execution state after N steps as a JSON snapshot record
//!   (`P2-SCALAR.7`, G-REPLAY's second half): the definition-identity pins, the
//!   region, the register file and pc, and the memory content sparse-encoded and
//!   digested. RV64I needs those owners; RV64GC additionally retains privilege,
//!   FP/CSR storage, TLB slots/FIFO, reservation and wait state, with bounded
//!   flat memory (P4-SYSTEM.16). Exit codes: 0 — recorded; 2 — usage, unreadable
//!   inputs, invalid bounds or the run ended before N.
//! - `semulith resume <file.json> [--profile NAME]` — resume from a recorded snapshot: identity and
//!   memory digest checked first (a mismatch refuses by name), then the continuation
//!   runs and prints in the `run` trace format. Exit codes: 0 — resumed;
//!   1 — GC continuation model error; 2 — usage,
//!   unreadable input, or a record refused.
//! - `semulith version` — the program's version and the SHA-256 of its own file. Exit codes:
//!   0 — printed; 2 — usage, or a file that cannot be read.
//! - `semulith bench [--iterations N] [--reps R] [--warmup W]` — the performance
//!   baseline (`P1-LAB.11`, RUST-04): run the four workload mixes (arithmetic,
//!   control, memory, fault) in ARCHITECTURE §6's three modes (untraced,
//!   instrumented — static and dyn — and diagnostic) on this named host, with
//!   allocation counts, and print the noise table (min/median/max/spread per cell).
//!   RUST-02 is checked as it measures: the modes must agree on every observable or
//!   the run is refused. No regression threshold is set. Exit codes: 0 — measured
//!   and all modes agree; 1 — a mode disagreement (RUST-02 broken); 2 — usage, an
//!   escaped workload, or a harness refusal. This binary installs the counting
//!   allocator (`semulith_verify::bench::alloc`) as its process allocator — two
//!   relaxed atomic adds per allocation for every command, the price of RUST-03
//!   being a number.

/// `print!`, for a program whose reader may leave: the standard one panics when standard output
/// is closed. This one says so, and the command ends with exit code 2.
macro_rules! print {
    ($($text:tt)*) => { $crate::say(format_args!($($text)*)) };
}
/// `println!`, in the same way.
macro_rules! println {
    () => { $crate::say(format_args!("\n")) };
    ($($text:tt)*) => { $crate::say(format_args!("{}\n", format_args!($($text)*))) };
}

mod board;

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use semulith_core::definition::{decode, INSNS};
use semulith_verify::bench::{self, Mix, Mode, Stats};
use semulith_verify::elf;

/// The runtime profile selection (`P4-SYSTEM.2` slice h — the route flip): the CLI's
/// definition was statically rv64i's until the flip; now `run` and `demo` take
/// `--profile=NAME`, defaulting to rv64i-lab-v0 (whose behavior is byte-exact what it
/// was). The commands whose machinery is rv64i-scoped today — bench (the workload
/// mixes) refuses rv64gc-lab-v0 by name. Its text demo has two named
/// full-profile fault controls, which its replay bundles and reducer also record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Profile {
    Rv64iLabV0,
    Rv64gcLabV0,
    E31LabV0,
    Hazard3LabV0,
}

impl Profile {
    fn by_name(name: &str) -> Option<Self> {
        match name {
            "rv64i-lab-v0" => Some(Self::Rv64iLabV0),
            "rv64gc-lab-v0" => Some(Self::Rv64gcLabV0),
            "e31-lab-v0" => Some(Self::E31LabV0),
            "hazard3-lab-v0" => Some(Self::Hazard3LabV0),
            _ => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Rv64iLabV0 => "rv64i-lab-v0",
            Self::Rv64gcLabV0 => "rv64gc-lab-v0",
            Self::E31LabV0 => "e31-lab-v0",
            Self::Hazard3LabV0 => "hazard3-lab-v0",
        }
    }

    /// The profile's instruction-address alignment in bits (rv64i 32; rv64gc 16 with C)
    /// — the profile's data, passed to the loader rather than assumed by it.
    fn ialign_bits(self) -> u64 {
        match self {
            Self::Rv64iLabV0 => 32,
            Self::Rv64gcLabV0 | Self::E31LabV0 | Self::Hazard3LabV0 => 16,
        }
    }

    /// The fetch alignment in bytes the memory fixture declares (the same datum).
    fn fetch_align(self) -> u64 {
        match self {
            Self::Rv64iLabV0 => 4,
            Self::Rv64gcLabV0 | Self::E31LabV0 | Self::Hazard3LabV0 => 2,
        }
    }

    /// Read a program for the profile's hart: a 32-bit hart runs 32-bit files.
    fn parse_elf(self, bytes: &[u8]) -> Result<elf::Image, elf::ElfError> {
        match self {
            Self::E31LabV0 | Self::Hazard3LabV0 => elf::parse32(bytes, self.ialign_bits()),
            Self::Rv64iLabV0 | Self::Rv64gcLabV0 => elf::parse(bytes, self.ialign_bits()),
        }
    }
}

/// Parse the shared `--profile=NAME` option out of a command's arguments: the default is
/// rv64i-lab-v0 (byte-exact with the pre-flip CLI), an unknown name is a usage error.
fn profile_arg(command: &str, args: &[String]) -> Result<(Profile, Vec<String>), ExitCode> {
    let mut profile = Profile::Rv64iLabV0;
    let mut rest = Vec::with_capacity(args.len());
    for arg in args {
        if let Some(name) = arg.strip_prefix("--profile=") {
            profile = match Profile::by_name(name) {
                Some(p) => p,
                None => {
                    return Err(usage(&format!(
                        "{command}: unknown profile '{name}' (one of: rv64i-lab-v0, rv64gc-lab-v0, e31-lab-v0, hazard3-lab-v0)"
                    )));
                }
            };
        } else {
            rest.push(arg.clone());
        }
    }
    if matches!(profile, Profile::E31LabV0 | Profile::Hazard3LabV0) && command != "run" {
        let name = profile.name();
        let why = format!("it runs programs: semulith run <elf> --profile {name}");
        return Err(not_wired(command, profile, &why));
    }
    Ok((profile, rest))
}

/// The named refusal every rv64i-scoped command answers `--profile=rv64gc-lab-v0` with
/// (the selection is honest: a command that cannot serve the profile says so, by name,
/// rather than running the wrong engine).
fn rv64gc_not_wired(command: &str, why: &str) -> ExitCode {
    not_wired(command, Profile::Rv64gcLabV0, why)
}

fn not_wired(command: &str, profile: Profile, why: &str) -> ExitCode {
    let name = profile.name();
    eprintln!("{command}: --profile={name} is not wired for this command — {why}");
    ExitCode::from(2)
}

use semulith_verify::fixtures::FlatMemory;
use semulith_verify::graph::{check_bundle, Bundle};
use semulith_verify::json::{self, Json};
use semulith_verify::mutate::{table_for, MUTATIONS};
use semulith_verify::reduce;
use semulith_verify::replay::{Bundle as ReplayBundle, CaseSpec, Replay};
use semulith_verify::report;
use semulith_verify::run::Stop;
use semulith_verify::schema;
use semulith_verify::snapshot::Snapshot;

const USAGE: &str = "semulith — the laboratory control surface\n\
                     usage: semulith check-examples [--root DIR]\n\
                     \x20       semulith run <elf> [--profile NAME] [--steps N] [--base ADDR] [--size BYTES] [--trace-stores] [--trace-walks] [--events FILE]\n\
                     \x20       semulith board run <elf> [--board NAME] [--steps N] [--serial-input TEXT] [--serial-script FILE] [--serial-live FILE] [--frames FILE] [--disk FILE] [--disk-read-only FILE] [--design NAME@ADDRESS[:SOURCE]] [--simulator COMMAND] [--by-radio FILE] [--save-data FILE] [--other-machine COMMAND] [--network-record FILE] [--network-replay FILE] [--restarts N] [--boot-rom FILE] [--console uart|usb] [--serial-rate N] [--snapshot-after N] [--snapshot FILE] [--resume FILE] [--stop-at ADDRESS] [--save DIRECTORY] [--assembled] · semulith board probe [--board NAME] · semulith board hardware --board NAME · semulith board simulator\n\
                     \x20       semulith events summary <file.jsonl> · semulith events chrome-trace <file.jsonl>\n\
\x20       semulith demo [--profile NAME] [--guest NAME] [--mutate NAME] [--json]\n\
                     \x20       semulith bundle --guest NAME [--mutate NAME] [--profile NAME]\n\
                     \x20       semulith replay <file.json> [--profile NAME]\n\
                     \x20       semulith snapshot <elf> --at N [--profile NAME] [--steps N] [--base ADDR] [--size BYTES]\n\
                     \x20       semulith resume <file.json> [--profile NAME]\n\
                     \x20       semulith reduce --guest NAME --mutate NAME [--profile NAME] [--evaluations N]\n\
                     \x20       semulith bench [--iterations N] [--reps R] [--warmup W]\n\
                     \x20       semulith version\n\
                     \x20       profiles: rv64i-lab-v0 (default) · e31-lab-v0, hazard3-lab-v0 (run) · rv64gc-lab-v0 (run, demo, snapshot, resume, bundle, replay;\n\
                     \x20       other commands refuse the rv64gc profile by name; GC snapshots allow up to 64 MiB)\n\
                     \x20       either spelling reads the same: --steps 3 or --steps=3\n";

/// The options that take a value. [`USAGE`] writes them `--name VALUE` and the command
/// parsers read `--name=VALUE`; both spellings are one request, so [`joined_option_values`]
/// joins them before dispatch. A test holds this list to the parsers and to [`USAGE`].
const VALUE_OPTIONS: &[&str] = &[
    "--at",
    "--base",
    "--board",
    "--boot-rom",
    "--console",
    "--by-radio",
    "--design",
    "--disk",
    "--disk-read-only",
    "--evaluations",
    "--events",
    "--frames",
    "--guest",
    "--iterations",
    "--mutate",
    "--network-record",
    "--network-replay",
    "--other-machine",
    "--profile",
    "--reps",
    "--restarts",
    "--resume",
    "--root",
    "--save",
    "--save-data",
    "--serial-input",
    "--serial-live",
    "--serial-rate",
    "--serial-script",
    "--simulator",
    "--size",
    "--snapshot",
    "--snapshot-after",
    "--steps",
    "--stop-at",
    "--warmup",
];

/// Join each `--name VALUE` into the `--name=VALUE` the command parsers read. A value
/// option with no value is refused by name; anything else passes through for its command
/// to judge, so an unknown option stays that command's refusal.
fn joined_option_values(args: &[String]) -> Result<Vec<String>, String> {
    let mut joined = Vec::with_capacity(args.len());
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        if VALUE_OPTIONS.contains(&arg.as_str()) {
            match rest.next() {
                Some(value) if !value.starts_with("--") => joined.push(format!("{arg}={value}")),
                _ => return Err(format!("{arg} needs a value")),
            }
        } else {
            joined.push(arg.clone());
        }
    }
    Ok(joined)
}

/// The process-wide counting allocator (`P1-LAB.11`): allocation counts are measured
/// per benchmark cell by resetting around the timed run; for every other command the
/// cost is two relaxed atomic adds per allocation.
#[global_allocator]
static COUNTING: bench::alloc::Counting = bench::alloc::Counting;

/// The platform's declared MainMemory region: base and size from the matched
/// profile (`reference/sail-rv64i-lab-v0.override.sexp` names the same region).
const DEFAULT_BASE: u64 = 0x8000_0000;
const DEFAULT_SIZE: u64 = 0x8000_0000;
const DEFAULT_STEPS: usize = 1_000_000;

/// Write `text` to standard output, or end the command.
fn say(text: std::fmt::Arguments<'_>) {
    use std::io::Write;
    if let Err(why) = std::io::stdout().write_fmt(text) {
        eprintln!("standard output: {why}");
        std::process::exit(2);
    }
}

fn main() -> ExitCode {
    let args: Result<Vec<String>, _> = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string())
        .collect();
    let args = match args {
        Ok(args) => args,
        Err(arg) => return usage(&format!("not UTF-8 text: {}", arg.display())),
    };
    let args = match joined_option_values(&args) {
        Ok(args) => args,
        Err(why) => return usage(&why),
    };
    match args.first().map(String::as_str) {
        Some("check-examples") => {
            let root = args
                .get(1)
                .map(String::as_str)
                .and_then(|a| a.strip_prefix("--root="))
                .map_or_else(|| PathBuf::from("."), PathBuf::from);
            check_examples(&root)
        }
        Some("run") => run_guest(&args[1..]),
        Some("board") => board::command(&args[1..]),
        Some("version") => version(&args[1..]),
        Some("demo") => demo(&args[1..]),
        Some("bundle") => bundle(&args[1..]),
        Some("replay") => replay(&args[1..]),
        Some("snapshot") => snapshot_cmd(&args[1..]),
        Some("resume") => resume_cmd(&args[1..]),
        Some("reduce") => reduce_cmd(&args[1..]),
        Some("bench") => bench_cmd(&args[1..]),
        Some("events") => events_cmd(&args[1..]),
        _ => {
            eprint!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

/// `semulith version`: the program's version, and the digest of its own file, by which another project can pin the very
/// build that it was checked with. Exit codes: 0 printed; 2 usage, or a file that cannot be read.
fn version(args: &[String]) -> ExitCode {
    if !args.is_empty() {
        return usage("version: takes nothing");
    }
    match std::env::current_exe().and_then(std::fs::read) {
        Ok(program) => {
            let digest = semulith_verify::sha256::sha256_hex(&program);
            println!("semulith {}", env!("CARGO_PKG_VERSION"));
            println!("build sha256:{digest}");
            ExitCode::SUCCESS
        }
        Err(why) => {
            eprintln!("version: this program cannot read its own file: {why}");
            ExitCode::from(2)
        }
    }
}

/// `semulith events summary FILE` / `semulith events chrome-trace FILE` (`LAB-BENCH.2` slice c): read a
/// `run --events` stream back — who talked to whom, or the same stream as a Chrome trace for Perfetto or
/// `chrome://tracing`. Exit codes: 0 printed; 1 the file is not a stream (the line named); 2 usage or unreadable.
fn events_cmd(args: &[String]) -> ExitCode {
    let (Some(action), Some(path), None) = (args.first(), args.get(1), args.get(2)) else {
        return usage("events: summary|chrome-trace <file.jsonl>");
    };
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("events: cannot read {path}: {e}");
            return ExitCode::from(2);
        }
    };
    let result = match action.as_str() {
        "summary" => semulith_verify::events::summary::summary(&text),
        "chrome-trace" => semulith_verify::events::summary::chrome_trace(&text),
        _ => return usage(&format!("events: unknown action {action}")),
    };
    match result {
        Ok(out) => {
            print!("{out}");
            ExitCode::from(0)
        }
        Err(why) => {
            eprintln!("events: {path}: refused — {why}");
            ExitCode::from(1)
        }
    }
}

fn read(root: &Path, rel: &str) -> Result<String, String> {
    std::fs::read_to_string(root.join(rel)).map_err(|e| format!("cannot read {rel}: {e}"))
}

fn read_records(root: &Path, rel: &str) -> Result<Vec<Json>, String> {
    let text = read(root, rel)?;
    let mut records = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let record = json::parse(line).map_err(|e| format!("{rel}: line {}: {e}", i + 1))?;
        records.push(record);
    }
    if records.is_empty() {
        return Err(format!("{rel}: the document contains no records"));
    }
    Ok(records)
}

fn check_examples(root: &Path) -> ExitCode {
    let run = (|| -> Result<(String, bool), String> {
        let examples = root.join("examples");
        let catalogues = [
            (
                "examples/requirements.jsonl",
                "schemas/requirement.schema.json",
            ),
            ("examples/evidence.jsonl", "schemas/evidence.schema.json"),
            (
                "examples/contract-obligations.jsonl",
                "schemas/contract-obligation.schema.json",
            ),
        ];

        // phase 1 — schema validity, the re-derived PACKAGE_CHECKS rows
        let mut schema_errors: Vec<String> = Vec::new();
        for (records_rel, schema_rel) in catalogues {
            let schema_text = read(root, schema_rel)?;
            let schema_doc = json::parse(&schema_text).map_err(|e| format!("{schema_rel}: {e}"))?;
            let schema = schema::validate_jsonl(&read(root, records_rel)?, &schema_doc)
                .map_err(|r| format!("{schema_rel}: {r}"))?;
            schema_errors.extend(schema.into_iter().map(|e| format!("{records_rel}: {e}")));
        }
        if !schema_errors.is_empty() {
            return Ok((
                format!("schema: {} error(s)\n", schema_errors.len())
                    + &schema_errors
                        .iter()
                        .map(|e| format!("  SCHEMA {e}\n"))
                        .collect::<String>(),
                false,
            ));
        }

        // phase 2 — the graph invariants over the parsed bundle
        let bundle = Bundle {
            requirements: read_records(root, "examples/requirements.jsonl")?,
            evidence: read_records(root, "examples/evidence.jsonl")?,
            obligations: read_records(root, "examples/contract-obligations.jsonl")?,
            context: json::parse(&read(root, "examples/fixture-context.json")?)
                .map_err(|e| format!("examples/fixture-context.json: {e}"))?,
            sources: json::parse(&read(root, "examples/sources.json")?)
                .map_err(|e| format!("examples/sources.json: {e}"))?,
        };
        let resolver = |path: &str| std::fs::read(examples.join(path)).ok();
        let report = check_bundle(&bundle, &resolver);
        Ok((report.render(&bundle), report.findings.is_empty()))
    })();

    match run {
        Ok((text, accepted)) => {
            print!("{text}");
            if accepted {
                ExitCode::from(0)
            } else {
                ExitCode::from(1)
            }
        }
        Err(why) => {
            eprintln!("check-examples: {why}");
            ExitCode::from(2)
        }
    }
}

fn run_guest(args: &[String]) -> ExitCode {
    let (profile, args) = match profile_arg("run", args) {
        Ok(parsed) => parsed,
        Err(code) => return code,
    };
    let mut elf_path: Option<&str> = None;
    let mut steps = DEFAULT_STEPS;
    let mut base = DEFAULT_BASE;
    let mut size = DEFAULT_SIZE;
    let mut trace_stores = false;
    let mut trace_walks = false;
    let mut events_path: Option<String> = None;
    for arg in &args {
        if let Some(n) = arg.strip_prefix("--steps=") {
            steps = match n.parse() {
                Ok(v) => v,
                Err(_) => return usage("run: --steps wants an integer"),
            };
        } else if let Some(v) = arg.strip_prefix("--base=") {
            base = match parse_u64(v) {
                Ok(v) => v,
                Err(_) => return usage("run: --base wants an address"),
            };
        } else if let Some(v) = arg.strip_prefix("--size=") {
            size = match parse_u64(v) {
                Ok(v) => v,
                Err(_) => return usage("run: --size wants a byte count"),
            };
        } else if arg == "--trace-stores" {
            trace_stores = true;
        } else if arg == "--trace-walks" {
            trace_walks = true;
        } else if let Some(v) = arg.strip_prefix("--events=") {
            events_path = Some(v.to_owned());
        } else if arg.starts_with("--") {
            return usage(&format!("run: unknown option {arg}"));
        } else if elf_path.is_none() {
            elf_path = Some(arg);
        } else {
            return usage("run: more than one ELF operand");
        }
    }
    if events_path.is_some() && profile == Profile::Rv64iLabV0 {
        return usage(
            "run: --events follows a hart with traps (--profile rv64gc-lab-v0, e31-lab-v0 or hazard3-lab-v0)",
        );
    }
    let Some(elf_path) = elf_path else {
        return usage("run: an ELF operand is required");
    };
    let bytes = match std::fs::read(elf_path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("run: cannot read {elf_path}: {e}");
            return ExitCode::from(2);
        }
    };
    let image = match profile.parse_elf(&bytes) {
        Ok(image) => image,
        Err(why) => {
            eprintln!("run: {elf_path}: refused — {why}");
            return ExitCode::from(2);
        }
    };
    let Some(top) = base.checked_add(size) else {
        eprintln!("run: the region [{base:#018x}, +{size:#x}) wraps the address space");
        return ExitCode::from(2);
    };
    let mut env = FlatMemory::with_fetch_align(base, size as usize, profile.fetch_align());
    for seg in &image.segments {
        let seg_end = seg.paddr.saturating_add(seg.memsz);
        if seg.paddr < base || seg_end > top {
            eprintln!(
                "run: segment at {:#018x} ({} byte(s)) lies outside the declared region [{:#018x}, {:#018x})",
                seg.paddr, seg.memsz, base, top
            );
            return ExitCode::from(2);
        }
        env.load_image(
            (seg.paddr - base) as usize,
            &bytes[seg.offset..seg.offset + seg.filesz],
        );
    }
    if profile != Profile::Rv64iLabV0 {
        let events = events_path.map(|path| EventsOut {
            path,
            profile: profile.name(),
            guest: elf_path.to_owned(),
            region: semulith_verify::events::Region {
                name: "memory",
                base,
                size,
            },
        });
        let traces = (trace_stores, trace_walks);
        use semulith_core::{state_e31, state_hazard3, state_rv64gc};
        return match profile {
            Profile::E31LabV0 => {
                let hart = state_e31::ArchitecturalState::zeroed_at(image.entry);
                run_hart(hart, &mut env, steps, traces, events)
            }
            Profile::Hazard3LabV0 => {
                let hart = state_hazard3::ArchitecturalState::zeroed_at(image.entry);
                run_hart(hart, &mut env, steps, traces, events)
            }
            Profile::Rv64gcLabV0 | Profile::Rv64iLabV0 => {
                let hart = state_rv64gc::ArchitecturalState::zeroed_at(image.entry);
                run_hart(hart, &mut env, steps, traces, events)
            }
        };
    }
    let (trace, crossings) = semulith_verify::run::run(&mut env, image.entry, steps);
    let mut out = format_steps(&trace.steps, 0);
    if trace_stores {
        // The store trace (P2-SCALAR.5 strand 2 — the ACT4 campaign's observation):
        // every successful data-store crossing, in execution order, spelled the way
        // sail's `--trace-mem` spells it so one extractor reads both models. A store
        // whose crossing failed (access fault / misaligned) wrote nothing and is absent
        // by construction — its observation is the step's trap line.
        for crossing in &crossings {
            if let semulith_verify::run::Crossing {
                request: semulith_core::env::Request::Store { width, addr, data },
                response: Ok(semulith_core::env::Response::StoreDone),
            } = crossing
            {
                let bytes = width.bytes();
                let masked = if bytes == 8 {
                    *data
                } else {
                    data & ((1 << (bytes * 8)) - 1)
                };
                out.push_str(&format!("mem[{bytes},0x{addr:016x}] <- 0x{masked:016x}\n"));
            }
        }
    }
    print!("{out}");
    match trace.stop {
        Stop::Budget | Stop::Trap => ExitCode::from(0),
        Stop::FetchFault { at } => {
            eprintln!(
                "run: fetch access fault at {at:#018x} (the final step carries the trap and no word)"
            );
            ExitCode::from(0)
        }
        Stop::Failed(error) => {
            eprintln!("run: model error: {error:?}");
            ExitCode::from(1)
        }
        Stop::Undefined(case) => {
            // The laboratory's D-RESERVED-DECODE policy converted the case into the
            // trace's final trap observation; the run did everything the profile
            // declares. The report keeps the case's source classification (SEM-07).
            eprintln!(
                "run: undefined case reported under the laboratory's reserved-decode policy: {case:?}"
            );
            ExitCode::from(0)
        }
    }
}

/// The rv64gc `run` path (`P4-SYSTEM.2` slice h): the delivery composition has no trap
/// stop, so the run executes up to the step budget through `exec_rv64gc`, with the
/// diagnostic policy's reserved-decode conversion one layer up (the same act the
/// verify-side runner performs). The step vocabulary is the rv64gc runner's own —
/// `[n] [mode] pc` plus the register changes; a delivered trap is control flow here, not
/// a terminal observation.
/// Records every successful data store the GC model makes at the environment boundary, so
/// `--trace-stores` observes the GC profile as it observes rv64i (P4-SYSTEM.15 slice a: the
/// flag was accepted for the GC profile and silently ignored — the run returned before the
/// store trace was written, and the campaign's extractor read an empty store trace).
struct RecordStores<'a> {
    inner: &'a mut FlatMemory,
    stores: Vec<(u64, u64, u64)>,
    /// Every page-table read that crossed the boundary, in order: the PTE's address and value.
    walks: Vec<(u64, u64)>,
}

impl semulith_core::env::Environment for RecordStores<'_> {
    fn request(
        &mut self,
        request: semulith_core::env::Request,
    ) -> Result<semulith_core::env::Response, semulith_core::env::BoundaryError> {
        let response = self.inner.request(request);
        if let (
            semulith_core::env::Request::WalkAccess { addr },
            Ok(semulith_core::env::Response::WalkAccess(value)),
        ) = (request, &response)
        {
            self.walks.push((addr, *value));
        }
        if let (
            semulith_core::env::Request::Store { width, addr, data },
            Ok(semulith_core::env::Response::StoreDone),
        ) = (request, &response)
        {
            let bytes = width.bytes();
            let masked = if bytes == 8 {
                data
            } else {
                data & ((1 << (bytes * 8)) - 1)
            };
            self.stores.push((bytes, addr, masked));
        }
        response
    }
}

/// Where `run --events` writes the stream, and what its header names.
struct EventsOut {
    path: String,
    profile: &'static str,
    guest: String,
    region: semulith_verify::events::Region,
}

impl EventsOut {
    /// Write the stream; a write that fails is the command's failure (2), named.
    fn write(&self, events: &[semulith_verify::events::Event]) -> Result<(), ExitCode> {
        let stream =
            semulith_verify::events::render(self.profile, &self.guest, &[self.region], events);
        std::fs::write(&self.path, stream).map_err(|e| {
            eprintln!("run: cannot write the event stream to {}: {e}", self.path);
            ExitCode::from(2)
        })
    }
}

fn run_hart(
    mut state: impl semulith_core::hart::Hart,
    env: &mut FlatMemory,
    steps: usize,
    (trace_stores, trace_walks): (bool, bool),
    events_out: Option<EventsOut>,
) -> ExitCode {
    use semulith_verify::run_rv64gc::Watch as _;
    let mut recording = RecordStores {
        inner: env,
        stores: Vec::new(),
        walks: Vec::new(),
    };
    let mut out = String::new();
    let mut events = Vec::new();
    for n in 0..steps {
        let pc = state.pc();
        let before: Vec<u64> = (0..32).map(|i| state.read_x(i)).collect();
        let mut hart = Vec::new();
        let outcome = if events_out.is_some() {
            let mut observe =
                semulith_verify::run_rv64gc::Watched::new(&mut recording, n as u64, &mut events);
            semulith_core::exec_rv64gc::step_observed(&mut state, &mut observe, &mut hart)
        } else {
            semulith_core::exec_rv64gc::step(&mut state, &mut recording)
        };
        match outcome {
            semulith_core::exec_rv64gc::StepRv64gc::Executed => {}
            semulith_core::exec_rv64gc::StepRv64gc::ReservedDecode { at, word } => {
                let from = state.mode();
                let handler =
                    semulith_core::privilege::trap_deliver(&mut state, 2, u64::from(word), at);
                hart.push(semulith_core::exec_rv64gc::HartEvent::Trap {
                    cause: 2,
                    tval: u64::from(word),
                    epc: at,
                    from,
                    to: state.mode(),
                    handler,
                });
                state.set_pc(handler);
            }
            semulith_core::exec_rv64gc::StepRv64gc::Failed(error) => {
                eprintln!("run: model error: {error:?}");
                if let Some(target) = &events_out {
                    for event in hart.drain(..) {
                        events.hart(n as u64, event);
                    }
                    events.failed(n as u64, &format!("{error:?}"));
                    if let Err(code) = target.write(&events) {
                        return code;
                    }
                }
                return ExitCode::from(1);
            }
        }
        if events_out.is_some() {
            let writes: Vec<(u8, u64)> = (0..32u8)
                .filter_map(|i| {
                    let now = state.read_x(i);
                    (now != before[i as usize]).then_some((i, now))
                })
                .collect();
            for event in hart.drain(..) {
                events.hart(n as u64, event);
            }
            events.retired(n as u64, pc, state.mode(), &writes);
        }
        out.push_str(&format!("[{n}] [{:?}]: 0x{pc:016x}\n", state.mode()));
        for i in 0..32u8 {
            let now = state.read_x(i);
            if now != before[i as usize] {
                out.push_str(&format!("x{i} <- 0x{now:016x}\n"));
            }
        }
    }
    if trace_stores {
        // The same spelling as the rv64i path's, so the campaign's one extractor reads both.
        for (bytes, addr, masked) in &recording.stores {
            out.push_str(&format!("mem[{bytes},0x{addr:016x}] <- 0x{masked:016x}\n"));
        }
    }
    if trace_walks {
        // Every page-table read, in order: `scripts/measure_walk_trace.py` holds these to the reference's.
        for (addr, value) in &recording.walks {
            out.push_str(&format!("ptw[0x{addr:016x}] -> 0x{value:016x}\n"));
        }
    }
    if let Some(target) = &events_out {
        if let Err(code) = target.write(&events) {
            return code;
        }
    }
    print!("{out}");
    ExitCode::from(0)
}

fn format_gc_steps(steps: &[semulith_verify::run_rv64gc::Step], first: usize) -> String {
    let mut out = String::new();
    for (i, step) in steps.iter().enumerate() {
        let n = first + i;
        out.push_str(&format!("[{n}] [{:?}]: 0x{:016x}\n", step.mode, step.pc));
        for (reg, value) in &step.writes {
            out.push_str(&format!("x{reg} <- 0x{value:016x}\n"));
        }
    }
    out
}

/// `semulith demo` — run a tracked guest under the real or a mutated model and print the
/// trace with its judgement. The detector's verdicts are the exit code: a mutant that is
/// caught exits 1 on purpose — that is the tool working, not an error.
fn demo(args: &[String]) -> ExitCode {
    let (profile, args) = match profile_arg("demo", args) {
        Ok(parsed) => parsed,
        Err(code) => return code,
    };
    let mut guest: Option<&str> = None;
    let mut mutation = "none";
    let mut json_out = false;
    for arg in &args {
        if let Some(name) = arg.strip_prefix("--guest=") {
            guest = Some(name);
        } else if let Some(name) = arg.strip_prefix("--mutate=") {
            mutation = name;
        } else if arg == "--json" {
            json_out = true;
        } else if arg.starts_with("--") {
            return usage(&format!("demo: unknown option {arg}"));
        } else {
            return usage("demo: unknown operand (options take --name=value form)");
        }
    }
    if profile == Profile::Rv64gcLabV0 {
        return demo_rv64gc(guest, mutation, json_out);
    }
    let guest = match guest {
        Some(name) => name,
        None => {
            return usage(&format!(
                "demo: --guest is required (one of: {}; mutations: {})",
                semulith_verify::guests::GUESTS
                    .iter()
                    .map(|g| g.name)
                    .collect::<Vec<_>>()
                    .join(", "),
                MUTATIONS
                    .iter()
                    .map(|(name, _)| *name)
                    .collect::<Vec<_>>()
                    .join(", ")
            ))
        }
    };
    let run = match report::run_guest(guest, mutation) {
        Ok(run) => run,
        Err(why) => {
            eprintln!("demo: {why}");
            return usage("demo: see --guest / --mutate");
        }
    };
    if json_out {
        println!("{}", report::to_json(&run));
    } else {
        print!("{}", demo_text(&run));
    }
    if run.expectations_met && run.census_met {
        ExitCode::from(0)
    } else {
        ExitCode::from(1)
    }
}

/// The rv64gc `demo` path (`P4-SYSTEM.2` slice h): run a tracked rv64gc guest through
/// the tracked engine and judge it against its specification-derived expectations — the
/// same assertions the verify-side corpus tests carry, printed for a human.
/// Named control models perturb the complete GC table; JSON refuses explicitly.
fn demo_rv64gc(guest: Option<&str>, mutation: &str, json_out: bool) -> ExitCode {
    use semulith_verify::model_rv64gc::Model;
    if json_out {
        return rv64gc_not_wired(
            "demo --json",
            "a structured RV64GC demo report is not implemented; this demo emits text",
        );
    }
    let model = match Model::from_mutation(mutation) {
        Ok(model) => model,
        Err(error) => return usage(&format!("demo: {error}")),
    };
    let Some(name) = guest else {
        return usage(&format!(
            "demo: --guest is required (one of: {})",
            semulith_verify::guests_rv64gc::GUESTS
                .iter()
                .map(|g| g.name)
                .collect::<Vec<_>>()
                .join(", ")
        ));
    };
    let Some(g) = semulith_verify::guests_rv64gc::GUESTS
        .iter()
        .find(|g| g.name == name)
    else {
        eprintln!("demo: unknown rv64gc guest '{name}'");
        return ExitCode::from(2);
    };
    let (trace, _env) = match semulith_verify::run_rv64gc::run_guest_with_model(g, model) {
        Ok(result) => result,
        Err(error) => return usage(&format!("demo: {error}")),
    };
    let mut out = String::new();
    if model != Model::Production {
        out.push_str(&format!("model: {}\n", model.name()));
    }
    for (n, step) in trace.steps.iter().enumerate() {
        out.push_str(&format!("[{n}] [{:?}]: 0x{:016x}\n", step.mode, step.pc));
        for (reg, value) in &step.writes {
            out.push_str(&format!("x{reg} <- 0x{value:016x}\n"));
        }
    }
    let mut met = trace.failed.is_none() && trace.steps.len() == g.executed_steps;
    for (i, expected) in g.expected.iter().enumerate() {
        if i >= trace.steps.len() || trace.steps[i].writes != expected.writes {
            met = false;
        }
    }
    let mut written: Vec<u8> = trace
        .steps
        .iter()
        .flat_map(|s| s.writes.iter().map(|(r, _)| *r))
        .collect();
    written.sort_unstable();
    for reg in g.never_written {
        if written.contains(reg) {
            met = false;
        }
    }
    out.push_str(&format!(
        "guest {name} ({}): expectations {}\n",
        Profile::Rv64gcLabV0.name(),
        if met { "met" } else { "NOT met" }
    ));
    if let Some(error) = &trace.failed {
        out.push_str(&format!("model error: {error}\n"));
    }
    if model != Model::Production {
        let reference = semulith_verify::run_rv64gc::run_guest(g).0;
        match reference
            .steps
            .iter()
            .zip(&trace.steps)
            .enumerate()
            .find(|(_, (a, b))| a != b)
        {
            Some((at, (reference, actual))) => {
                out.push_str(&format!("first difference at boundary {at}\nproduction:\n"));
                out.push_str(&format_gc_steps(std::slice::from_ref(reference), at));
                out.push_str(&format!("{}:\n", model.name()));
                out.push_str(&format_gc_steps(std::slice::from_ref(actual), at));
            }
            None => out.push_str("no differing paired boundary in this guest's trace\n"),
        }
    }
    print!("{out}");
    if met {
        ExitCode::from(0)
    } else {
        ExitCode::from(1)
    }
}

/// The bundle's model name for a demo-style mutation name: `none` is the production
/// model, everything else publishes as `mutant:<name>`.
fn bundle_model(mutation: &str) -> String {
    if mutation == "none" {
        "production".to_string()
    } else {
        format!("mutant:{mutation}")
    }
}

/// Resolve the tracked guest and mutation names the laboratory commands share.
fn tracked(
    guest_name: Option<&str>,
    mutation: &str,
) -> Result<&'static semulith_verify::guests::Guest, String> {
    let guest_name = guest_name.ok_or_else(|| {
        format!(
            "a --guest is required (one of: {})",
            semulith_verify::guests::GUESTS
                .iter()
                .map(|g| g.name)
                .collect::<Vec<_>>()
                .join(", ")
        )
    })?;
    let guest = semulith_verify::guests::GUESTS
        .iter()
        .find(|g| g.name == guest_name)
        .ok_or_else(|| format!("unknown guest '{guest_name}'"))?;
    if !MUTATIONS.iter().any(|(name, _)| *name == mutation) {
        return Err(format!("unknown mutation '{mutation}'"));
    }
    Ok(guest)
}

fn parse_guest_mutation(
    args: &[String],
    command: &str,
) -> Result<(&'static str, String), ExitCode> {
    let mut guest: Option<&str> = None;
    let mut mutation = "none";
    for arg in args {
        if let Some(name) = arg.strip_prefix("--guest=") {
            guest = Some(name);
        } else if let Some(name) = arg.strip_prefix("--mutate=") {
            mutation = name;
        } else if arg.starts_with("--") {
            return Err(usage(&format!("{command}: unknown option {arg}")));
        } else {
            return Err(usage(&format!(
                "{command}: unknown operand (options take --name=value form)"
            )));
        }
    }
    let guest = match tracked(guest, mutation) {
        Ok(guest) => guest,
        Err(why) => return Err(usage(&format!("{command}: {why}"))),
    };
    Ok((guest.name, mutation.to_string()))
}

/// `semulith bundle` — record the replay bundle for a tracked guest under a named model
/// and write it to stdout.
fn bundle(args: &[String]) -> ExitCode {
    let (profile, args) = match profile_arg("bundle", args) {
        Ok(parsed) => parsed,
        Err(code) => return code,
    };
    if profile == Profile::Rv64gcLabV0 {
        return bundle_rv64gc(&args);
    }
    let args = &args;
    let (guest_name, mutation) = match parse_guest_mutation(args, "bundle") {
        Ok(parsed) => parsed,
        Err(code) => return code,
    };
    let guest = semulith_verify::guests::GUESTS
        .iter()
        .find(|g| g.name == guest_name)
        .expect("tracked() returned a tracked guest");
    let spec = CaseSpec {
        model: bundle_model(&mutation),
        entry: guest.entry,
        base: guest.entry,
        size: 0x1_0000,
        budget: guest.executed_steps,
    };
    match ReplayBundle::record(&spec, guest.words) {
        Ok(bundle) => {
            println!("{}", bundle.to_json());
            ExitCode::from(0)
        }
        Err(why) => {
            eprintln!("bundle: {why}");
            ExitCode::from(2)
        }
    }
}

fn bundle_rv64gc(args: &[String]) -> ExitCode {
    use semulith_verify::model_rv64gc::Model;
    use semulith_verify::replay_rv64gc::BundleRv64gc;
    use semulith_verify::snapshot_rv64gc::SnapshotRv64gc;
    let mut guest = None;
    let mut model = Model::Production;
    for arg in args {
        if let Some(name) = arg.strip_prefix("--guest=") {
            guest = Some(name);
        } else if let Some(name) = arg.strip_prefix("--mutate=") {
            model = match Model::from_mutation(name) {
                Ok(model) => model,
                Err(error) => return usage(&format!("bundle: {error}")),
            };
        } else {
            return usage(&format!("bundle: unknown RV64GC option/operand {arg}"));
        }
    }
    let Some(name) = guest else {
        return usage("bundle: a --guest=NAME is required for RV64GC");
    };
    let Some(guest) = semulith_verify::guests_rv64gc::GUESTS
        .iter()
        .find(|g| g.name == name)
    else {
        return usage(&format!("bundle: unknown RV64GC guest '{name}'"));
    };
    let mut memory =
        semulith_verify::fixtures::FlatMemory::with_fetch_align(guest.entry, 0x10000, 2);
    memory.load_image(0, guest.image);
    let mut state = semulith_core::state_rv64gc::ArchitecturalState::zeroed_at(guest.entry);
    let result = SnapshotRv64gc::capture(
        &memory,
        &mut state,
        guest.entry,
        0,
        guest.executed_steps,
        guest.refusals,
    )
    .and_then(|snapshot| BundleRv64gc::record_with_model(snapshot, model));
    match result {
        Ok(bundle) => {
            println!("{}", bundle.to_json());
            ExitCode::from(0)
        }
        Err(error) => {
            eprintln!("bundle: {error}");
            ExitCode::from(2)
        }
    }
}

/// The one step-printing shape — the normalized observation vocabulary both `run` and
/// `resume` print (`resume` continues the step numbering at the snapshot's index).
fn format_steps(steps: &[semulith_verify::run::Step], first: usize) -> String {
    let mut out = String::new();
    for (i, s) in steps.iter().enumerate() {
        let n = first + i;
        match s.word {
            Some(word) => {
                let name = decode(word).map_or("<undecodable>", |insn| insn.name);
                out.push_str(&format!(
                    "[{n}] [M]: 0x{:016x} (0x{word:08x}) {name}\n",
                    s.pc
                ));
            }
            // The fetch-fault step: no word was fetched, so none is printed.
            None => out.push_str(&format!("[{n}] [M]: 0x{:016x} (fetch fault)\n", s.pc)),
        }
        for (reg, value) in &s.writes {
            out.push_str(&format!("x{reg} <- 0x{value:016x}\n"));
        }
        if let Some((cause, tval)) = s.trap {
            out.push_str(&format!("trap cause=0x{cause:02x} tval=0x{tval:016x}\n"));
        }
    }
    out
}

/// `semulith snapshot` — record the mid-execution state after `--at N` steps of a guest
/// ELF as a JSON snapshot record on stdout (`P2-SCALAR.7`). The record carries the whole
/// pending state of the selected profile and its definition identity. RV64GC also
/// retains privilege, FP, CSRs, TLB, reservation and wait owners (P4-SYSTEM.16).
fn snapshot_cmd(args: &[String]) -> ExitCode {
    let (profile, args) = match profile_arg("snapshot", args) {
        Ok(parsed) => parsed,
        Err(code) => return code,
    };
    let args = &args;
    let mut elf_path: Option<&str> = None;
    let mut steps = DEFAULT_STEPS;
    let mut at: Option<usize> = None;
    let mut base = DEFAULT_BASE;
    let mut size = if profile == Profile::Rv64gcLabV0 {
        semulith_verify::snapshot_rv64gc::MAX_MEMORY_BYTES
    } else {
        DEFAULT_SIZE
    };
    for arg in args {
        if let Some(n) = arg.strip_prefix("--steps=") {
            steps = match n.parse() {
                Ok(v) => v,
                Err(_) => return usage("snapshot: --steps wants an integer"),
            };
        } else if let Some(n) = arg.strip_prefix("--at=") {
            at = match n.parse() {
                Ok(v) => Some(v),
                Err(_) => return usage("snapshot: --at wants an integer"),
            };
        } else if let Some(v) = arg.strip_prefix("--base=") {
            base = match parse_u64(v) {
                Ok(v) => v,
                Err(_) => return usage("snapshot: --base wants an address"),
            };
        } else if let Some(v) = arg.strip_prefix("--size=") {
            size = match parse_u64(v) {
                Ok(v) => v,
                Err(_) => return usage("snapshot: --size wants a byte count"),
            };
        } else if arg.starts_with("--") {
            return usage(&format!("snapshot: unknown option {arg}"));
        } else if elf_path.is_none() {
            elf_path = Some(arg);
        } else {
            return usage("snapshot: more than one ELF operand");
        }
    }
    let Some(elf_path) = elf_path else {
        return usage("snapshot: an ELF operand is required");
    };
    let Some(at) = at else {
        return usage("snapshot: --at N is required — the snapshot point");
    };
    if at > steps {
        return usage("snapshot: --at exceeds --steps — the run never reaches the point");
    }
    let read = if profile == Profile::Rv64gcLabV0 {
        use std::io::Read;
        let limit = semulith_verify::snapshot_rv64gc::MAX_MEMORY_BYTES + 1024 * 1024;
        std::fs::File::open(elf_path).and_then(|f| {
            let mut bytes = Vec::new();
            f.take(limit + 1).read_to_end(&mut bytes)?;
            if bytes.len() as u64 > limit {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "RV64GC snapshot ELF exceeds 65 MiB",
                ));
            }
            Ok(bytes)
        })
    } else {
        std::fs::read(elf_path)
    };
    let bytes = match read {
        Ok(b) => b,
        Err(e) => {
            eprintln!("snapshot: cannot read {elf_path}: {e}");
            return ExitCode::from(2);
        }
    };
    let image = match profile.parse_elf(&bytes) {
        Ok(image) => image,
        Err(why) => {
            eprintln!("snapshot: {elf_path}: refused — {why}");
            return ExitCode::from(2);
        }
    };
    let Some(top) = base.checked_add(size) else {
        eprintln!("snapshot: the region [{base:#018x}, +{size:#x}) wraps the address space");
        return ExitCode::from(2);
    };
    if profile == Profile::Rv64gcLabV0
        && (size == 0
            || size > semulith_verify::snapshot_rv64gc::MAX_MEMORY_BYTES
            || steps > semulith_verify::snapshot_rv64gc::MAX_STEPS)
    {
        return usage("snapshot: RV64GC supports 1..=64 MiB and at most 1000000 steps");
    }
    let mut env = FlatMemory::with_fetch_align(base, size as usize, profile.ialign_bits() / 8);
    for seg in &image.segments {
        let seg_end = seg.paddr.saturating_add(seg.memsz);
        if seg.paddr < base || seg_end > top {
            eprintln!(
                "snapshot: segment at {:#018x} ({} byte(s)) lies outside the declared region [{:#018x}, {:#018x})",
                seg.paddr, seg.memsz, base, top
            );
            return ExitCode::from(2);
        }
        env.load_image(
            (seg.paddr - base) as usize,
            &bytes[seg.offset..seg.offset + seg.filesz],
        );
    }
    if profile == Profile::Rv64gcLabV0 {
        let mut state = semulith_core::state_rv64gc::ArchitecturalState::zeroed_at(image.entry);
        let trace = semulith_verify::run_rv64gc::run_from(&mut env, &mut state, at);
        if let Some(error) = trace.failed {
            eprintln!("snapshot: model error before checkpoint: {error}");
            return ExitCode::from(2);
        }
        return match semulith_verify::snapshot_rv64gc::SnapshotRv64gc::capture(
            &env,
            &mut state,
            image.entry,
            at,
            steps,
            &[],
        ) {
            Ok(snapshot) => {
                println!("{}", snapshot.to_json());
                ExitCode::from(0)
            }
            Err(error) => {
                eprintln!("snapshot: {error}");
                ExitCode::from(2)
            }
        };
    }
    let (trace, _crossings, state) = semulith_verify::run::run_state(
        &mut env,
        semulith_core::state::ArchitecturalState::zeroed_at(image.entry),
        at,
    );
    if trace.steps.len() < at {
        eprintln!(
            "snapshot: the run ended at step {} ({:?}) before the snapshot point {at} —              there is no mid-execution state there",
            trace.steps.len(),
            trace.stop
        );
        return ExitCode::from(2);
    }
    let snap = Snapshot::capture(&env, &state, base, size, image.entry, at, steps);
    println!("{}", snap.to_json());
    ExitCode::from(0)
}

/// `semulith resume` — resume from a recorded snapshot: identity and memory digest
/// checked first (a mismatch refuses by name, never a mis-replay), then the continuation
/// runs and prints in the `run` trace format, numbered from the snapshot's step.
fn resume_cmd(args: &[String]) -> ExitCode {
    let (profile, args) = match profile_arg("resume", args) {
        Ok(parsed) => parsed,
        Err(code) => return code,
    };
    let args = &args;
    let mut file: Option<&str> = None;
    for arg in args {
        if arg.starts_with("--") {
            return usage(&format!("resume: unknown option {arg}"));
        } else if file.is_none() {
            file = Some(arg);
        } else {
            return usage("resume: more than one operand");
        }
    }
    let Some(file) = file else {
        return usage("resume: a snapshot file is required");
    };
    let read = if profile == Profile::Rv64gcLabV0 {
        use std::io::Read;
        std::fs::File::open(file).and_then(|f| {
            let mut text = String::new();
            f.take(semulith_verify::snapshot_rv64gc::MAX_JSON_BYTES as u64 + 1)
                .read_to_string(&mut text)?;
            Ok(text)
        })
    } else {
        std::fs::read_to_string(file)
    };
    let text = match read {
        Ok(text) => text,
        Err(e) => {
            eprintln!("resume: cannot read {file}: {e}");
            return ExitCode::from(2);
        }
    };
    if profile == Profile::Rv64gcLabV0 {
        let result = semulith_verify::snapshot_rv64gc::SnapshotRv64gc::parse(&text)
            .and_then(|snap| snap.resume().map(|result| (snap.at_step(), result)));
        return match result {
            Ok((first, result)) => {
                if let Some(error) = result.trace.failed {
                    eprintln!("resume: model error: {error}");
                    return ExitCode::from(1);
                }
                print!("{}", format_gc_steps(&result.trace.steps, first));
                eprintln!(
                    "resume: {} continuation step(s) from step {first}",
                    result.trace.steps.len()
                );
                ExitCode::from(0)
            }
            Err(error) => {
                eprintln!("resume: {file}: refused — {error}");
                ExitCode::from(2)
            }
        };
    }
    let snap = match Snapshot::parse(&text) {
        Ok(snap) => snap,
        Err(why) => {
            eprintln!("resume: {file}: refused — {why}");
            return ExitCode::from(2);
        }
    };
    match snap.resume() {
        Ok(resumed) => {
            print!("{}", format_steps(&resumed.trace.steps, snap.at_step));
            eprintln!(
                "resume: {} continuation step(s) from step {}, stop {:?}",
                resumed.trace.steps.len(),
                snap.at_step,
                resumed.trace.stop
            );
            ExitCode::from(0)
        }
        Err(why) => {
            eprintln!("resume: {file}: refused — {why}");
            ExitCode::from(2)
        }
    }
}

/// `semulith replay` — re-derive a recorded bundle's result from its recorded inputs.
fn replay(args: &[String]) -> ExitCode {
    let (profile, args) = match profile_arg("replay", args) {
        Ok(parsed) => parsed,
        Err(code) => return code,
    };
    let args = &args;
    let mut file: Option<&str> = None;
    for arg in args {
        if arg.starts_with("--") {
            return usage(&format!("replay: unknown option {arg}"));
        } else if file.is_none() {
            file = Some(arg);
        } else {
            return usage("replay: more than one operand");
        }
    }
    let Some(file) = file else {
        return usage("replay: a bundle file is required");
    };
    let read = if profile == Profile::Rv64gcLabV0 {
        use std::io::Read;
        std::fs::File::open(file).and_then(|f| {
            let mut text = String::new();
            f.take(semulith_verify::replay_rv64gc::MAX_JSON_BYTES as u64 + 1)
                .read_to_string(&mut text)?;
            Ok(text)
        })
    } else {
        std::fs::read_to_string(file)
    };
    let text = match read {
        Ok(text) => text,
        Err(e) => {
            eprintln!("replay: cannot read {file}: {e}");
            return ExitCode::from(2);
        }
    };
    if profile == Profile::Rv64gcLabV0 {
        use semulith_verify::reduce_rv64gc::ReplayRecord;
        use semulith_verify::replay_rv64gc::ReplayRv64gc;
        let record = match ReplayRecord::parse(&text) {
            Ok(bundle) => bundle,
            Err(error) => {
                eprintln!("replay: {file}: refused — {error}");
                return ExitCode::from(2);
            }
        };
        let bundle = match record {
            ReplayRecord::Run(bundle) => bundle,
            ReplayRecord::Reduced(record) => {
                return match record.replay() {
                    Ok(difference) => {
                        println!("replay: identical reduction — original difference retained at boundary {} and both complete run receipts re-derived", difference.at);
                        ExitCode::from(0)
                    }
                    Err(error) => {
                        println!("replay: refused — {error}");
                        ExitCode::from(1)
                    }
                }
            }
        };
        return match bundle.replay() {
            Ok(ReplayRv64gc::Identical) => {
                if bundle.model() != semulith_verify::model_rv64gc::Model::Production {
                    println!("replay model: {}", bundle.model().name());
                }
                println!("replay: identical — {} boundaries and the final CPU/environment receipt re-derived", bundle.recorded_steps());
                ExitCode::from(0)
            }
            Ok(ReplayRv64gc::Mismatch { boundary, what }) => {
                match boundary {
                    Some(at) => println!("replay: MISMATCH at boundary {at}: {what}"),
                    None => println!("replay: MISMATCH in {what}"),
                }
                ExitCode::from(1)
            }
            Err(error) => {
                println!("replay: refused — {error}");
                ExitCode::from(1)
            }
        };
    }
    let bundle = match ReplayBundle::parse(&text) {
        Ok(bundle) => bundle,
        Err(why) => {
            eprintln!("replay: {file}: refused — {why}");
            return ExitCode::from(2);
        }
    };
    match bundle.replay() {
        Ok(Replay::Identical) => {
            println!(
                "replay: identical — {} step(s) and the stop '{}' re-derived from the recorded inputs",
                bundle.recorded.steps.len(),
                bundle.recorded.stop
            );
            ExitCode::from(0)
        }
        Ok(Replay::Mismatch(d)) => {
            println!(
                "replay: MISMATCH — recorded vs replay first diverge at aligned step {}: {}",
                d.at, d.what
            );
            ExitCode::from(1)
        }
        Ok(Replay::LengthMismatch { agreed, longer }) => {
            println!(
                "replay: LENGTH MISMATCH after {agreed} agreeing step(s) — {longer} continues; the recorded result does not reproduce"
            );
            ExitCode::from(1)
        }
        Err(why) => {
            println!("replay: refused — {why}");
            ExitCode::from(1)
        }
    }
}

/// `semulith reduce` — minimize a tracked guest against the differential, retaining the
/// original first divergence exactly.
fn reduce_cmd(args: &[String]) -> ExitCode {
    let (profile, args) = match profile_arg("reduce", args) {
        Ok(parsed) => parsed,
        Err(code) => return code,
    };
    if profile == Profile::Rv64gcLabV0 {
        return reduce_rv64gc_cmd(&args);
    }
    let args = &args;
    let (guest_name, mutation) = match parse_guest_mutation(args, "reduce") {
        Ok(parsed) => parsed,
        Err(code) => return code,
    };
    let guest = semulith_verify::guests::GUESTS
        .iter()
        .find(|g| g.name == guest_name)
        .expect("tracked() returned a tracked guest");
    let model = table_for(&mutation).expect("tracked() validated the mutation name");
    let case = reduce::Case {
        model: &model,
        reference: INSNS,
        entry: guest.entry,
        region_size: 0x1_0000,
        budget: guest.executed_steps,
    };
    match reduce::reduce(&case, guest.words) {
        Ok(reduction) => {
            println!(
                "reduce: {} under '{}' — {} → {} word(s) in {} evaluation(s)",
                guest.name,
                mutation,
                guest.words.len(),
                reduction.words.len(),
                reduction.evaluations
            );
            println!(
                "retained FIRST DIVERGENCE at aligned step {}: {}",
                reduction.retained.at, reduction.retained.what
            );
            println!(
                "search: {}",
                if reduction.one_minimal {
                    "1-minimal in word-deletion domain"
                } else {
                    "budget-limited; minimality not established"
                }
            );
            println!("retaining program (entry {:#018x}):", guest.entry);
            for (n, word) in reduction.words.iter().enumerate() {
                println!("  [{n}] 0x{word:08x}");
            }
            ExitCode::from(0)
        }
        Err(reduce::ReduceError::NoDivergence) => {
            eprintln!(
                "reduce: no first-divergence to retain — {} under '{}' agrees on the observations; a census-class wrong behaviour is not reducible on the trace",
                guest.name, mutation
            );
            ExitCode::from(1)
        }
    }
}

/// RV64GC reductions write a self-contained JSON reproducer to stdout.
fn reduce_rv64gc_cmd(args: &[String]) -> ExitCode {
    use semulith_verify::model_rv64gc::Model;
    use semulith_verify::reduce_rv64gc::{Case, ReduceError, Reproducer, MAX_EVALUATIONS};
    let mut guest = None;
    let mut model = Model::Production;
    let mut evaluation_limit = MAX_EVALUATIONS;
    for arg in args {
        if let Some(name) = arg.strip_prefix("--guest=") {
            guest = Some(name);
        } else if let Some(name) = arg.strip_prefix("--mutate=") {
            model = match Model::from_mutation(name) {
                Ok(model) => model,
                Err(error) => return usage(&format!("reduce: {error}")),
            };
        } else if let Some(value) = arg.strip_prefix("--evaluations=") {
            evaluation_limit = match value.parse::<usize>() {
                Ok(value) if (2..=MAX_EVALUATIONS).contains(&value) => value,
                _ => return usage("reduce: --evaluations wants 2..=512"),
            };
        } else {
            return usage(&format!("reduce: unknown RV64GC option/operand {arg}"));
        }
    }
    let Some(name) = guest else {
        return usage("reduce: a --guest=NAME is required for RV64GC");
    };
    let Some(guest) = semulith_verify::guests_rv64gc::GUESTS
        .iter()
        .find(|g| g.name == name)
    else {
        return usage(&format!("reduce: unknown RV64GC guest '{name}'"));
    };
    let case = Case {
        entry: guest.entry,
        budget: guest.executed_steps,
        refusals: guest.refusals,
        model,
        evaluation_limit,
    };
    match Reproducer::record(&case, guest.image) {
        Ok((record, reduction)) => {
            eprintln!(
                "reduce: {} under {} — {} -> {} bytes; {} evaluations; {}; retained boundary {}",
                guest.name,
                model.name(),
                guest.image.len(),
                reduction.image.len(),
                reduction.evaluations,
                if reduction.one_minimal {
                    "1-minimal in chunk-deletion domain"
                } else {
                    "budget-limited; minimality not established"
                },
                reduction.retained.at
            );
            println!("{}", record.to_json());
            ExitCode::from(0)
        }
        Err(ReduceError::Invalid(error)) => usage(&format!("reduce: {error}")),
        Err(error) => {
            eprintln!("reduce: {error}");
            ExitCode::from(1)
        }
    }
}

/// One measured cell: a mix in a mode — the noise summary, the per-step allocation
/// counts, and the last run's facts (kept for the cross-mode agreement check).
struct Cell {
    mode: Mode,
    stats: Stats,
    allocations: usize,
    bytes: usize,
    run: bench::ModeRun,
}

/// The host this baseline was measured on, named as the leaf requires: CPU brand where
/// the platform supplies one, kernel, and the rustc that built the binary. Best-effort
/// probes; a missing probe degrades the string, never the run.
fn host_identity() -> String {
    let probe = |program: &str, args: &[&str]| -> Option<String> {
        let out = std::process::Command::new(program)
            .args(args)
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
        (!text.is_empty()).then_some(text)
    };
    let cpu = probe("sysctl", &["-n", "machdep.cpu.brand_string"])
        .or_else(|| probe("sysctl", &["-n", "hw.model"]))
        .unwrap_or_else(|| std::env::consts::ARCH.to_string());
    let kernel = probe("uname", &["-sr"]).unwrap_or_else(|| std::env::consts::OS.to_string());
    let rustc = probe("rustc", &["--version"]).unwrap_or_else(|| "rustc unknown".to_string());
    format!("{cpu}; {kernel}; {rustc}")
}

/// `semulith bench` — the performance baseline. Measures every mix in every mode with
/// warmup + repeated reps, checks RUST-02 (the modes must agree on every observable) as
/// it measures, and prints the noise table. No threshold is set: RUST-04 requires the
/// noise to be characterized first, and this report is that characterization.
fn bench_cmd(args: &[String]) -> ExitCode {
    let (profile, args) = match profile_arg("bench", args) {
        Ok(parsed) => parsed,
        Err(code) => return code,
    };
    if profile == Profile::Rv64gcLabV0 {
        return rv64gc_not_wired(
            "bench",
            "the four workload mixes are rv64i instruction sequences on the rv64i engine; \
             an rv64gc bench is a later leaf",
        );
    }
    let args = &args;
    let mut iterations = 10000u32;
    let mut reps = 12usize;
    let mut warmup = 2usize;
    for arg in args {
        if let Some(n) = arg.strip_prefix("--iterations=") {
            match n.parse::<u32>() {
                Ok(v) if (1..=bench::MAX_ITERATIONS).contains(&v) => iterations = v,
                _ => {
                    return usage(&format!(
                        "bench: --iterations wants 1..={}",
                        bench::MAX_ITERATIONS
                    ))
                }
            }
        } else if let Some(n) = arg.strip_prefix("--reps=") {
            match n.parse() {
                Ok(v) if v > 0 => reps = v,
                _ => return usage("bench: --reps wants a positive integer"),
            }
        } else if let Some(n) = arg.strip_prefix("--warmup=") {
            match n.parse() {
                Ok(v) => warmup = v,
                _ => return usage("bench: --warmup wants an integer"),
            }
        } else {
            return usage(&format!("bench: unknown option {arg}"));
        }
    }

    println!("semulith bench — the performance baseline (P1-LAB.11)");
    println!("host: {}", host_identity());
    println!(
        "config: iterations={iterations}, warmup={warmup}, reps={reps}; wall-clock per run (std::time::Instant); allocations via the process-wide counting allocator"
    );
    println!(
        "noise: spread = (max\u{2212}min)/median over the reps, characterized BEFORE any threshold (RUST-04) — no regression threshold is set or implied by this report"
    );

    let mut broken = false;
    for mix in Mix::ALL {
        let budget = bench::budget_for(mix, iterations);
        let mut cells: Vec<Cell> = Vec::new();
        for mode in Mode::ALL {
            let mut samples: Vec<u64> = Vec::with_capacity(reps);
            let mut allocations = 0;
            let mut bytes = 0;
            let mut last_run: Option<bench::ModeRun> = None;
            for rep in 0..(warmup + reps) {
                let (mut env, words) = bench::prepare(mix, iterations);
                bench::alloc::reset();
                let start = Instant::now();
                let run = match bench::run_mode(mode, &mut env, &words, budget) {
                    Ok(run) => run,
                    Err(why) => {
                        eprintln!("bench: {} / {}: {}", mix.name(), mode.name(), why.0);
                        return ExitCode::from(2);
                    }
                };
                let elapsed = start.elapsed();
                let counted = bench::alloc::counts();
                if run.facts.stop != Stop::Trap {
                    eprintln!(
                        "bench: {} / {} did not terminate on its trap (stop: {:?}) — the workload escaped its loop, a bench defect",
                        mix.name(),
                        mode.name(),
                        run.facts.stop
                    );
                    return ExitCode::from(2);
                }
                if rep >= warmup {
                    samples.push(u64::try_from(elapsed.as_nanos()).unwrap_or(u64::MAX));
                    allocations = counted.0;
                    bytes = counted.1;
                }
                last_run = Some(run);
            }
            cells.push(Cell {
                mode,
                stats: bench::stats(&samples),
                allocations,
                bytes,
                run: last_run.expect("reps > 0, so a run exists"),
            });
        }

        // RUST-02, checked as we measure: the untraced facts against every traced mode,
        // and the recorded streams identical among the traced modes.
        let pivot = &cells[0];
        for cell in &cells[1..] {
            if let Err(why) =
                bench::agree(&pivot.run, &cell.run, (pivot.mode.name(), cell.mode.name()))
            {
                println!(
                    "  RUST-02 DISAGREEMENT in {}: {} vs {} — {why}",
                    mix.name(),
                    pivot.mode.name(),
                    cell.mode.name()
                );
                broken = true;
            }
        }
        if let Err(why) = bench::agree(&cells[1].run, &cells[2].run, ("static", "dyn")) {
            println!(
                "  RUST-02 DISAGREEMENT in {}: static vs dyn — {why}",
                mix.name()
            );
            broken = true;
        }
        if let Err(why) = bench::agree(&cells[2].run, &cells[3].run, ("dyn", "diagnostic")) {
            println!(
                "  RUST-02 DISAGREEMENT in {}: dyn vs diagnostic — {why}",
                mix.name()
            );
            broken = true;
        }

        let facts = &cells[0].run.facts;
        let census = facts.census;
        println!(
            "\nmix: {} — {} steps; census: {} fetches, {} loads, {} stores, {} faults",
            mix.name(),
            facts.steps,
            census.fetches,
            census.loads,
            census.stores,
            census.faults
        );
        println!(
            "  {:<19} {:>10} {:>10} {:>10} {:>8} {:>13} {:>11}",
            "mode", "ns/step", "min", "max", "spread", "allocs/step", "bytes/step"
        );
        for cell in &cells {
            let steps = cell.run.facts.steps as f64;
            println!(
                "  {:<19} {:>10.1} {:>10.1} {:>10.1} {:>7.2}% {:>13.2} {:>11.1}",
                cell.mode.name(),
                cell.stats.median as f64 / steps,
                cell.stats.min as f64 / steps,
                cell.stats.max as f64 / steps,
                cell.stats.spread_ppm as f64 / 10_000.0,
                cell.allocations as f64 / steps,
                cell.bytes as f64 / steps,
            );
        }
        let ratio = cells[2].stats.median as f64 / cells[1].stats.median.max(1) as f64;
        println!(
            "  static vs dynamic observer dispatch: \u{d7}{ratio:.3} (instrumented vs instrumented (dyn), medians)"
        );
        if broken {
            println!("  agreement: BROKEN — see above");
        } else {
            println!(
                "  agreement: OK — all modes agree on steps, stop, final state and census; every recorded observation stream is identical (RUST-02)"
            );
        }
    }

    if broken {
        println!("\nbench: RUST-02 BROKEN — a traced run changed the observations");
        ExitCode::from(1)
    } else {
        println!("\nbench: measured; every mode agrees on every mix (RUST-02 holds)");
        ExitCode::from(0)
    }
}

/// The human rendering of one judged run: the trace, then the verdict story.
fn demo_text(run: &report::GuestRun) -> String {
    let mut out = format!(
        "== {} under '{}' (entry {:#018x}) ==\n",
        run.guest, run.mutation, run.entry
    );
    for (n, step) in run.trace.steps.iter().enumerate() {
        match step.word {
            Some(word) => {
                let name = decode(word).map_or("<undecodable>", |insn| insn.name);
                out.push_str(&format!(
                    "  [{n}] 0x{:016x} (0x{word:08x}) {:<10}",
                    step.pc, name
                ));
            }
            // The fetch-fault step carries no word.
            None => out.push_str(&format!("  [{n}] 0x{:016x} (fetch fault)  ", step.pc)),
        }
        let mut notes = Vec::new();
        for (reg, value) in &step.writes {
            notes.push(format!("x{reg} <- 0x{value:016x}"));
        }
        if let Some((cause, tval)) = step.trap {
            notes.push(format!("trap cause=0x{cause:02x} tval=0x{tval:016x}"));
        }
        if !notes.is_empty() {
            out.push_str("   ");
            out.push_str(&notes.join(";  "));
        }
        out.push('\n');
    }
    out.push_str(&format!(
        "stop: {}   data crossings: {} (census pins {})\n",
        stop_name(&run.trace.stop),
        run.data_crossings,
        run.census_pinned
    ));
    if run.expectations_met {
        out.push_str("verdict: the pinned specification-derived expectations hold");
        if run.census_met {
            out.push_str("; the crossing census agrees\n");
        } else {
            out.push_str(
                "\nverdict: THE CROSSING CENSUS DISAGREES — the trace never betrayed it:\n",
            );
            out.push_str(&format!(
                "  {} data crossing(s) where the guest's source declares {} — an access the architectural observation vocabulary cannot see\n",
                run.data_crossings, run.census_pinned
            ));
        }
    } else {
        out.push_str("verdict: EXPECTATIONS BROKEN — the detector's answer:\n");
        match &run.divergence {
            Some(d) => out.push_str(&format!(
                "  FIRST DIVERGENCE at aligned step {}: {}\n",
                d.at, d.what
            )),
            None => out.push_str(&format!(
                "  the trace still agrees — caught by the crossing census ({} data crossing(s))\n",
                run.data_crossings
            )),
        }
    }
    out
}

fn stop_name(stop: &Stop) -> &'static str {
    match stop {
        Stop::Budget => "budget",
        Stop::Trap => "trap",
        Stop::FetchFault { .. } => "fetch fault",
        Stop::Failed(_) => "model error",
        Stop::Undefined(_) => "undefined case",
    }
}

fn parse_u64(text: &str) -> Result<u64, std::num::ParseIntError> {
    if let Some(hex) = text.strip_prefix("0x") {
        u64::from_str_radix(hex, 16)
    } else {
        text.parse()
    }
}

fn usage(why: &str) -> ExitCode {
    eprintln!("{why}\n{USAGE}");
    ExitCode::from(2)
}

#[cfg(test)]
mod tests {
    use super::{joined_option_values, USAGE, VALUE_OPTIONS};
    use std::collections::{BTreeMap, BTreeSet};

    fn joined(args: &[&str]) -> Result<Vec<String>, String> {
        let args: Vec<String> = args.iter().map(ToString::to_string).collect();
        joined_option_values(&args)
    }

    #[test]
    fn both_spellings_are_one_request() {
        assert_eq!(
            joined(&["run", "x.elf", "--steps", "3", "--base=0x10"]).unwrap(),
            ["run", "x.elf", "--steps=3", "--base=0x10"]
        );
    }

    #[test]
    fn a_value_option_with_no_value_is_refused_by_name() {
        for args in [&["run", "--steps"][..], &["run", "--steps", "--base=1"][..]] {
            assert_eq!(joined(args).unwrap_err(), "--steps needs a value");
        }
    }

    #[test]
    fn flags_and_unknown_options_pass_through_for_their_command() {
        let args = ["run", "--trace-stores", "--nope", "1"];
        assert_eq!(joined(&args).unwrap(), args);
    }

    /// A value option added to a parser or to the usage and missed here would be an
    /// `unknown option` again, in the spelling the usage shows.
    #[test]
    fn the_list_is_what_the_parsers_read_and_what_the_usage_shows() {
        let listed: BTreeSet<&str> = VALUE_OPTIONS.iter().copied().collect();
        let parsed: BTreeSet<&str> = [include_str!("main.rs"), include_str!("board.rs")]
            .into_iter()
            .flat_map(|source| {
                let tests = source.rfind("#[cfg(test)]").unwrap();
                source[..tests].split("strip_prefix(\"").skip(1)
            })
            .filter_map(|tail| tail.split_once("=\")").map(|(name, _)| name))
            .collect();
        assert_eq!(parsed, listed);
        let words: Vec<&str> = USAGE.split_whitespace().collect();
        let shown: BTreeSet<&str> = words
            .windows(2)
            .filter(|pair| {
                pair[1].starts_with(|c: char| c.is_ascii_uppercase()) || pair[1].contains('|')
            })
            .map(|pair| pair[0].trim_start_matches('['))
            .filter(|word| word.starts_with("--"))
            .collect();
        assert_eq!(shown, listed);
    }

    /// The page of the project's book on this program. The book is all that a user of it reads, so what the page
    /// leaves out does not exist for anybody.
    const COMMANDS: &str = include_str!("../../../docs/book/src/using/commands.md");

    type Options<'a> = BTreeMap<&'a str, BTreeSet<&'a str>>;

    /// Each command that a usage text shows, with its options.
    fn shown(usage: &str) -> Options<'_> {
        let commands = usage.split("semulith ").skip(1);
        let commands = commands.filter(|text| text.starts_with(|c: char| c.is_ascii_lowercase()));
        commands
            .map(|text| {
                let text = text.split(['\n', '·']).next().unwrap();
                let end = [" <", " [", " --"].iter().filter_map(|at| text.find(at));
                let name = &text[..end.min().unwrap_or(text.len())];
                let words = text.split([' ', '[', ']']);
                (
                    name.trim(),
                    words.filter(|word| word.starts_with("--")).collect(),
                )
            })
            .collect()
    }

    /// Each command that has a section in a page, with the options that have a row there.
    fn explained(page: &str) -> Options<'_> {
        let sections = page.split("\n## `semulith ").skip(1);
        sections
            .map(|section| {
                let (name, text) = section.split_once('`').unwrap();
                let rows = text.split("\n## ").next().unwrap().lines();
                let options = rows.filter_map(|row| row.strip_prefix("| `--"));
                let options = options.map(|row| row.split([' ', '`']).next().unwrap());
                (name, options.collect())
            })
            .collect()
    }

    #[test]
    fn the_book_explains_every_command_and_every_option_and_no_other() {
        let shown = shown(USAGE).into_iter().map(|(name, options)| {
            let options = options.iter().map(|option| &option[2..]);
            (name, options.collect())
        });
        assert_eq!(explained(COMMANDS), shown.collect::<Options>());
    }

    /// The two readers above see what is there.
    #[test]
    fn a_page_that_leaves_something_out_is_not_the_same() {
        let usage = "semulith — a name\n usage: semulith one two <x> [--a N] [--b]\n semulith three · semulith four --c C\n";
        let page = "\n## `semulith one two`\n| `--a N` | a |\n| `--b` | b |\n## `semulith three`\n--d\n\n## Else\n| `--e` |\n## `semulith four`\n| `--c C` |\n";
        let options = |list: &[&'static str]| list.iter().copied().collect::<BTreeSet<_>>();
        let wanted = [
            ("one two", options(&["--a", "--b"])),
            ("three", options(&[])),
            ("four", options(&["--c"])),
        ];
        assert_eq!(shown(usage), wanted.into_iter().collect());
        let wanted = [
            ("one two", options(&["a", "b"])),
            ("three", options(&[])),
            ("four", options(&["c"])),
        ];
        assert_eq!(explained(page), wanted.into_iter().collect());
    }
}
