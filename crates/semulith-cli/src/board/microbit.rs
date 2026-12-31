//! `semulith board run <file> --board=microbit-v2-lab-v0`: a program on the micro:bit V2 (`MCU-NRF52833.4`).
//!
//! The file is an ELF file or one with lines of hexadecimal digits (`.hex`), linked as for the real board. It goes into the flash memory of
//! the chip and into the settings that a user can make beside it, the power comes on, and the chip begins with what stands at address 0. What
//! a file wants in the chip's RAM is refused, for that holds nothing when the power comes on.
//!
//! A step is what the processor does next, or a while in which it sleeps or cannot run: four microseconds at most.
//!
//! A program has ended when the processor stays where it is and nothing can come but a finger: no device of the chip is at work that could
//! interrupt it. It has crashed when it then is in its handler for a fault. A processor that is locked up resets this chip, so such a program
//! begins again and again, as on the real board, and the report says so.
//!
//! In the file of `--serial-script` a hand can press the buttons and tilt the board too ([`hands`]).
//!
//! `--by-radio FILE` puts a second board with the program of that file in reach of the radio. The steps and the terminal are those of the first
//! one, and the report has a part for the second.
//!
//! `--save-data FILE` saves the file that a computer sees on the board after the run, if the program shows it one: its log.
mod hands;

use super::micro::{
    counted, file, light, run as run_board, script, seconds, Refusal, Runs, MILLISECOND,
};
use super::script::Script;
use super::{Halt, Request, Typist};
use hands::Hands;
use semulith_armv7m::exceptions::{
    BUS_FAULT, DEBUG_MONITOR, EXTERNAL, HARD_FAULT, MEM_MANAGE, NMI, PEND_SV, SV_CALL, SYS_TICK,
    USAGE_FAULT,
};
use semulith_armv7m::Step;
use semulith_board::light::Light;
use semulith_board::microbit::{air::Together, Microbit};
use semulith_board::nrf52833::bus::{FLASH, UICR};
use semulith_verify::{elf, hex};
use std::fmt::Display;
use std::process::ExitCode;

/// The board's name.
pub const NAME: &str = "microbit-v2-lab-v0";

/// So many steps after another the hand of the script may do something: four milliseconds at most.
const HAND_EVERY: u64 = 1 << 10;

/// Write what `file` has into the board's chip.
fn load(board: &mut Microbit, file: &[u8]) -> Result<(), String> {
    let user = board.chip().flash().user().len() as u64;
    let mut has_begin = false;
    let mut put = |at: u64, part: &[u8]| {
        has_begin |= at == 0 && part.len() >= 8;
        // The addresses of a 32-bit file.
        board.load_image(at as u32, part).map_err(|_| {
            format!(
                "{} bytes at {at:#x} lie outside the flash memory, 0x0 to {:#x}, and the user's settings, {:#x} to {:#x}",
                part.len(),
                FLASH.size,
                UICR.base,
                UICR.base + user
            )
        })
    };
    if hex::is_hex(file) {
        for (at, part) in hex::parse_for(VERSION_2, file).map_err(|why| why.to_string())? {
            put(at.into(), &part)?;
        }
    } else {
        let image = elf::parse_arm(file).map_err(|why| why.to_string())?;
        for segment in image.segments.iter().filter(|segment| segment.filesz > 0) {
            let part = &file[segment.offset..segment.offset + segment.filesz];
            put(segment.paddr, part)?;
        }
    }
    if has_begin {
        Ok(())
    } else {
        Err("it has nothing for address 0, where the chip begins".to_owned())
    }
}

/// An exception that the processor has taken.
#[derive(Clone, Copy)]
struct Taken {
    number: u8,
    /// Where the processor was.
    at: u32,
}

impl Display for Taken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self { number, at } = self;
        match *number {
            NMI => write!(f, "NMI")?,
            HARD_FAULT => write!(f, "HardFault")?,
            MEM_MANAGE => write!(f, "MemManage")?,
            BUS_FAULT => write!(f, "BusFault")?,
            USAGE_FAULT => write!(f, "UsageFault")?,
            SV_CALL => write!(f, "SVCall")?,
            DEBUG_MONITOR => write!(f, "DebugMonitor")?,
            PEND_SV => write!(f, "PendSV")?,
            SYS_TICK => write!(f, "SysTick")?,
            external => write!(f, "interrupt {}", external.wrapping_sub(EXTERNAL))?,
        }
        write!(f, " at {at:#x}")
    }
}

/// How far a run has come.
#[derive(Default)]
struct Progress {
    last: Option<Taken>,
    /// The last fault since the chip began.
    fault: Option<Taken>,
    /// How often the processor was locked up, and the last time: where, and after which fault.
    lockups: u64,
    lockup: Option<(u32, Option<Taken>)>,
    picture: Picture,
}

/// What the lights have shown lately. A program lights one row after the other, so a look at one moment shows only a part.
#[derive(Default)]
struct Picture {
    /// Two moments, and for how long each light had been on by then.
    marks: [(u64, [u64; 25]); 2],
}

impl Progress {
    /// A board that was at `pc` has made a step.
    fn takes(&mut self, pc: u32, did: Option<Step>, board: &Microbit) {
        match did {
            Some(Step::Exception(number)) => {
                let taken = Taken { number, at: pc };
                self.last = Some(taken);
                if (HARD_FAULT..=USAGE_FAULT).contains(&number) {
                    self.fault = Some(taken);
                }
            }
            Some(Step::LockedUp) => {
                self.lockups += 1;
                self.lockup = Some((pc, self.fault.take()));
            }
            _ => {}
        }
        self.picture.look(board.time(), board.lights());
    }

    /// The fault in whose handler the processor is.
    fn crash(&self, board: &Microbit) -> Option<Taken> {
        let runs = board.chip().processor().xpsr() & 0x1FF;
        let is_fault = (HARD_FAULT.into()..=USAGE_FAULT.into()).contains(&runs);
        self.fault.filter(|_| is_fault)
    }
}

impl Picture {
    /// Long enough for every row, and for each brightness of a light.
    const WHILE: u64 = 50 * MILLISECOND;

    fn look(&mut self, now: u64, lights: &[Light; 25]) {
        if now - self.marks[1].0 >= Self::WHILE {
            self.marks = [self.marks[1], (now, lights.map(|light| light.lasted))];
        }
    }

    /// The five rows, or nothing if no light has ever been on.
    fn rows(&self, lights: &[Light; 25]) -> Option<[String; 5]> {
        let was_on = |at: usize| lights[at].is_on || lights[at].lasted > self.marks[0].1[at];
        let sign = |at: usize| if was_on(at) { " #" } else { " ." };
        let row = |row: usize| (0..5).map(|column| sign(5 * row + column)).collect();
        let is_used = lights.iter().any(|light| light.times > 0);
        is_used.then(|| std::array::from_fn(row))
    }
}

/// Why the run ends here, if nothing but a finger can move the chip.
fn rests(board: &Microbit, progress: &Progress, step: u64) -> Result<String, Halt> {
    let chip = board.chip();
    if chip.is_off() {
        return Ok(format!(
            "ended after {step} steps: the chip is in its deepest sleep"
        ));
    }
    let pc = chip.processor().pc();
    if let Some(fault) = progress.crash(board) {
        return Err(Halt::Failed(format!(
            "crashed after {step} steps: {fault}, and its handler stays at {pc:#x}"
        )));
    }
    Ok(format!("ended after {step} steps"))
}

/// The board while a program runs on it, and the one in reach of its radio, if there is one.
struct Running {
    boards: Together,
    progress: [Progress; 2],
    hands: Hands,
}

impl Running {
    fn board(&self) -> &Microbit {
        &self.boards.boards()[0]
    }

    /// The boards go on until the first one has made a step.
    fn go_on(&mut self) -> Result<(), String> {
        loop {
            let next = self.boards.next();
            let pc = self.boards.boards()[next].chip().processor().pc();
            let did = self.boards.step();
            let did = did.map_err(|error| format!("the model failed: {error:?}"))?;
            self.progress[next].takes(pc, did, &self.boards.boards()[next]);
            if next == 0 {
                return Ok(());
            }
        }
    }
}

impl Runs for Running {
    fn heard(&self) -> &[u8] {
        self.board().terminal().heard()
    }

    fn type_in(&mut self, keys: &[u8]) {
        self.boards.board_mut(0).type_in(keys);
    }

    fn pc(&self) -> Option<u64> {
        Some(self.board().chip().processor().pc().into())
    }

    fn step(&mut self, step: u64, typist: &mut Typist) -> Result<Option<String>, Halt> {
        if step.is_multiple_of(HAND_EVERY) {
            let board = self.boards.board_mut(0);
            self.hands.look(&mut typist.script, board);
        }
        self.go_on().map_err(Halt::Failed)?;
        let board = self.board();
        let is_alone = self.hands.is_done() && !(typist.may_type() && board.answers_a_key());
        if is_alone && self.boards.rests() {
            return rests(board, &self.progress[0], step).map(Some);
        }
        Ok(None)
    }

    fn last(&self) -> Option<String> {
        let last = self.progress[0].last;
        last.map(|last| format!("the last exception: {last}"))
    }

    fn registers(&self) -> String {
        let cpu = self.board().chip().processor();
        format!("pc = {:#x}, r0 = {:#x}", cpu.pc(), cpu.r(0))
    }

    fn remarks(&self) -> Vec<String> {
        remarks(self.board(), &self.progress[0])
    }

    fn finish(&self, request: &Request) -> Result<Vec<String>, Refusal> {
        let mut said = Vec::new();
        if let Some(path) = &request.save_data {
            let saved = save(self.board(), path);
            said.push(saved.map_err(|why| (path.clone(), why.to_string()))?);
        }
        if let Some((file, other)) = request.by_radio.as_ref().zip(self.boards.boards().get(1)) {
            said.extend(the_other(file, other, &self.progress[1]));
        }
        Ok(said)
    }

    fn left(&self, script: &Script) -> Option<String> {
        self.hands.left(script)
    }
}

/// What there is to say about the other board: where it is, what the first one's report has too, and what it printed.
fn the_other(file: &str, board: &Microbit, progress: &Progress) -> Vec<String> {
    let cpu = board.chip().processor();
    let mut said = vec![format!(
        "the other board, with {file}: pc = {:#x}",
        cpu.pc()
    )];
    if let Some(fault) = progress.crash(board) {
        said.push(format!("  it crashed: {fault}"));
    }
    let all = remarks(board, progress);
    said.extend(all.into_iter().map(|line| format!("  {line}")));
    let printed = String::from_utf8_lossy(board.terminal().heard());
    if !printed.is_empty() {
        said.push("  what it printed:".to_owned());
        said.extend(printed.lines().map(|line| format!("  | {line}")));
    }
    said
}

/// The number of the micro:bit V2 in a file with sections for several boards.
const VERSION_2: u16 = 0x9903;

/// What there is to say about the board, a line each.
fn remarks(board: &Microbit, progress: &Progress) -> Vec<String> {
    let mut said = vec![format!("the board was on for {} s", seconds(board.time()))];
    let notes = board.chip().notes();
    if notes.resets > 0 {
        said.push(format!("the chip started {} times", notes.resets + 1));
    }
    if let Some((at, fault)) = progress.lockup {
        let times = progress.lockups;
        let first = fault.map_or_else(String::new, |fault| format!("{fault}, and then "));
        said.push(format!("the processor was locked up {times} times, which starts the chip again; the last time: {first}locked up at {at:#x}"));
    }
    if let Some(rows) = progress.picture.rows(board.lights()) {
        said.push("what the lights showed last:".to_owned());
        said.extend(rows);
    }
    said.extend(light("light of the microphone", board.microphone()));
    if let Some((name, bytes)) = board.interface().shown() {
        let size = bytes.len();
        said.push(format!(
            "a computer sees the file {name} with {size} bytes on the board"
        ));
    }
    let terminal = board.terminal();
    let (broken, rate) = terminal.broken();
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
            notes.lost,
            "characters that the serial port of the chip could not take".to_owned(),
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
            notes.strays,
            "accesses to a device of the chip where it has no such register".to_owned(),
        ),
        (
            notes.powered_down,
            "accesses to a memory of the chip that has no power".to_owned(),
        ),
        (
            notes.ignored,
            "writes to the flash memory or the user's settings that did nothing".to_owned(),
        ),
        (
            notes.fights,
            "cycles in which the chip and the board drove a pin to different levels".to_owned(),
        ),
    ]));
    said
}

/// Save the file that a computer sees on the board, at `path`: what there is to say about it.
fn save(board: &Microbit, path: &str) -> std::io::Result<String> {
    match board.interface().shown() {
        None => Ok("a computer sees no file with data on the board, so none was saved".to_owned()),
        Some((_, bytes)) => std::fs::write(path, bytes).map(|()| format!("it is in {path}")),
    }
}

/// The board with the program of the file at `path` in its chip and the power on.
fn started(mut board: Microbit, path: &str) -> Result<Microbit, Refusal> {
    let refused = |why| (path.to_owned(), why);
    load(&mut board, &file(path)?).map_err(refused)?;
    let started = board.start();
    started.map_err(|error| refused(format!("the model failed: {error:?}")))?;
    Ok(board)
}

/// The board of `request`, and the other one that it names.
fn made(request: &Request, typist: &mut Typist) -> Result<Running, Refusal> {
    let hands;
    (typist.script, hands) = script(request, Hands::read)?;
    let board = Microbit::new(request.serial_input.as_bytes());
    let board = started(board, &request.program)?;
    let boards = match &request.by_radio {
        None => Together::alone(board),
        Some(path) => Together::two([board, started(Microbit::another(), path)?]),
    };
    Ok(Running {
        boards,
        progress: Default::default(),
        hands,
    })
}

/// Run the program that `request` names on the board.
pub fn run(request: &Request) -> ExitCode {
    run_board(request, |typist| made(request, typist))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A light that is on while another row has its turn, one that was on long ago, and one that has just come on.
    #[test]
    fn the_last_picture_counts() {
        // Fifty milliseconds, as the book says.
        let long = 50_000_000_000;
        let mut picture = Picture::default();
        let mut lights = [Light::default(); 25];
        assert_eq!(picture.rows(&lights), None);
        let dark = [" . . . . ."; 5].map(str::to_owned);
        let with = |at: usize| {
            let mut rows = dark.clone();
            rows[at / 5].replace_range(at % 5 * 2 + 1..at % 5 * 2 + 2, "#");
            rows
        };
        lights[7].shows(1, true);
        lights[7].shows(2, false);
        picture.look(3, &lights);
        assert_eq!(picture.rows(&lights), Some(with(7)));
        // It stays for one while more, and for less than two.
        picture.look(long - 1, &lights);
        assert_eq!(picture.marks[1].0, 0);
        picture.look(long, &lights);
        picture.look(2 * long - 1, &lights);
        assert_eq!(picture.rows(&lights), Some(with(7)));
        picture.look(2 * long, &lights);
        assert_eq!(picture.rows(&lights), Some(dark.clone()));
        lights[24].shows(2 * long + 5, true);
        assert_eq!(picture.rows(&lights), Some(with(24)));
    }

    #[test]
    fn exceptions_have_their_names() {
        let names = [2, 3, 4, 5, 6, 11, 12, 14, 15, 16, 63].map(|number| {
            let said = Taken { number, at: 0x1A4 }.to_string();
            said.strip_suffix(" at 0x1a4")
                .expect("the place")
                .to_owned()
        });
        assert_eq!(
            names.join(", "),
            "NMI, HardFault, MemManage, BusFault, UsageFault, SVCall, DebugMonitor, PendSV, SysTick, interrupt 0, interrupt 47"
        );
    }
}
