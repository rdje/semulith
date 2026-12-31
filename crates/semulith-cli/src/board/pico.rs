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
use super::micro::{counted, file, light, run as run_board, script, seconds, Refusal, Runs};
use super::script::Script;
use super::{Halt, Request, Typist};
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

/// The board while a program runs on it.
struct Running {
    board: Pico,
    /// How often processor 0 has come out of its reset.
    starts: u64,
    was_out: bool,
    /// The boot program has started something.
    has_begun: bool,
    /// The last fault of each processor.
    faults: [Option<Taken>; 2],
    last: Option<Taken>,
}

impl Running {
    /// Why the run ends here, if both processors stay where they are.
    fn rests(&self, step: u64) -> Result<Option<String>, Halt> {
        let chip = self.board.chip();
        for (which, fault) in self.faults.iter().enumerate() {
            let cpu = chip.processor(which);
            if let Some(fault) = fault.filter(|_| chip.is_out(which) && cpu.xpsr() & 0x3F == 3) {
                let pc = cpu.pc();
                return Err(Halt::Failed(format!(
                    "crashed after {step} steps: {fault}, and its handler stays at {pc:#x}"
                )));
            }
        }
        if !self.has_begun {
            return Err(Halt::Failed(format!(
                "stopped after {step} steps: the boot program has found nothing to start"
            )));
        }
        let why = if chip.processor(0).pc() < BOOT_ROM {
            ": the boot program waits for a USB host, which this model does not have"
        } else {
            ""
        };
        Ok(Some(format!("ended after {step} steps{why}")))
    }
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
        chip.is_out(0).then(|| chip.processor(0).pc().into())
    }

    fn step(&mut self, step: u64, typist: &mut Typist) -> Result<Option<String>, Halt> {
        let failed = |why| Err(Halt::Failed(why));
        let is_out = self.board.chip().is_out(0);
        self.starts += u64::from(is_out && !self.was_out);
        self.was_out = is_out;
        let pcs = [0, 1].map(|which| self.board.chip().processor(which).pc());
        self.has_begun |= pcs[0] >= BOOT_ROM;
        let done = match self.board.step() {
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
                self.last = Some(taken);
                if number == FAULT {
                    self.faults[processor] = Some(taken);
                }
            }
            Some((processor, Step::LockedUp)) => {
                let fault = self.faults[processor];
                let first = fault.map_or_else(String::new, |fault| format!("{fault}, and then "));
                let at = pcs[processor];
                return failed(format!(
                    "crashed after {step} steps: {first}processor {processor} is locked up at {at:#x}"
                ));
            }
            _ => {}
        }
        if self.board.rests() && !(typist.may_type() && self.board.answers_a_key()) {
            return self.rests(step);
        }
        Ok(None)
    }

    fn last(&self) -> Option<String> {
        self.last.map(|last| format!("the last exception: {last}"))
    }

    fn registers(&self) -> String {
        let cpu = self.board.chip().processor(0);
        format!("pc = {:#x}, r0 = {:#x}", cpu.pc(), cpu.r(0))
    }

    fn remarks(&self) -> Vec<String> {
        let Self { board, starts, .. } = self;
        let mut said = Vec::new();
        let clock = match board.chip().frequency(Clock::Sys) {
            Some(hz) => format!("runs at {hz} Hz now"),
            None => "stands still now".to_owned(),
        };
        let time = seconds(board.time());
        said.push(format!(
            "the board was on for {time} s; the clock of the processors {clock}"
        ));
        if !self.has_begun {
            let [has, wants] = board.second_stage();
            said.push(if has == wants {
            "the first 256 bytes of the flash memory have the right checksum".to_owned()
        } else {
            format!("the first 252 bytes of the flash memory have the checksum {wants:#010x}, and {has:#010x} stands behind them: that is no second stage")
        });
        }
        if *starts > 1 {
            said.push(format!("the chip started {starts} times"));
        }
        said.extend(light("light", board.light()));
        let terminal = board.terminal();
        let (broken, rate) = terminal.broken();
        let notes = board.chip().notes();
        let flash = board.flash().notes();
        let last = flash.last_unknown.unwrap_or_default();
        said.extend(counted([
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
    ]));
        said
    }
}

/// The board of `request`, with its program in the flash memory.
fn made(request: &Request, typist: &mut Typist) -> Result<Running, Refusal> {
    typist.script = script(request, Script::read)?;
    let mut boot = None;
    if let Some(path) = &request.boot_rom {
        let has = file(path)?;
        if has.is_empty() || has.len() > BOOT_ROM as usize {
            let why = format!(
                "{} bytes are no boot program: the chip has {BOOT_ROM}",
                has.len()
            );
            return Err((path.clone(), why));
        }
        boot = Some(has);
    }
    let bytes = file(&request.program)?;
    let mut board = Pico::new(boot, request.serial_input.as_bytes());
    let image = elf::parse_arm(&bytes).map_err(|why| why.to_string());
    let loaded = image.and_then(|image| load(&mut board, &image, &bytes));
    loaded.map_err(|why| (request.program.clone(), why))?;
    Ok(Running {
        board,
        starts: 0,
        was_out: false,
        has_begun: false,
        faults: [None; 2],
        last: None,
    })
}

/// Run the program that `request` names on the board.
pub fn run(request: &Request) -> ExitCode {
    run_board(request, |typist| made(request, typist))
}
