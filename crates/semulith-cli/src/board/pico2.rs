//! `semulith board run <elf> --board=pico-2-lab-v0`: a program on the Raspberry Pi Pico 2 (`MCU-RP2350.4`).
//!
//! Nothing starts a program here but the board itself. The file is written into the flash memory, as a person's tool does it, the power
//! comes on, and the chip's boot program looks for a header in the first 4 KiB. So a program has to be linked as for the real board, for its
//! RISC-V processors and with that header, as the maker's tools do it. What a file wants in the chip's own memory is refused, for that holds
//! nothing when the power comes on. The entry of the file is not used: the real board does not see it either.
//!
//! A step is what one of the two processors does next, or a while in which neither does anything. A program has ended when both processors stay
//! where they are and nothing can come: no interrupt that they listen to, no bite of the watchdog, no character that is still leaving. It
//! has crashed when a processor then is in its handler for an exception, or meets the same exception there again.
use super::micro::{counted, file, light, run as run_board, script, seconds, Refusal, Runs};
use super::script::Script;
use super::{Halt, Request, Trap, Typist, IALIGN_BITS};
use semulith_board::pico2::{Pico2, Stays, FLASH, FLASH_SIZE};
use semulith_board::rp2350_clocks::Clock;
use semulith_core::exec_rv64gc::HartEvent;
use semulith_verify::elf;
use std::process::ExitCode;

/// The board's name.
pub const NAME: &str = "pico-2-lab-v0";

/// The boot program of the chip lies below this address, and nothing else.
const BOOT_ROM: u64 = 0x8000;
/// The cause of an exception at a breakpoint.
const BREAKPOINT: u64 = 3;

/// Write what `bytes`, a file, has for the board's flash memory into it.
fn load(board: &mut Pico2, bytes: &[u8]) -> Result<(), String> {
    if elf::parse_arm(bytes).is_ok() {
        return Err("it is for the Arm processors of the chip, which have no model yet. With the maker's tools, PICO_PLATFORM=rp2350-riscv makes one for the others".to_owned());
    }
    let image = elf::parse32(bytes, IALIGN_BITS).map_err(|why| why.to_string())?;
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

/// How a processor stands with its exceptions.
#[derive(Clone, Copy, Default)]
struct Handling {
    /// The exception in whose handler it is.
    first: Option<Trap>,
    /// The last one that came in that handler.
    again: Option<Trap>,
}

/// The board while a program runs on it.
struct Running {
    board: Pico2,
    /// How often processor 0 has come out of its reset.
    starts: u64,
    was_out: bool,
    /// The boot program has started something.
    has_begun: bool,
    handling: [Handling; 2],
    /// The last exception, and whose it was.
    last: Option<(usize, Trap)>,
    events: Vec<HartEvent>,
}

impl Running {
    /// What processor `which` has met in this step. An answer says why it cannot go on.
    fn meets(&mut self, which: usize) -> Option<String> {
        let handling = &mut self.handling[which];
        for event in self.events.drain(..) {
            match event {
                HartEvent::Xret { .. } => *handling = Handling::default(),
                HartEvent::Trap {
                    cause,
                    tval: value,
                    epc: at,
                    ..
                } => {
                    let trap = Trap { cause, value, at };
                    self.last = Some((which, trap));
                    let Some(first) = handling.first else {
                        handling.first = Some(trap);
                        continue;
                    };
                    let is_again = |old: Trap| (old.cause, old.at) == (cause, at);
                    if is_again(first) || handling.again.is_some_and(is_again) {
                        return Some(format!(
                            "{}, and its handler never comes to an end: {trap}",
                            said(which, first)
                        ));
                    }
                    handling.again = Some(trap);
                }
                _ => {}
            }
        }
        None
    }

    /// Why the run ends here, if both processors stay where they are.
    fn rests(&self, step: u64) -> Result<Option<String>, Halt> {
        let chip = self.board.chip();
        let failed = |why: &str| Err(Halt::Failed(format!("stopped after {step} steps: {why}")));
        for (which, handling) in self.handling.iter().enumerate() {
            if let Some(first) = handling.first.filter(|_| chip.is_out(which)) {
                let (first, pc) = (said(which, first), chip.hart(which).pc());
                return Err(Halt::Failed(format!(
                    "crashed after {step} steps: {first}, and its handler stays at {pc:#x}"
                )));
            }
        }
        match self.board.stays() {
            Some(Stays::ForArm) => failed("the program is for the Arm processors of the chip, which have no model yet"),
            Some(Stays::ForUsb) if !self.has_begun => failed("the boot program has found nothing to start: no header for a program in the first 4096 bytes of the flash memory"),
            Some(Stays::ForUsb) => Ok(Some(format!("ended after {step} steps: the boot program waits for a USB host, which this model does not have"))),
            None => Ok(Some(format!("ended after {step} steps"))),
        }
    }
}

/// An exception in words.
fn said(which: usize, trap: Trap) -> String {
    let after = if trap.cause == BREAKPOINT {
        " (a program of the maker's library stays at one when it is over, and when it gives up)"
    } else {
        ""
    };
    format!("processor {which}: {trap}{after}")
}

impl Runs for Running {
    fn heard(&self) -> &[u8] {
        self.board.terminal().heard()
    }

    fn type_in(&mut self, keys: &[u8]) {
        self.board.type_in(keys);
    }

    fn pc(&self) -> Option<u64> {
        let chip = self.board.chip();
        chip.is_out(0).then(|| chip.hart(0).pc())
    }

    fn step(&mut self, step: u64, typist: &mut Typist) -> Result<Option<String>, Halt> {
        let chip = self.board.chip();
        let is_out = chip.is_out(0);
        if is_out && !self.was_out {
            self.starts += 1;
            self.handling = [Handling::default(); 2];
        }
        self.was_out = is_out;
        self.has_begun |= chip.hart(0).pc() >= BOOT_ROM;
        let done = self.board.step(&mut self.events);
        let done = done.map_err(|error| Halt::Failed(format!("the model failed: {error:?}")))?;
        if let Some(why) = done.and_then(|which| self.meets(which)) {
            return Err(Halt::Failed(format!("crashed after {step} steps: {why}")));
        }
        if self.board.rests() && !(typist.may_type() && self.board.answers_a_key()) {
            return self.rests(step);
        }
        Ok(None)
    }

    fn last(&self) -> Option<String> {
        self.last
            .map(|(which, trap)| format!("the last exception: {}", said(which, trap)))
    }

    fn registers(&self) -> String {
        let hart = self.board.chip().hart(0);
        format!("pc = {:#x}, a0 = {:#x}", hart.pc(), hart.read_x(10))
    }

    fn remarks(&self) -> Vec<String> {
        let Self { board, starts, .. } = self;
        let mut all = Vec::new();
        let clock = match board.chip().frequency(Clock::Sys) {
            Some(hz) => format!("runs at {hz} Hz now"),
            None => "stands still now".to_owned(),
        };
        let time = seconds(board.time());
        all.push(format!(
            "the board was on for {time} s; the clock of the processors {clock}"
        ));
        if *starts > 1 {
            all.push(format!("the chip started {starts} times"));
        }
        all.extend(light("light", board.light()));
        let terminal = board.terminal();
        let (broken, rate) = terminal.broken();
        let notes = board.chip().notes();
        let flash = board.flash().notes();
        let last = flash.last_unknown.unwrap_or_default();
        all.extend(counted([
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
                notes.forbidden,
                "accesses in user mode to what is for machine mode".to_owned(),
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
                notes.silent,
                "bytes for the flash memory that did not reach it, because its pins were not set up".to_owned(),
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
        ]));
        all
    }
}

/// The board of `request`, with its program in the flash memory.
fn made(request: &Request, typist: &mut Typist) -> Result<Running, Refusal> {
    typist.script = script(request, Script::read)?;
    let bytes = file(&request.program)?;
    let mut board = Pico2::new(request.serial_input.as_bytes());
    load(&mut board, &bytes).map_err(|why| (request.program.clone(), why))?;
    Ok(Running {
        board,
        starts: 0,
        was_out: false,
        has_begun: false,
        handling: [Handling::default(); 2],
        last: None,
        events: Vec::new(),
    })
}

/// Run the program that `request` names on the board.
pub fn run(request: &Request) -> ExitCode {
    run_board(request, |typist| made(request, typist))
}
