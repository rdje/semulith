//! `semulith board run <file> --board=uno-r3-lab-v0`: a program on the Arduino UNO R3 (`MCU-AVR.4`).
//!
//! The file is an ELF file or one with lines of hexadecimal digits (`.hex`), as the Arduino program and `avr-gcc` make them. It goes into the
//! chip's program memory, and what an ELF file has for the EEPROM into that. Then the power comes on. If the file has something in the
//! section of the boot loader, the chip begins there. If not, a jump to the program stands in its place.
//!
//! Addresses are in bytes, as listings have them, and the processor counts in words of two bytes. A step is an instruction or an interrupt, or a
//! cycle of the clock while the processor stands: 65 milliseconds after the power comes on, and in a sleep.
//!
//! A program has ended when nothing but the button can move the chip any more: its interrupts are off and it jumps to where it is, as after
//! `exit()`, or sleeps. Most programs for this board never end, and use up their steps.
use super::micro::{counted, file, light, run as run_board, script, seconds, Refusal, Runs};
use super::script::Script;
use super::{Halt, Request, Typist};
use semulith_avr::Step;
use semulith_board::uno::{Uno, EEPROM, PROGRAM};
use semulith_verify::{elf, hex};
use std::process::ExitCode;

/// The board's name.
pub const NAME: &str = "uno-r3-lab-v0";

/// The bits a second of a terminal of which nothing is said: what the examples of the maker have.
const RATE: u64 = 9_600;
/// Where the tools put the parts of a file that are not for the program memory: from here on the RAM, the EEPROM, and the fuses with all that
/// only a programmer can write.
const RAM_AT: u64 = 0x80_0000;
const EEPROM_AT: u64 = 0x81_0000;
const FUSES_AT: u64 = 0x82_0000;

/// What a file has for the board.
#[derive(Debug, Default, PartialEq, Eq)]
struct Contents {
    program: Vec<u8>,
    eeprom: Vec<u8>,
    /// It has fuses too, which stay as the board has them.
    has_fuses: bool,
}

impl Contents {
    fn put(&mut self, at: u64, part: &[u8]) -> Result<(), String> {
        let (memory, from, size) = match at {
            FUSES_AT.. => {
                self.has_fuses = true;
                return Ok(());
            }
            EEPROM_AT.. => (&mut self.eeprom, EEPROM_AT, EEPROM),
            RAM_AT.. => {
                return Err(format!("{} bytes at {at:#x} are for the RAM, which holds nothing when the power comes on", part.len()));
            }
            _ => (&mut self.program, 0, PROGRAM),
        };
        let at = (at - from) as usize;
        let end = at + part.len();
        if end > size {
            let len = part.len();
            return Err(format!(
                "{len} bytes at {:#x} lie outside the memory, which has {size}",
                from + at as u64
            ));
        }
        if memory.len() < end {
            memory.resize(end, 0xFF);
        }
        memory[at..end].copy_from_slice(part);
        Ok(())
    }

    fn read(file: &[u8]) -> Result<Self, String> {
        let mut all = Self::default();
        if hex::is_hex(file) {
            for (at, part) in hex::parse(file).map_err(|why| why.to_string())? {
                all.put(at.into(), &part)?;
            }
        } else {
            let image = elf::parse_avr(file).map_err(|why| why.to_string())?;
            for segment in image.segments.iter().filter(|segment| segment.filesz > 0) {
                all.put(
                    segment.paddr,
                    &file[segment.offset..segment.offset + segment.filesz],
                )?;
            }
        }
        if all.program.is_empty() {
            return Err("there is nothing for the program memory in it".to_owned());
        }
        Ok(all)
    }
}

/// The board while a program runs on it.
struct Running {
    board: Uno,
    has_fuses: bool,
    rate: u64,
}

impl Running {
    /// The address of the next instruction in bytes.
    fn at(&self) -> u32 {
        u32::from(self.board.chip().processor().pc()) * 2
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
        self.board.chip().is_out().then(|| self.at().into())
    }

    fn step(&mut self, step: u64, _: &mut Typist) -> Result<Option<String>, Halt> {
        if let Some(Step::Reserved(word)) = self.board.step() {
            let what = if word == 0xFFFF {
                "nothing has been written there"
            } else {
                "the manual has no instruction for it"
            };
            let at = self.at();
            return Err(Halt::Failed(format!(
                "crashed after {step} steps: {word:#06x} at {at:#x}: {what}"
            )));
        }
        let rests = self.board.rests();
        Ok(rests.then(|| format!("ended after {step} steps")))
    }

    fn registers(&self) -> String {
        let r24 = self.board.chip().processor().registers()[24];
        format!("pc = {:#x}, r24 = {r24:#x}", self.at())
    }

    fn remarks(&self) -> Vec<String> {
        let Self {
            board,
            has_fuses,
            rate,
        } = self;
        let mut said = vec![format!("the board was on for {} s", seconds(board.time()))];
        let notes = board.chip().notes();
        if notes.resets > 0 {
            said.push(format!("the chip started {} times", notes.resets + 1));
        }
        said.extend(light("light", board.light()));
        if board.has_boot_loader() {
            said.push("the file has a boot loader of its own, and the chip began there".to_owned());
        }
        if *has_fuses {
            said.push("the fuses in the file are not used: the board has its own".to_owned());
        }
        let terminal = board.terminal();
        let (broken, shortest) = terminal.broken();
        said.extend(counted([
        (
            broken,
            format!("characters that the terminal could not read at {rate} bits a second (the shortest level was a bit at {shortest}): --serial-rate sets another rate"),
        ),
        (
            terminal.left() as u64,
            "characters of the serial input that never left".to_owned(),
        ),
        (
            notes.unmapped,
            "accesses to an address where nothing is, or that can only be read".to_owned(),
        ),
        (
            notes.shut,
            "accesses to a device of the chip that was shut off to save power".to_owned(),
        ),
        (
            board.chip().processor().undefined_results(),
            "results for which the manual has no value".to_owned(),
        ),
    ]));
        said
    }
}

/// The board with what the file of `request` has in its memories.
fn made(request: &Request, typist: &mut Typist) -> Result<Running, Refusal> {
    typist.script = script(request, Script::read)?;
    let contents = Contents::read(&file(&request.program)?);
    let contents = contents.map_err(|why| (request.program.clone(), why))?;
    let rate = request.serial_rate.unwrap_or(RATE);
    Ok(Running {
        has_fuses: contents.has_fuses,
        rate,
        board: Uno::new(
            contents.program,
            contents.eeprom,
            rate,
            request.serial_input.as_bytes(),
        ),
    })
}

/// Run the program that `request` names on the board.
pub fn run(request: &Request) -> ExitCode {
    run_board(request, |typist| made(request, typist))
}
