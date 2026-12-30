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
use super::live::Live;
use super::script::Script;
use super::{Console, Halt, Request, Typist, SHOW_EVERY, SPENT};
use semulith_avr::Step;
use semulith_board::uno::{Uno, EEPROM, PROGRAM};
use semulith_verify::{elf, hex};
use std::fmt::Display;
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

/// The address of the next instruction in bytes.
fn pc(board: &Uno) -> u32 {
    u32::from(board.chip().processor().pc()) * 2
}

/// Run until the program ends, crashes, or has spent its steps: how it ended, or why it did not.
fn until_it_ends(
    board: &mut Uno,
    request: &Request,
    typist: &mut Typist,
    console: &mut Console<std::io::Stdout>,
) -> Result<String, Halt> {
    let failed = |why| Err(Halt::Failed(why));
    for step in 1..=request.steps {
        if step % SHOW_EVERY == 0 {
            console.show(board.terminal().heard());
            if console.failed.is_some() {
                return failed(format!("stopped after {step} steps"));
            }
            let keys = typist.look(step, board.terminal().heard());
            board.type_in(&keys.map_err(Halt::Failed)?);
        }
        if board.chip().is_out() && request.stop_at == Some(pc(board).into()) {
            return Ok(format!(
                "stopped at {:#x}, after {} steps",
                pc(board),
                step - 1
            ));
        }
        if let Some(Step::Reserved(word)) = board.step() {
            let what = if word == 0xFFFF {
                "nothing has been written there"
            } else {
                "the manual has no instruction for it"
            };
            return failed(format!(
                "crashed after {step} steps: {word:#06x} at {:#x}: {what}",
                pc(board)
            ));
        }
        if board.rests() {
            return Ok(format!("ended after {step} steps"));
        }
    }
    let steps = request.steps;
    Err(Halt::Spent(format!("still running after {steps} steps")))
}

/// A time in picoseconds, in seconds with three digits behind the point.
fn seconds(time: u64) -> String {
    let time = time / 1_000_000_000;
    format!("{}.{:03}", time / 1000, time % 1000)
}

/// What there is to say about the board, a line each.
fn remarks(board: &Uno, has_fuses: bool, rate: u64) -> Vec<String> {
    let mut said = vec![format!("the board was on for {} s", seconds(board.time()))];
    let notes = board.chip().notes();
    if notes.resets > 0 {
        said.push(format!("the chip started {} times", notes.resets + 1));
    }
    let light = board.light();
    if light.times > 0 {
        let now = if light.is_on { "on" } else { "off" };
        let times = light.times;
        said.push(format!("the light went on {times} times, and is {now}"));
    }
    if board.has_boot_loader() {
        said.push("the file has a boot loader of its own, and the chip began there".to_owned());
    }
    if has_fuses {
        said.push("the fuses in the file are not used: the board has its own".to_owned());
    }
    let terminal = board.terminal();
    let (broken, shortest) = terminal.broken();
    for (count, what) in [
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
    let file = std::fs::read(&request.program).map_err(|why| why.to_string());
    let contents = match file.and_then(|file| Contents::read(&file)) {
        Err(why) => return refused(&request.program, &why),
        Ok(contents) => contents,
    };
    let rate = request.serial_rate.unwrap_or(RATE);
    let has_fuses = contents.has_fuses;
    let mut board = Uno::new(
        contents.program,
        contents.eeprom,
        rate,
        request.serial_input.as_bytes(),
    );
    // Last, so that nothing is refused with the terminal prepared.
    if let Some(path) = &request.serial_live {
        match Live::open(path) {
            Err(why) => return refused(path, &why),
            Ok(live) => typist.live = Some(live),
        }
    }
    let mut shown = Console::new(std::io::stdout());
    let end = until_it_ends(&mut board, request, &mut typist, &mut shown);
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
    let r24 = board.chip().processor().registers()[24];
    eprintln!("board run: {how}; pc = {:#x}, r24 = {r24:#x}", pc(&board));
    for line in remarks(&board, has_fuses, rate) {
        eprintln!("{line}");
    }
    if let Some(left) = typist.script.left() {
        eprintln!("{left}");
    }
    ExitCode::from(code)
}

#[cfg(test)]
mod tests {
    use super::seconds;

    #[test]
    fn a_time_in_seconds() {
        let all = [0, 65_999_999_999, 1_024_000_000_000, 61_005_000_000_000].map(seconds);
        assert_eq!(all, ["0.000", "0.065", "1.024", "61.005"]);
    }
}
