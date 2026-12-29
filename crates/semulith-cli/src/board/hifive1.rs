//! `semulith board run <elf> --board=hifive1b-lab-v0`: a program on SiFive's HiFive1 Rev B, a board with a
//! microcontroller (`MCU-FE310.4`).
//!
//! Nothing starts a program here but the board itself. The file is written into the flash memory, as a person's tool
//! does it, the power comes on, and the chip finds its way from its mask ROM to the program. So a program has to be
//! where that way leads: at [`PROGRAM`], behind the boot program, or in the boot program's place at [`BOOT_PROGRAM`].
//! What a file wants in the chip's own memories is refused, for they hold nothing when the power comes on.
//!
//! A step is an instruction and a cycle of the core's clock, whose frequency the program chooses, or a cycle of the slow
//! clock while the core does not run. A program has ended when it stays where it is and nothing can come: no interrupt that
//! it listens to, no bite of the watchdog, no waking, and no character that is still leaving.
use super::live::Live;
use super::script::Script;
use super::{Console, Halt, Request, Trap, Typist, IALIGN_BITS, SHOW_EVERY, SPENT};
use semulith_board::flash;
use semulith_board::hifive1::{Hifive1, Stop, BOOT_PROGRAM, PROGRAM};
use semulith_core::exec_rv64gc::HartEvent;
use semulith_core::state_e31::ArchitecturalState;
use semulith_verify::elf;
use std::fmt::Display;
use std::process::ExitCode;

/// The board's name.
pub const NAME: &str = "hifive1b-lab-v0";

/// Whether the options of `request` are for this board.
pub fn fits(request: &Request) -> Result<(), String> {
    let has_none = format!("{NAME} has none yet");
    for (option, is_given, why) in [
        ("--save", request.save.is_some(), &has_none),
        ("--snapshot", request.snapshot.is_some(), &has_none),
        ("--resume", request.resume.is_some(), &has_none),
        (
            "--restarts",
            request.restarts > 0,
            &format!("{NAME} starts again by itself"),
        ),
    ] {
        if is_given {
            return Err(format!("{option}: {why}"));
        }
    }
    Ok(())
}

/// Write what `image` loads into the board's flash memory.
fn load(board: &mut Hifive1, image: &elf::Image, bytes: &[u8]) -> Result<(), String> {
    let end = BOOT_PROGRAM + flash::SIZE as u64;
    let (entry, mut first, mut is_there) = (image.entry, u64::MAX, false);
    for segment in image.segments.iter().filter(|segment| segment.filesz > 0) {
        let (addr, len) = (segment.paddr, segment.filesz);
        let part = &bytes[segment.offset..segment.offset + len];
        // The board would take a part for the chip's own memories too. The file cannot put it there.
        if !(BOOT_PROGRAM..end).contains(&addr) || board.load_image(addr, part).is_err() {
            return Err(format!(
                "{len} bytes at {addr:#x} lie outside the flash memory, {BOOT_PROGRAM:#x} to {end:#x}"
            ));
        }
        first = first.min(addr);
        is_there |= (addr..addr + len as u64).contains(&entry);
    }
    if ![BOOT_PROGRAM, PROGRAM].contains(&entry) {
        return Err(format!(
            "it starts at {entry:#x}, and the board starts what is at {PROGRAM:#x}, or at {BOOT_PROGRAM:#x} without its boot program"
        ));
    }
    if !is_there {
        return Err(format!("it starts at {entry:#x}, where it loads nothing"));
    }
    if first < entry {
        return Err(format!(
            "it loads something at {first:#x}, where the board's boot program is, and does not start there"
        ));
    }
    Ok(())
}

/// How far a run has come.
#[derive(Default)]
struct Progress {
    steps: u64,
    /// How often the core has come out of its reset.
    starts: u64,
    last: Option<Trap>,
}

/// Run until the program ends, crashes, or has spent its steps: how it ended, or why it did not.
fn until_it_ends(
    board: &mut Hifive1,
    hart: &mut ArchitecturalState,
    progress: &mut Progress,
    request: &Request,
    typist: &mut Typist,
    console: &mut Console<std::io::Stdout>,
) -> Result<String, Halt> {
    let failed = |why| Err(Halt::Failed(why));
    let mut events = Vec::new();
    let mut chain: Option<Trap> = None;
    // The last step was a jump to itself, or a wait.
    let mut stayed = false;
    let mut ran = false;
    for step in 1..=request.steps {
        if step % SHOW_EVERY == 0 {
            console.show(board.console());
            if console.failed.is_some() {
                return failed(format!("stopped after {step} steps"));
            }
            let keys = typist.look(step, board.console()).map_err(Halt::Failed)?;
            board.type_in(&keys);
        }
        let runs = board.chip().runs();
        progress.starts += u64::from(runs && !ran);
        ran = runs;
        let from_pc = hart.pc();
        if runs && request.stop_at == Some(from_pc) {
            return Ok(format!("stopped at {from_pc:#x}, after {} steps", step - 1));
        }
        progress.steps = step;
        if let Stop::Failed(error) = board.run_observed(hart, 1, &mut events) {
            return failed(format!("the model failed: {error:?}"));
        }
        let quiet = events.is_empty();
        let before = chain.take();
        for event in events.drain(..) {
            let HartEvent::Trap {
                cause,
                tval: value,
                epc: at,
                from,
                to,
                handler,
            } = event
            else {
                continue;
            };
            let trap = Trap { cause, value, at };
            progress.last = Some(trap);
            let first = before.unwrap_or(trap);
            // A second trap in a row is at the first instruction of a handler, and leads there again.
            if before.is_some() && from == to && board.rests(hart) {
                return failed(format!(
                    "crashed after {step} steps: {first}, and no handler runs at {handler:#x}"
                ));
            }
            chain = Some(first);
        }
        if !board.chip().runs() {
            stayed = false;
            if board.rests(hart) {
                return Ok(format!(
                    "ended after {step} steps: the chip sleeps, and only a button wakes it"
                ));
            }
            continue;
        }
        // A jump to itself may have written the register that it jumps through. The second one writes the same again.
        let stays = quiet && runs && hart.pc() == from_pc;
        if stays && stayed && board.rests(hart) {
            return Ok(format!("ended after {step} steps"));
        }
        stayed = stays;
    }
    let trap = progress.last;
    let trap = trap.map_or_else(String::new, |trap| format!("; its last trap: {trap}"));
    Err(Halt::Spent(format!(
        "still running after {} steps{trap}",
        request.steps
    )))
}

/// What there is to say about the board, a line each.
fn remarks(board: &Hifive1, progress: &Progress) -> Vec<String> {
    let mut said = Vec::new();
    let (fast, slow) = board.chip().cycles();
    let clock = match board.chip().hfclk() {
        Some(hz) => format!("now at {hz} Hz"),
        None => "which stands still now".to_owned(),
    };
    said.push(format!(
        "the board was on for {}.{:03} s; {fast} cycles of the core's clock, {clock}",
        slow / 32_768,
        slow % 32_768 * 1000 / 32_768
    ));
    if progress.starts > 1 {
        said.push(format!("the chip started {} times", progress.starts));
    }
    for light in board.lights().iter().filter(|light| light.times > 0) {
        let (name, times) = (light.name, light.times);
        let now = if light.is_on { "on" } else { "off" };
        said.push(format!(
            "the {name} light went on {times} times, and is {now}"
        ));
    }
    let (characters, rate) = board.misheard();
    let (waiting, unread) = board.left_over();
    let flash = board.flash().notes();
    let last = flash.last_unknown.unwrap_or_default();
    for (count, what) in [
        (
            characters,
            format!(
                "characters that the terminal could not read, the last at {rate} bits a second"
            ),
        ),
        (
            waiting as u64,
            "characters of the serial input that never arrived".to_owned(),
        ),
        (
            unread,
            "characters of the serial input that came at another rate than the port's".to_owned(),
        ),
        (
            board.chip().unmodelled(),
            "accesses to the I2C block, which has no model".to_owned(),
        ),
        (
            flash.unknown,
            format!(
                "commands that the model of the flash memory does not have, the last {last:02X}h"
            ),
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
    let program = &request.program;
    let bytes = match std::fs::read(program) {
        Err(why) => return refused(program, &why),
        Ok(bytes) => bytes,
    };
    let mut board = Hifive1::new(request.serial_input.as_bytes());
    let image = elf::parse32(&bytes, IALIGN_BITS).map_err(|why| why.to_string());
    if let Err(why) = image.and_then(|image| load(&mut board, &image, &bytes)) {
        return refused(program, &why);
    }
    // Last, so that nothing is refused with the terminal prepared.
    if let Some(path) = &request.serial_live {
        match Live::open(path) {
            Err(why) => return refused(path, &why),
            Ok(live) => typist.live = Some(live),
        }
    }
    let mut hart = ArchitecturalState::zeroed_at(0);
    let mut progress = Progress::default();
    let mut shown = Console::new(std::io::stdout());
    let end = until_it_ends(
        &mut board,
        &mut hart,
        &mut progress,
        request,
        &mut typist,
        &mut shown,
    );
    let console = board.console();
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
    let (pc, x10) = (hart.pc(), hart.read_x(10));
    eprintln!("board run: {how}; pc = {pc:#x}, x10 = {x10:#x}");
    for line in remarks(&board, &progress) {
        eprintln!("{line}");
    }
    if let Some(left) = typist.script.left() {
        eprintln!("{left}");
    }
    ExitCode::from(code)
}
