//! `semulith board run <elf> --board=pico-lab-v0`: a program on the Raspberry Pi Pico (`MCU-RP2040.4`).
//!
//! Nothing starts a program here but the board itself. The file is written into the flash memory, as a person's tool does it, the power
//! comes on, and the chip's boot program reads the first 256 bytes, looks at their checksum, and starts them. So a program has to be
//! linked as for the real board, with a second stage in front. What a file wants in the chip's own memory is refused, for that holds
//! nothing when the power comes on. The entry of the file is not used: the real board does not see it either.
//!
//! The boot program is the project's own unless `--boot-rom` names a file with another one.
//!
//! A step is what one of the two processors does next, or a while in which neither runs. A program has ended when both processors stay
//! where they are and nothing can come: no interrupt that they listen to, no bite of the watchdog, no character that is still leaving. It
//! has crashed when a processor is locked up, or stays in its handler for faults.
use super::live::Live;
use super::script::Script;
use super::{Console, Halt, Request, Typist, SHOW_EVERY, SPENT};
use semulith_armv6m::Step;
use semulith_board::pico::{Pico, FLASH, FLASH_SIZE};
use semulith_board::rp2040_clocks::Clock;
use semulith_verify::elf;
use std::fmt::Display;
use std::process::ExitCode;

/// The board's name.
pub const NAME: &str = "pico-lab-v0";

/// The boot program of the chip lies below this address, and nothing else.
const BOOT_ROM: u32 = 0x4000;
/// HardFault.
const FAULT: u8 = 3;

/// Write what `image` loads into the board's flash memory.
fn load(board: &mut Pico, image: &elf::Image, bytes: &[u8]) -> Result<(), String> {
    let end = FLASH as usize + FLASH_SIZE;
    for segment in image.segments.iter().filter(|segment| segment.filesz > 0) {
        let (addr, len) = (segment.paddr, segment.filesz);
        let part = &bytes[segment.offset..segment.offset + len];
        // The addresses of a 32-bit file.
        if board.load_image(addr as u32, part).is_err() {
            return Err(format!(
                "{len} bytes at {addr:#x} lie outside the flash memory, {FLASH:#x} to {end:#x}"
            ));
        }
    }
    Ok(())
}

/// An exception that a processor has taken.
#[derive(Clone, Copy)]
struct Taken {
    processor: usize,
    number: u8,
    /// Where the processor was.
    at: u32,
}

impl Display for Taken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self {
            processor,
            number,
            at,
        } = self;
        match *number {
            2 => write!(f, "NMI")?,
            FAULT => write!(f, "HardFault")?,
            11 => write!(f, "SVCall")?,
            14 => write!(f, "PendSV")?,
            15 => write!(f, "SysTick")?,
            external => write!(f, "interrupt {}", external.wrapping_sub(16))?,
        }
        write!(f, " of processor {processor} at {at:#x}")
    }
}

/// How far a run has come.
#[derive(Default)]
struct Progress {
    /// How often processor 0 has come out of its reset.
    starts: u64,
    /// The boot program has started something.
    has_begun: bool,
    /// The last fault of each processor.
    faults: [Option<Taken>; 2],
    last: Option<Taken>,
}

/// Why the run ends here, if both processors stay where they are.
fn rests(board: &Pico, progress: &Progress, step: u64) -> Result<String, Halt> {
    let chip = board.chip();
    for (which, fault) in progress.faults.iter().enumerate() {
        let cpu = chip.processor(which);
        if let Some(fault) = fault.filter(|_| chip.is_out(which) && cpu.xpsr() & 0x3F == 3) {
            let pc = cpu.pc();
            return Err(Halt::Failed(format!(
                "crashed after {step} steps: {fault}, and its handler stays at {pc:#x}"
            )));
        }
    }
    if !progress.has_begun {
        return Err(Halt::Failed(format!(
            "stopped after {step} steps: the boot program has found nothing to start"
        )));
    }
    if chip.processor(0).pc() < BOOT_ROM {
        return Ok(format!(
            "ended after {step} steps: the boot program waits for a USB host, which this model does not have"
        ));
    }
    Ok(format!("ended after {step} steps"))
}

/// Run until the program ends, crashes, or has spent its steps: how it ended, or why it did not.
fn until_it_ends(
    board: &mut Pico,
    progress: &mut Progress,
    request: &Request,
    typist: &mut Typist,
    console: &mut Console<std::io::Stdout>,
) -> Result<String, Halt> {
    let failed = |why| Err(Halt::Failed(why));
    let mut was_out = false;
    for step in 1..=request.steps {
        if step % SHOW_EVERY == 0 {
            console.show(board.terminal().heard());
            if console.failed.is_some() {
                return failed(format!("stopped after {step} steps"));
            }
            let said = board.terminal().heard();
            let keys = typist.look(step, said).map_err(Halt::Failed)?;
            board.type_in(&keys);
        }
        let is_out = board.chip().is_out(0);
        progress.starts += u64::from(is_out && !was_out);
        was_out = is_out;
        let pcs = [0, 1].map(|which| board.chip().processor(which).pc());
        if is_out && request.stop_at == Some(pcs[0].into()) {
            let (pc, steps) = (pcs[0], step - 1);
            return Ok(format!("stopped at {pc:#x}, after {steps} steps"));
        }
        progress.has_begun |= pcs[0] >= BOOT_ROM;
        let done = match board.step() {
            Err(error) => return failed(format!("the model failed: {error:?}")),
            Ok(done) => done,
        };
        match done {
            Some((processor, Step::Exception(number))) => {
                let at = pcs[processor];
                let taken = Taken {
                    processor,
                    number,
                    at,
                };
                progress.last = Some(taken);
                if number == FAULT {
                    progress.faults[processor] = Some(taken);
                }
            }
            Some((processor, Step::LockedUp)) => {
                let fault = progress.faults[processor];
                let first = fault.map_or_else(String::new, |fault| format!("{fault}, and then "));
                let at = pcs[processor];
                return failed(format!(
                    "crashed after {step} steps: {first}processor {processor} is locked up at {at:#x}"
                ));
            }
            _ => {}
        }
        if board.rests() && !(typist.may_type() && board.answers_a_key()) {
            return rests(board, progress, step);
        }
    }
    let last = progress.last;
    let last = last.map_or_else(String::new, |last| format!("; the last exception: {last}"));
    Err(Halt::Spent(format!(
        "still running after {} steps{last}",
        request.steps
    )))
}

/// What there is to say about the board, a line each.
fn remarks(board: &Pico, progress: &Progress) -> Vec<String> {
    const MILLISECOND: u64 = 1_000_000_000;
    let mut said = Vec::new();
    let clock = match board.chip().frequency(Clock::Sys) {
        Some(hz) => format!("runs at {hz} Hz now"),
        None => "stands still now".to_owned(),
    };
    let time = board.time() / MILLISECOND;
    let (seconds, rest) = (time / 1000, time % 1000);
    said.push(format!(
        "the board was on for {seconds}.{rest:03} s; the clock of the processors {clock}"
    ));
    if !progress.has_begun {
        let [has, wants] = board.second_stage();
        said.push(if has == wants {
            "the first 256 bytes of the flash memory have the right checksum".to_owned()
        } else {
            format!("the first 252 bytes of the flash memory have the checksum {wants:#010x}, and {has:#010x} stands behind them: that is no second stage")
        });
    }
    if progress.starts > 1 {
        said.push(format!("the chip started {} times", progress.starts));
    }
    let light = board.light();
    if light.times > 0 {
        let now = if light.is_on { "on" } else { "off" };
        said.push(format!(
            "the light went on {} times, and is {now}",
            light.times
        ));
    }
    let terminal = board.terminal();
    let (broken, rate) = terminal.broken();
    let notes = board.chip().notes();
    let flash = board.flash().notes();
    let last = flash.last_unknown.unwrap_or_default();
    for (count, what) in [
        (
            broken,
            format!("characters that the terminal could not read (the shortest level was a bit at {rate} bits a second)"),
        ),
        (
            terminal.left() as u64,
            "characters of the serial input that never left".to_owned(),
        ),
        (
            notes.unmodelled,
            "accesses to a block of the chip that has no model".to_owned(),
        ),
        (
            notes.unmapped,
            "accesses to an address where nothing is".to_owned(),
        ),
        (
            notes.rom_writes,
            "writes to the boot ROM, which do nothing".to_owned(),
        ),
        (
            notes.held,
            "accesses to a block of the chip that is held in its reset".to_owned(),
        ),
        (
            notes.powered_down,
            "accesses to a memory of the chip that has no power".to_owned(),
        ),
        (
            notes.unanswered,
            "reads of the flash memory without an answer".to_owned(),
        ),
        (
            flash.unknown,
            format!("commands that the model of the flash memory does not have, the last {last:02X}h"),
        ),
        (
            flash.out_of_form,
            "commands to the flash memory that were not in their form".to_owned(),
        ),
        (
            flash.not_enabled,
            "writes to the flash memory without a write enable before them".to_owned(),
        ),
        (
            flash.too_early,
            "commands to the flash memory while it was busy".to_owned(),
        ),
    ] {
        if count > 0 {
            said.push(format!("{what}: {count}"));
        }
    }
    said
}

/// The board of `request`, with its program in the flash memory.
fn made(request: &Request) -> Result<Pico, (String, String)> {
    let read = |path: &String| std::fs::read(path).map_err(|why| (path.clone(), why.to_string()));
    let boot = request.boot_rom.as_ref().map(read).transpose()?;
    if let (Some(path), Some(boot)) = (&request.boot_rom, &boot) {
        if boot.is_empty() || boot.len() > BOOT_ROM as usize {
            let why = format!(
                "{} bytes are no boot program: the chip has {BOOT_ROM}",
                boot.len()
            );
            return Err((path.clone(), why));
        }
    }
    let bytes = read(&request.program)?;
    let mut board = Pico::new(boot, request.serial_input.as_bytes());
    let image = elf::parse_arm(&bytes).map_err(|why| why.to_string());
    let loaded = image.and_then(|image| load(&mut board, &image, &bytes));
    loaded.map_err(|why| (request.program.clone(), why))?;
    Ok(board)
}

/// Run the program that `request` names on the board.
pub fn run(request: &Request) -> ExitCode {
    let refused = |what: &str, why: &dyn Display| {
        eprintln!("board run: {what}: {why}");
        ExitCode::from(2)
    };
    let mut typist = Typist {
        script: Script::default(),
        live: None,
    };
    if let Some(path) = &request.serial_script {
        let text = std::fs::read_to_string(path).map_err(|why| why.to_string());
        match text.and_then(|text| Script::read(&text)) {
            Err(why) => return refused(path, &why),
            Ok(script) => typist.script = script,
        }
    }
    let mut board = match made(request) {
        Err((what, why)) => return refused(&what, &why),
        Ok(board) => board,
    };
    // Last, so that nothing is refused with the terminal prepared.
    if let Some(path) = &request.serial_live {
        match Live::open(path) {
            Err(why) => return refused(path, &why),
            Ok(live) => typist.live = Some(live),
        }
    }
    let mut progress = Progress::default();
    let mut shown = Console::new(std::io::stdout());
    let end = until_it_ends(&mut board, &mut progress, request, &mut typist, &mut shown);
    let console = board.terminal().heard();
    shown.show(console);
    if let Some(why) = shown.failed {
        return refused("standard output", &why);
    }
    if console.last().is_some_and(|&byte| byte != b'\n') {
        eprintln!(); // the report gets a line of its own on a terminal that shows both
    }
    // The terminal is put back before the report.
    drop(typist.live);
    let (how, code) = match end {
        Ok(how) => (how, 0),
        Err(Halt::Spent(how)) => (how, SPENT),
        Err(Halt::Failed(how)) => (how, 1),
        Err(Halt::Reset(_) | Halt::Snapshot) => unreachable!("this board has neither"),
    };
    let cpu = board.chip().processor(0);
    eprintln!(
        "board run: {how}; pc = {:#x}, r0 = {:#x}",
        cpu.pc(),
        cpu.r(0)
    );
    for line in remarks(&board, &progress) {
        eprintln!("{line}");
    }
    if let Some(left) = typist.script.left() {
        eprintln!("{left}");
    }
    ExitCode::from(code)
}
