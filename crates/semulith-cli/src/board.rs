//! `semulith board` — run a program on `netboard-lab-v0`, or the board's own firmware probes
//! (`P5-BOARD.16`).
//!
//! `semulith board run <elf>` places the program in RAM, starts the processor at its entry, and
//! runs until the program ends, crashes, or has spent its step budget. The board has no way to
//! switch off, so a program ends when nothing more can happen: it jumps to itself, or waits, and
//! no interrupt can come. It has crashed when a trap leads to a handler whose first instruction
//! traps to itself for ever, as when no handler was ever set. The program's console text goes to standard
//! output and nothing else does, so it can be redirected; what became of the run goes to standard
//! error. Exit codes: 0 the program ended; 1 it did not; 2 usage, or a file that cannot be used.
//!
//! `semulith board probe` runs each firmware probe and prints what it found. Exit codes: 0 all
//! passed; 1 otherwise.
use crate::usage;
use semulith_board::netboard::{map, Netboard, Stop};
use semulith_board::{lan9118, probe};
use semulith_core::exec_rv64gc::HartEvent;
use semulith_core::interrupts;
use semulith_core::privilege::PrivilegedHart;
use semulith_core::state_rv64gc::{ArchitecturalState, CSR_MCYCLE, CSR_MINSTRET, CSR_STIMECMP};
use semulith_verify::elf;
use semulith_verify::events::summary::cause_name;
use std::io::Write;
use std::process::ExitCode;

const DEFAULT_STEPS: u64 = 100_000_000;
/// The processor has the C extension, so an instruction starts at any even address.
const IALIGN_BITS: u64 = 16;

pub fn command(args: &[String]) -> ExitCode {
    match args.split_first() {
        Some((action, rest)) if action == "run" => match Request::read(rest) {
            Ok(request) => run(&request),
            Err(why) => usage(&format!("board run: {why}")),
        },
        Some((action, [])) if action == "probe" => probes(),
        Some((action, _)) if action == "probe" => usage("board probe: takes no operand"),
        _ => usage("board: run <elf> | probe"),
    }
}

struct Request {
    program: String,
    steps: u64,
    serial_input: String,
    frames: Option<String>,
}

impl Request {
    fn read(args: &[String]) -> Result<Self, String> {
        let mut program = None;
        let mut request = Self {
            program: String::new(),
            steps: DEFAULT_STEPS,
            serial_input: String::new(),
            frames: None,
        };
        for arg in args {
            if let Some(steps) = arg.strip_prefix("--steps=") {
                request.steps = steps.parse().map_err(|_| "--steps wants an integer")?;
            } else if let Some(text) = arg.strip_prefix("--serial-input=") {
                request.serial_input = text.to_owned();
            } else if let Some(path) = arg.strip_prefix("--frames=") {
                request.frames = Some(path.to_owned());
            } else if arg.starts_with("--") {
                return Err(format!("unknown option {arg}"));
            } else if program.replace(arg.clone()).is_some() {
                return Err("more than one program".to_owned());
            }
        }
        request.program = program.ok_or("a program is required, as an ELF file")?;
        Ok(request)
    }
}

/// The frames a file lists, one a line in hexadecimal, without their check sequence: the wire adds
/// it, and fills a short frame. A line may end with a `#` comment.
fn frames(text: &str) -> Result<Vec<Vec<u8>>, String> {
    let mut frames = Vec::new();
    for (number, line) in (1..).zip(text.lines()) {
        let digits: String = line
            .split('#')
            .next()
            .unwrap_or_default()
            .split_whitespace()
            .collect();
        if digits.is_empty() {
            continue;
        }
        let bytes: Option<Vec<u8>> = digits
            .as_bytes()
            .chunks(2)
            .map(|pair| match pair {
                // `from_str_radix` alone would take a sign for a digit.
                [high, low] if high.is_ascii_hexdigit() && low.is_ascii_hexdigit() => {
                    u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok()
                }
                _ => None,
            })
            .collect();
        match bytes {
            Some(frame) if frame.len() >= 14 => frames.push(lan9118::on_the_wire(&frame)),
            Some(_) => {
                return Err(format!(
                    "line {number}: shorter than two addresses and a type"
                ))
            }
            None => return Err(format!("line {number}: not pairs of hexadecimal digits")),
        }
    }
    Ok(frames)
}

/// A synchronous trap, for the report.
#[derive(Clone, Copy)]
struct Trap {
    cause: u64,
    value: u64,
    at: u64,
}

impl std::fmt::Display for Trap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = cause_name(&format!("{:#x}", self.cause));
        write!(f, "{name} at {:#x}, value {:#x}", self.at, self.value)
    }
}

/// Whether time alone can still bring `hart` an interrupt. Only its own timer can turn up without
/// an instruction on this board, which drives no level
/// (`OB-GC-ENV-INTERRUPT-SOURCES-V6`), so the processor's own rules are asked as if
/// the timer had expired. A waiting processor wakes for any enabled interrupt, whether or not it
/// would be taken.
fn may_be_interrupted(hart: &mut ArchitecturalState) -> bool {
    let due = hart.csr_raw(CSR_STIMECMP);
    hart.csr_write_raw(CSR_STIMECMP, 0);
    let may = if hart.hart_state().is_waiting() {
        interrupts::wake_pending(hart)
    } else {
        interrupts::pending(hart).is_some()
    };
    hart.csr_write_raw(CSR_STIMECMP, due);
    may
}

/// Whether `hart`, which has just stayed where it was, stays there for ever. A jump to itself may
/// have written the register it jumps through, so it is tried once more. The second jump writes
/// the same value again, so the pc and the two counters are all there is to put back, and a jump
/// reaches no device.
fn stays_for_ever(board: &mut Netboard, hart: &mut ArchitecturalState) -> bool {
    if may_be_interrupted(hart) {
        return false;
    }
    if hart.hart_state().is_waiting() {
        return true;
    }
    let pc = hart.pc();
    let counters = [CSR_MCYCLE, CSR_MINSTRET].map(|counter| (counter, hart.csr_raw(counter)));
    let stayed = matches!(board.run(hart, 1), Stop::Steps) && hart.pc() == pc;
    hart.set_pc(pc);
    for (counter, value) in counters {
        hart.csr_write_raw(counter, value);
    }
    stayed
}

/// Run `hart` until its program ends, crashes, or has taken `budget` steps: how it ended, or why
/// it did not.
fn until_it_ends(
    board: &mut Netboard,
    hart: &mut ArchitecturalState,
    budget: u64,
) -> Result<String, String> {
    let mut events = Vec::new();
    let mut last: Option<Trap> = None;
    // The first of the traps that the latest steps took without a break.
    let mut chain: Option<Trap> = None;
    for step in 1..=budget {
        let from_pc = hart.pc();
        match board.run_observed(hart, 1, &mut events) {
            Stop::Steps => {}
            Stop::Failed(error) => return Err(format!("the model failed: {error:?}")),
        }
        let quiet = events.is_empty();
        let before = chain.take();
        for event in events.drain(..) {
            let HartEvent::Trap {
                cause,
                tval,
                epc,
                from,
                to,
                handler,
            } = event
            else {
                continue;
            };
            let trap = Trap {
                cause,
                value: tval,
                at: epc,
            };
            last = Some(trap);
            let first = before.unwrap_or(trap);
            // A second trap in a row is at the first instruction of a handler. When it stays in
            // its mode it leads there again and changes nothing that matters, so the next will be
            // the same. After a first one that instruction may yet succeed: a trap changes the
            // mode that `mstatus.MPRV` selects.
            if before.is_some() && from == to && !may_be_interrupted(hart) {
                return Err(format!(
                    "crashed after {step} steps: {first}, and no handler runs at {handler:#x}"
                ));
            }
            chain = Some(first);
        }
        if quiet && hart.pc() == from_pc && stays_for_ever(board, hart) {
            return Ok(format!("ended after {step} steps"));
        }
    }
    let trap = last.map_or_else(String::new, |trap| format!("; its last trap: {trap}"));
    Err(format!("still running after {budget} steps{trap}"))
}

/// Place what `image` loads in the board's RAM.
fn load(board: &mut Netboard, image: &elf::Image, bytes: &[u8]) -> Result<(), String> {
    let mut placed: Vec<std::ops::Range<u64>> = Vec::new();
    // An empty segment has no bytes to lie anywhere.
    for segment in image.segments.iter().filter(|segment| segment.memsz > 0) {
        let part = &bytes[segment.offset..segment.offset + segment.filesz];
        // RAM reads zero where the file has nothing, so only the end of the segment matters.
        let fits = map::RAM0.offset(segment.paddr, segment.memsz).is_some();
        if !fits || board.load_image(segment.paddr, part).is_err() {
            return Err(format!(
                "{} bytes at {:#x} lie outside RAM, {:#x} to {:#x}",
                segment.memsz,
                segment.paddr,
                map::RAM0.base,
                map::RAM0.base + map::RAM0.size
            ));
        }
        let range = segment.paddr..segment.paddr + segment.memsz;
        if placed
            .iter()
            .any(|p| p.start < range.end && range.start < p.end)
        {
            return Err(format!("two of its parts overlap at {:#x}", range.start));
        }
        placed.push(range);
    }
    if !placed.iter().any(|part| part.contains(&image.entry)) {
        let entry = image.entry;
        return Err(format!("it starts at {entry:#x}, where it loads nothing"));
    }
    Ok(())
}

fn run(request: &Request) -> ExitCode {
    let refused = |what: &str, why: &dyn std::fmt::Display| {
        eprintln!("board run: {what}: {why}");
        ExitCode::from(2)
    };
    let recorded = match &request.frames {
        None => Vec::new(),
        Some(path) => match std::fs::read_to_string(path) {
            Err(why) => return refused(path, &why),
            Ok(text) => match frames(&text) {
                Err(why) => return refused(path, &why),
                Ok(frames) => frames,
            },
        },
    };
    let bytes = match std::fs::read(&request.program) {
        Ok(bytes) => bytes,
        Err(why) => return refused(&request.program, &why),
    };
    let image = match elf::parse(&bytes, IALIGN_BITS) {
        Ok(image) => image,
        Err(why) => return refused(&request.program, &why),
    };
    let mut board = Netboard::new(request.serial_input.as_bytes(), &recorded);
    if let Err(why) = load(&mut board, &image, &bytes) {
        return refused(&request.program, &why);
    }
    let mut hart = ArchitecturalState::zeroed_at(image.entry);
    let end = until_it_ends(&mut board, &mut hart, request.steps);
    let console = board.console();
    let unfinished = console.last().is_some_and(|&byte| byte != b'\n');
    let mut out = std::io::stdout();
    if let Err(why) = out.write_all(console).and_then(|()| out.flush()) {
        return refused("standard output", &why);
    }
    if unfinished {
        eprintln!(); // the report gets a line of its own on a terminal that shows both
    }
    report(&mut board, &hart, &end)
}

/// What became of the run, on standard error.
fn report(
    board: &mut Netboard,
    hart: &ArchitecturalState,
    end: &Result<String, String>,
) -> ExitCode {
    let (Ok(how) | Err(how)) = end;
    eprintln!(
        "board run: {how}; pc = {:#x}, x10 = {:#x}",
        hart.pc(),
        hart.read_x(10)
    );
    for (number, frame) in (1..).zip(board.network()) {
        let digits: String = frame.iter().map(|byte| format!("{byte:02x}")).collect();
        eprintln!("frame {number} sent, {} bytes: {digits}", frame.len());
    }
    if board.eth0().unread_frames() > 0 {
        eprintln!(
            "recorded frames that never arrived: {}",
            board.eth0().unread_frames()
        );
    }
    let (unsent, unread) = board.uart0().left_over();
    if unsent > 0 {
        eprintln!("characters never sent, with the transmitter off: {unsent}");
    }
    if unread > 0 {
        eprintln!("characters of the serial input never read: {unread}");
    }
    let (serial, network) = (board.uart0().notes(), board.eth0().notes());
    if serial != Default::default() {
        eprintln!("the serial port noted {serial:?}");
    }
    if network != Default::default() {
        eprintln!("the network chip noted {network:?}");
    }
    ExitCode::from(u8::from(end.is_err()))
}

fn probes() -> ExitCode {
    let mut failed = 0;
    for probe in probe::netboard_lab_v0::PROBES {
        match probe::run(probe) {
            Ok(()) => println!(
                "{}: passed, {} device accesses",
                probe.name,
                probe.accesses.len()
            ),
            Err(finding) => {
                println!("{}: {finding}", probe.name);
                failed += 1;
            }
        }
    }
    ExitCode::from(u8::from(failed > 0))
}

#[cfg(test)]
mod tests {
    use super::frames;

    #[test]
    fn a_frame_file_is_read_line_by_line() {
        let frame = "ffffffffffff 020000000002 88b5";
        let read = frames(&format!("# two\n{frame} 01 # short\n\n{frame}\n")).unwrap();
        assert_eq!(read.len(), 2);
        assert!(
            read.iter().all(|frame| frame.len() == 64),
            "filled, with a check sequence"
        );
        assert_eq!(read[0][14], 1);
    }

    #[test]
    fn a_line_that_is_no_frame_is_refused_by_number() {
        for (text, why) in [
            ("0011", "line 1: shorter"),
            ("\n001", "line 2: not pairs"),
            ("zz", "line 1: not pairs"),
            ("+1+2+3+4+5+6 020000000002 88b5", "line 1: not pairs"),
        ] {
            let said = frames(text).unwrap_err();
            assert!(said.starts_with(why), "{said}");
        }
    }
}
