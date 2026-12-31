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

use super::live::Live;
use super::script::Script;
use super::{Console, Halt, Request, Typist, SHOW_EVERY, SPENT};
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

/// Picoseconds in a millisecond.
const MILLISECOND: u64 = 1_000_000_000;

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

/// Run until the program ends, crashes, or has spent its steps: how it ended, or why it did not.
fn until_it_ends(
    boards: &mut Together,
    progress: &mut [Progress],
    request: &Request,
    typist: &mut Typist,
    hands: &mut Hands,
    console: &mut Console<std::io::Stdout>,
) -> Result<String, Halt> {
    let failed = |why| Err(Halt::Failed(why));
    for step in 1..=request.steps {
        let board = boards.board_mut(0);
        if step % SHOW_EVERY == 0 {
            console.show(board.terminal().heard());
            if console.failed.is_some() {
                return failed(format!("stopped after {step} steps"));
            }
            let keys = typist.look(step, board.terminal().heard());
            board.type_in(&keys.map_err(Halt::Failed)?);
        }
        if step % HAND_EVERY == 0 {
            hands.look(&mut typist.script, board);
        }
        let pc = board.chip().processor().pc();
        if request.stop_at == Some(pc.into()) {
            let steps = step - 1;
            return Ok(format!("stopped at {pc:#x}, after {steps} steps"));
        }
        go_on(boards, progress).map_err(Halt::Failed)?;
        let board = &boards.boards()[0];
        let is_alone = hands.is_done() && !(typist.may_type() && board.answers_a_key());
        if is_alone && boards.rests() {
            return rests(board, &progress[0], step);
        }
    }
    let last = progress[0].last;
    let last = last.map_or_else(String::new, |last| format!("; the last exception: {last}"));
    Err(Halt::Spent(format!(
        "still running after {} steps{last}",
        request.steps
    )))
}

/// The boards go on until the first one has made a step.
fn go_on(boards: &mut Together, progress: &mut [Progress]) -> Result<(), String> {
    loop {
        let next = boards.next();
        let pc = boards.boards()[next].chip().processor().pc();
        let did = boards.step();
        let did = did.map_err(|error| format!("the model failed: {error:?}"))?;
        progress[next].takes(pc, did, &boards.boards()[next]);
        if next == 0 {
            return Ok(());
        }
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

/// A time in seconds, with their thousandths.
fn seconds(picoseconds: u64) -> String {
    let all = picoseconds / MILLISECOND;
    format!("{}.{:03} s", all / 1000, all % 1000)
}

/// What there is to say about the board, a line each.
fn remarks(board: &Microbit, progress: &Progress) -> Vec<String> {
    let mut said = vec![format!("the board was on for {}", seconds(board.time()))];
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
    let microphone = board.microphone();
    if microphone.times > 0 {
        let now = if microphone.is_on { "on" } else { "off" };
        let times = microphone.times;
        said.push(format!(
            "the light of the microphone went on {times} times, and is {now}"
        ));
    }
    if let Some((name, bytes)) = board.interface().shown() {
        let size = bytes.len();
        said.push(format!(
            "a computer sees the file {name} with {size} bytes on the board"
        ));
    }
    let terminal = board.terminal();
    let (broken, rate) = terminal.broken();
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
    ] {
        if count > 0 {
            said.push(format!("{what}: {count}"));
        }
    }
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
fn made(mut board: Microbit, path: &str) -> Result<Microbit, String> {
    let file = std::fs::read(path).map_err(|why| why.to_string())?;
    load(&mut board, &file)?;
    let started = board.start();
    started.map_err(|error| format!("the model failed: {error:?}"))?;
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
    let mut hands = Hands::default();
    if let Some(path) = &request.serial_script {
        let text = std::fs::read_to_string(path).map_err(|why| why.to_string());
        match text.and_then(|text| Hands::read(&text)) {
            Err(why) => return refused(path, &why),
            Ok(all) => (typist.script, hands) = all,
        }
    }
    let board = Microbit::new(request.serial_input.as_bytes());
    let board = match made(board, &request.program) {
        Err(why) => return refused(&request.program, &why),
        Ok(board) => board,
    };
    let mut boards = match &request.by_radio {
        None => Together::alone(board),
        Some(path) => match made(Microbit::another(), path) {
            Err(why) => return refused(path, &why),
            Ok(other) => Together::two([board, other]),
        },
    };
    // Last, so that nothing is refused with the terminal prepared.
    if let Some(path) = &request.serial_live {
        match Live::open(path) {
            Err(why) => return refused(path, &why),
            Ok(live) => typist.live = Some(live),
        }
    }
    let mut progress = [Progress::default(), Progress::default()];
    let mut shown = Console::new(std::io::stdout());
    let end = until_it_ends(
        &mut boards,
        &mut progress,
        request,
        &mut typist,
        &mut hands,
        &mut shown,
    );
    let board = &boards.boards()[0];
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
    let cpu = board.chip().processor();
    let (pc, r0) = (cpu.pc(), cpu.r(0));
    eprintln!("board run: {how}; pc = {pc:#x}, r0 = {r0:#x}");
    for line in remarks(board, &progress[0]) {
        eprintln!("{line}");
    }
    if let Some(path) = &request.save_data {
        match save(board, path) {
            Err(why) => return refused(path, &why),
            Ok(said) => eprintln!("{said}"),
        }
    }
    if let Some((file, other)) = request.by_radio.as_ref().zip(boards.boards().get(1)) {
        for line in the_other(file, other, &progress[1]) {
            eprintln!("{line}");
        }
    }
    if let Some(left) = hands.left(&typist.script) {
        eprintln!("{left}");
    }
    ExitCode::from(code)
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
    fn a_time_has_thousandths() {
        for (time, said) in [
            (999_999_999, "0.000 s"),
            (7_000_000_000, "0.007 s"),
            (1_023_999_999_999, "1.023 s"),
            (61_050_000_000_000, "61.050 s"),
        ] {
            assert_eq!(seconds(time), said);
        }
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
