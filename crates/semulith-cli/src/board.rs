//! `semulith board` — run a program on one of the boards, or a board's own firmware probes
//! (`P5-BOARD.16`).
//!
//! `semulith board run <elf>` places the program in RAM, starts the processor at its entry, and
//! runs until the program ends, crashes, or has spent its step budget. `--board` names the board:
//! `netboard-lab-v0` when nothing is said, or `virtboard-lab-v0`, on which a program can say that it
//! has finished or failed (`P5-BOARD.15`), or `computer-lab-v0`, which has a disk as well
//! (`P7-COMPUTER.2`), or `hifive1b-lab-v0`, a board with a microcontroller, which takes a 32-bit file and starts it as
//! the real one does ([`hifive1`], `MCU-FE310.4`), or `pico-lab-v0`, the Raspberry Pi Pico, which does the same with a file for its Arm
//! processors ([`pico`], `MCU-RP2040.4`), or `pico-2-lab-v0`, the Raspberry Pi Pico 2 with its processors for RISC-V ([`pico2`], `MCU-RP2350.4`), or `uno-r3-lab-v0`, the Arduino UNO R3, whose programs are ELF or `.hex` files ([`uno`], `MCU-AVR.4`),
//! or `microbit-v2-lab-v0`, the micro:bit V2, with the same two kinds of files ([`microbit`], `MCU-NRF52833.4`). On each, a program ends when nothing more can happen: it
//! jumps to itself, or waits, and no interrupt can come. It has crashed when a trap leads to a
//! handler whose first instruction traps to itself for ever, as when no handler was ever set. The
//! program's console text goes to standard output and nothing else does, so it can be redirected;
//! what became of the run goes to standard error. Exit codes: 0 the program ended, and did not say
//! that it failed; 3 its steps are spent, and it had not ended; 1 otherwise; 2 usage, or a file that cannot be used.
//!
//! `semulith board hardware --board=NAME` writes the board's hardware description to standard output, from the same
//! definition that the machine is made from ([`semulith_board::hardware`], `BOARD-COMPOSE.3`). Another project can hold
//! its own description of the board against it. Exit codes: 0 written; 2 usage, or a board that has none.
//!
//! What arrives on the serial port is known before the run: `--serial-input` gives a text that arrives
//! from the start, and `--serial-script` a file that also says when, by what the console shows
//! ([`script`], `P6-LINUX.4`).
//!
//! `--serial-live` lets a person type instead, and writes down what was typed as such a script
//! ([`live`]).
//!
//! A program that asks for a reset ends the run, unless `--restarts` allows another start
//! (`P6-LINUX.6`). A start is cold: a new board and a new processor, with the file loaded again
//! (`D-VIRT-RESET`). Only what is outside the machine goes on: the console, the script and the budget.
//!
//! `--disk` names the file that is the disk of `computer-lab-v0`. A start after a reset finds the disk
//! as the program left it. When the command ends the file has what the program made stable ([`disk`]).
//! `--disk-read-only` names one that no program can write.
//!
//! `--other-machine` names a program that is at the other end of the network of `computer-lab-v0`.
//! `--network-record` writes down what passed, and `--network-replay` plays it again without the program
//! ([`network`], `P7-COMPUTER.4`).
//!
//! `--design` puts a block beside a board that is put together from its description, at an address where the board has nothing. Its inside is
//! a design in another program, which `--simulator` starts, or the model of this project ([`design`], `COSIM.5`).
//!
//! `--stop-at` ends the run before the instruction at an address, and `--save` keeps the processor
//! and the RAM as the run left them ([`save`], `P6-LINUX.3`).
//!
//! `--snapshot-after` stops the run after so many steps, and `--snapshot` names the new file that all of it goes into.
//! `--resume` goes on from there in another process, and nothing that follows shows that the run ever stopped
//! ([`snapshot`], `P7-COMPUTER.6`).
//!
//! `semulith board probe` runs each firmware probe of the board, which `--board` names as well, and
//! prints what it found. The third board runs the second one's too. Exit codes: 0 all passed; 1 otherwise; 2 usage.
use crate::usage;
use semulith_board::assembled::{Assembled, Part};
use semulith_board::carried;
use semulith_board::carry::{Carrier, Carry, Damaged};
use semulith_board::clint::Clint;
use semulith_board::computer::{self, Computer, WIRE_TICKS};
use semulith_board::finisher::{Ask, Finisher};
use semulith_board::hardware;
use semulith_board::netboard::{self, Netboard, Region};
use semulith_board::plic::Plic;
use semulith_board::virtboard::{self, Line, Virtboard};
use semulith_board::virtio_blk::VirtioBlk;
use semulith_board::virtio_net::VirtioNet;
use semulith_board::{lan9118, probe};
use semulith_core::env::Environment;
use semulith_core::exec_rv64gc::{self, HartEvent, StepRv64gc};
use semulith_core::inputs::Inputs;
use semulith_core::interrupts;
use semulith_core::outcome::ModelError;
use semulith_core::privilege::PrivilegedHart;
use semulith_core::state_rv64gc::{ArchitecturalState, CSR_MCYCLE, CSR_MINSTRET, CSR_STIMECMP};
use semulith_verify::elf;
use semulith_verify::events::summary::cause_name;
use std::io::Write;
use std::process::ExitCode;

mod assembled;
mod cable;
mod design;
mod disk;
mod hifive1;
mod live;
mod micro;
mod microbit;
mod network;
mod pico;
mod pico2;
mod save;
mod script;
mod share;
mod snapshot;
mod uno;
use disk::DiskFile;
use live::{Live, Look};
use network::Network;
use script::Script;
use share::Shares;
use snapshot::{Origin, Run, Saved};

const DEFAULT_STEPS: u64 = 100_000_000;
/// The exit code of a run whose steps are spent. A program that never ends by itself, as a system that waits for its next
/// timer interrupt, is told from one that failed or crashed.
const SPENT: u8 = 3;
const NETBOARD: &str = "netboard-lab-v0";
const VIRTBOARD: &str = "virtboard-lab-v0";
const COMPUTER: &str = "computer-lab-v0";
/// The boards with a model that was written for them. The machine of any other is always put together from its
/// description.
const WRITTEN: [&str; 8] = [
    NETBOARD,
    VIRTBOARD,
    COMPUTER,
    hifive1::NAME,
    microbit::NAME,
    pico::NAME,
    pico2::NAME,
    uno::NAME,
];
/// The boards with a microcontroller. They start a program as the real ones do, and have no description yet.
const MICROCONTROLLERS: [&str; 5] = [
    hifive1::NAME,
    pico::NAME,
    pico2::NAME,
    uno::NAME,
    microbit::NAME,
];
/// The processor has the C extension, so an instruction starts at any even address.
const IALIGN_BITS: u64 = 16;
/// Steps between two looks at the console: some milliseconds. Keys arrive at a look.
const SHOW_EVERY: u64 = 1 << 16;

pub fn command(args: &[String]) -> ExitCode {
    match args.split_first() {
        Some((action, rest)) if action == "run" => match Request::read(rest) {
            Ok(request) if request.assembled => {
                let plan = assembled::plan(&request.board).expect("the request was looked at");
                if let Some(asked) = &request.design {
                    return match asked.open(plan) {
                        Err(why) => {
                            eprintln!("board run: the design: {why}");
                            ExitCode::from(2)
                        }
                        Ok(design) => run(&request, |serial, _, disk| {
                            asked.beside(plan, design, serial, disk)
                        }),
                    };
                }
                run(&request, |serial, _, disk| {
                    Assembled::new(plan, serial, disk)
                })
            }
            Ok(request) if request.board == hifive1::NAME => hifive1::run(&request),
            Ok(request) if request.board == pico::NAME => pico::run(&request),
            Ok(request) if request.board == pico2::NAME => pico2::run(&request),
            Ok(request) if request.board == uno::NAME => uno::run(&request),
            Ok(request) if request.board == microbit::NAME => microbit::run(&request),
            Ok(request) if request.board == VIRTBOARD => {
                run(&request, |serial, _, _| Virtboard::new(serial))
            }
            Ok(request) if request.board == COMPUTER => {
                run(&request, |serial, _, disk| Computer::new(serial, disk))
            }
            Ok(request) => run(&request, |serial, frames, _| Netboard::new(serial, frames)),
            Err(why) => usage(&format!("board run: {why}")),
        },
        Some((action, rest)) if action == "probe" => match rest {
            [] => probes(NETBOARD),
            [option] if option.starts_with("--board=") => probes(&option["--board=".len()..]),
            _ => usage("board probe: takes --board and nothing else"),
        },
        Some((action, rest)) if action == "simulator" => match rest {
            [] => design::serve(),
            _ => usage("board simulator: takes nothing"),
        },
        Some((action, rest)) if action == "hardware" => match rest {
            [option] if option.starts_with("--board=") => {
                let board = &option["--board=".len()..];
                match hardware::description(board) {
                    Some(text) => {
                        print!("{text}");
                        ExitCode::SUCCESS
                    }
                    None => usage(&format!(
                        "board hardware: {}",
                        has_none(board, "description")
                    )),
                }
            }
            _ => usage("board hardware: takes --board and nothing else"),
        },
        _ => usage("board: run <elf> | probe | hardware | simulator"),
    }
}

struct Request {
    board: String,
    /// The machine is put together from the board's description.
    assembled: bool,
    program: String,
    steps: u64,
    serial_input: String,
    serial_script: Option<String>,
    serial_live: Option<String>,
    frames: Option<String>,
    /// The file that is the disk, and whether it can only be read.
    disk: Option<(String, bool)>,
    /// The program at the other end of the network, a recording of it, and a new file for one.
    other_machine: Option<String>,
    network_replay: Option<String>,
    network_record: Option<String>,
    restarts: u64,
    /// What the boot ROM of a microcontroller holds.
    boot_rom: Option<String>,
    /// The user is at the USB cable of the board (`true`), or at its serial port.
    usb_console: Option<bool>,
    /// The program of a second micro:bit in reach of the first one's radio.
    by_radio: Option<String>,
    /// Where the file goes that the micro:bit shows to a computer.
    save_data: Option<String>,
    /// The bits a second at which the terminal of the UNO sends and reads.
    serial_rate: Option<u64>,
    stop_at: Option<u64>,
    save: Option<String>,
    /// The steps after which the run stops, and the new file it goes into.
    snapshot: Option<(u64, String)>,
    resume: Option<String>,
    /// The block beside the board.
    design: Option<design::Asked>,
}

impl Request {
    fn read(args: &[String]) -> Result<Self, String> {
        let mut program = None;
        let mut request = Self {
            board: NETBOARD.to_owned(),
            assembled: false,
            program: String::new(),
            steps: DEFAULT_STEPS,
            serial_input: String::new(),
            serial_script: None,
            serial_live: None,
            frames: None,
            disk: None,
            other_machine: None,
            by_radio: None,
            save_data: None,
            network_replay: None,
            network_record: None,
            restarts: 0,
            boot_rom: None,
            usb_console: None,
            serial_rate: None,
            stop_at: None,
            save: None,
            snapshot: None,
            resume: None,
            design: None,
        };
        let (mut after, mut file) = (None, None);
        let (mut beside, mut simulator) = (None, None);
        for arg in args {
            if let Some(steps) = arg.strip_prefix("--steps=") {
                request.steps = steps.parse().map_err(|_| "--steps wants an integer")?;
            } else if let Some(times) = arg.strip_prefix("--restarts=") {
                request.restarts = times.parse().map_err(|_| "--restarts wants an integer")?;
            } else if let Some(path) = arg.strip_prefix("--boot-rom=") {
                request.boot_rom = Some(path.to_owned());
            } else if let Some(console) = arg.strip_prefix("--console=") {
                request.usb_console = Some(match console {
                    "usb" => true,
                    "uart" => false,
                    _ => return Err(format!("--console: {console} is neither uart nor usb")),
                });
            } else if let Some(rate) = arg.strip_prefix("--serial-rate=") {
                let rate = rate
                    .parse()
                    .ok()
                    .filter(|rate| (1..=2_000_000).contains(rate));
                request.serial_rate =
                    Some(rate.ok_or("--serial-rate wants bits a second, up to 2000000")?);
            } else if let Some(address) = arg.strip_prefix("--stop-at=") {
                let digits = address.strip_prefix("0x").unwrap_or("none");
                let address = u64::from_str_radix(digits, 16);
                request.stop_at = Some(address.map_err(|_| "--stop-at wants an address, as 0x…")?);
            } else if let Some(path) = arg.strip_prefix("--save=") {
                request.save = Some(path.to_owned());
            } else if let Some(path) = arg.strip_prefix("--snapshot=") {
                file = Some(path.to_owned());
            } else if let Some(steps) = arg.strip_prefix("--snapshot-after=") {
                let steps = steps.parse::<u64>();
                after = Some(steps.map_err(|_| "--snapshot-after wants an integer")?);
            } else if let Some(path) = arg.strip_prefix("--resume=") {
                request.resume = Some(path.to_owned());
            } else if let Some(name) = arg.strip_prefix("--board=") {
                if !MICROCONTROLLERS.contains(&name) && hardware::description(name).is_none() {
                    return Err(no_board(name));
                }
                request.board = name.to_owned();
            } else if let Some(text) = arg.strip_prefix("--design=") {
                if beside.replace(text).is_some() {
                    return Err("more than one --design".to_owned());
                }
            } else if let Some(command) = arg.strip_prefix("--simulator=") {
                simulator = Some(command.to_owned());
            } else if arg == "--assembled" {
                request.assembled = true;
            } else if let Some(text) = arg.strip_prefix("--serial-input=") {
                request.serial_input = text.to_owned();
            } else if let Some(path) = arg.strip_prefix("--serial-script=") {
                request.serial_script = Some(path.to_owned());
            } else if let Some(path) = arg.strip_prefix("--serial-live=") {
                request.serial_live = Some(path.to_owned());
            } else if let Some(path) = arg.strip_prefix("--frames=") {
                request.frames = Some(path.to_owned());
            } else if let Some(path) = arg.strip_prefix("--by-radio=") {
                request.by_radio = Some(path.to_owned());
            } else if let Some(path) = arg.strip_prefix("--save-data=") {
                request.save_data = Some(path.to_owned());
            } else if let Some(command) = arg.strip_prefix("--other-machine=") {
                request.other_machine = Some(command.to_owned());
            } else if let Some(path) = arg.strip_prefix("--network-replay=") {
                request.network_replay = Some(path.to_owned());
            } else if let Some(path) = arg.strip_prefix("--network-record=") {
                request.network_record = Some(path.to_owned());
            } else if let Some((path, read_only)) = disk_option(arg) {
                if request.disk.replace((path.to_owned(), read_only)).is_some() {
                    return Err(format!("more than one disk: {COMPUTER} has one"));
                }
            } else if arg.starts_with("--") {
                return Err(format!("unknown option {arg}"));
            } else if program.replace(arg.clone()).is_some() {
                return Err("more than one program".to_owned());
            }
        }
        request.assembled |= !WRITTEN.contains(&request.board.as_str());
        let board = &request.board;
        if request.assembled && assembled::plan(board).is_none() {
            return Err(format!(
                "--assembled: not all parts of {board} can be put together from its description yet"
            ));
        }
        match beside {
            None if simulator.is_some() => {
                return Err("--simulator: there is no --design for it".to_owned())
            }
            None => {}
            Some(_) if !request.assembled => {
                return Err(format!("--design: only a board that is put together from its description can have one: {board} needs --assembled"));
            }
            Some(text) => request.design = Some(design::Asked::read(text, simulator)?),
        }
        if board != NETBOARD && request.frames.is_some() {
            return Err(format!("--frames: {board} has no network chip"));
        }
        let has_disk = assembled::has(board, |part| matches!(part, Part::Disk { .. }));
        if !has_disk && request.disk.is_some() {
            return Err(format!("--disk: {board} has no disk, {COMPUTER} has"));
        }
        let ends = [
            ("--other-machine", request.other_machine.is_some()),
            ("--network-replay", request.network_replay.is_some()),
            ("--network-record", request.network_record.is_some()),
        ];
        let mut named = ends.iter().filter(|(_, given)| *given);
        if let Some((option, _)) = named.next() {
            if !assembled::has(board, |part| matches!(part, Part::Network { .. })) {
                return Err(format!("{option}: only {COMPUTER} has that network"));
            }
            if request.network_replay.is_some() && named.next().is_some() {
                return Err("--network-replay: the recording is all there is to it".to_owned());
            }
        }
        if request.board == NETBOARD && request.restarts > 0 {
            return Err(format!(
                "--restarts: no program can ask {NETBOARD} for a reset"
            ));
        }
        request.snapshot = match (after, file) {
            (None, None) => None,
            (Some(after), Some(file)) => Some((after, file)),
            _ => return Err("--snapshot and --snapshot-after belong together".to_owned()),
        };
        request.fits_a_microcontroller()?;
        request.fits_a_snapshot()?;
        request.program = program.ok_or("a program is required, as an ELF file")?;
        Ok(request)
    }

    /// The board's name, and that its machine is put together if there is another: a snapshot of the one
    /// is none of the other.
    fn machine(&self) -> String {
        let how = if self.assembled { ", assembled" } else { "" };
        self.board.clone() + how
    }

    /// Whether the options are for a board with a microcontroller, if it is one.
    fn fits_a_microcontroller(&self) -> Result<(), String> {
        let board = self.board.as_str();
        if self.boot_rom.is_some() && board != pico::NAME {
            return Err(format!("--boot-rom: only {} takes one", pico::NAME));
        }
        if self.usb_console.is_some() && board != pico::NAME {
            return Err(format!("--console: only {} has more than one", pico::NAME));
        }
        if self.by_radio.is_some() && board != microbit::NAME {
            return Err(format!("--by-radio: only {} has a radio", microbit::NAME));
        }
        if self.save_data.is_some() && board != microbit::NAME {
            return Err(format!(
                "--save-data: only {} shows a file to a computer",
                microbit::NAME
            ));
        }
        if self.serial_rate.is_some() && board != uno::NAME {
            return Err(format!(
                "--serial-rate: only {} has a terminal with other rates",
                uno::NAME
            ));
        }
        if !MICROCONTROLLERS.contains(&board) {
            return Ok(());
        }
        let has_none = format!("{board} has none yet");
        let again = format!("{board} starts again by itself");
        let options = [
            ("--save", self.save.is_some(), has_none.as_str()),
            ("--snapshot", self.snapshot.is_some(), &has_none),
            ("--resume", self.resume.is_some(), &has_none),
            ("--restarts", self.restarts > 0, &again),
        ];
        match options.iter().find(|(_, is_given, _)| *is_given) {
            Some((option, _, why)) => Err(format!("{option}: {why}")),
            None => Ok(()),
        }
    }

    /// Whether the options go with `--snapshot` and `--resume`, if one of them is there.
    fn fits_a_snapshot(&self) -> Result<(), String> {
        let option = match (&self.resume, &self.snapshot) {
            (Some(_), _) => "--resume",
            (None, Some(_)) => "--snapshot",
            (None, None) => return Ok(()),
        };
        if self.board == NETBOARD {
            return Err(format!("{option}: {NETBOARD} has no snapshots"));
        }
        if self.design.is_some() {
            return Err(format!(
                "{option}: a snapshot cannot hold what is in the design"
            ));
        }
        if self.other_machine.is_some() || self.network_record.is_some() {
            return Err(format!("{option}: a snapshot cannot hold the other machine: record a whole run, and play it with --network-replay"));
        }
        if self.snapshot.is_some() && self.save.is_some() {
            return Err("--save: a run that stops for --snapshot has not ended".to_owned());
        }
        if self.resume.is_some() {
            if self.network_replay.is_some() {
                return Err(
                    "--network-replay: the snapshot has what is left of its recording".to_owned(),
                );
            }
            if !self.serial_input.is_empty() {
                return Err("--serial-input: that arrived when the run began".to_owned());
            }
        }
        Ok(())
    }
}

/// Why a board that has no `what` has none.
fn has_none(board: &str, what: &str) -> String {
    if MICROCONTROLLERS.contains(&board) || hardware::description(board).is_some() {
        format!("{board} has no {what} yet")
    } else {
        no_board(board)
    }
}

fn no_board(name: &str) -> String {
    let boards = hardware::DESCRIPTIONS.iter().map(|(board, _)| *board);
    let boards: Vec<&str> = boards.chain(MICROCONTROLLERS).collect();
    let (last, others) = boards.split_last().expect("there are boards");
    format!("no board {name}: {} or {last}", others.join(", "))
}

/// The file that a disk option names, and whether the disk can only be read.
fn disk_option(arg: &str) -> Option<(&str, bool)> {
    let writable = arg.strip_prefix("--disk=").map(|path| (path, false));
    writable.or_else(|| Some((arg.strip_prefix("--disk-read-only=")?, true)))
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
#[derive(Clone, Copy, Debug, Default)]
struct Trap {
    cause: u64,
    value: u64,
    at: u64,
}
carried!(Trap { cause, value, at });

impl std::fmt::Display for Trap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = cause_name(&format!("{:#x}", self.cause));
        write!(f, "{name} at {:#x}, value {:#x}", self.at, self.value)
    }
}

/// What came of one step.
enum Step {
    /// The program goes on.
    Went,
    /// It asked the machine to end the run.
    Asked(Ask),
    /// The model failed, or its contract did.
    Failed(ModelError),
    /// The design beside the board failed.
    Broke(String),
}

/// What this command needs of a board.
trait Machine: Environment {
    /// The regions of its RAM. Programs are loaded into the first.
    fn ram_regions(&self) -> Vec<Region>;
    /// Where the hart begins, when the program's first instruction is at `entry`.
    fn start(&mut self, entry: u64) -> u64 {
        entry
    }
    /// Place `part` in RAM, or say that it does not fit.
    fn place(&mut self, addr: u64, part: &[u8]) -> bool;
    /// `len` bytes from `addr` on belong to the program and are not in its file, so they are 0. RAM that
    /// reads 0 after a reset needs nothing for that.
    fn clear(&mut self, _addr: u64, _len: u64) {}
    /// The whole RAM, each region with its first address.
    fn ram(&self) -> Vec<(u64, Vec<u8>)> {
        let whole = |region: Region| {
            let size = usize::try_from(region.size).expect("it is in this memory");
            let mut bytes = vec![0; size];
            self.read(region.base, &mut bytes);
            (region.base, bytes)
        };
        self.ram_regions().into_iter().map(whole).collect()
    }
    /// `out.len()` bytes of RAM from `addr` on.
    fn read(&self, addr: u64, out: &mut [u8]);
    /// One step of `hart`, with its events in `seen`.
    fn step(&mut self, hart: &mut ArchitecturalState, seen: &mut Vec<HartEvent>) -> Step;
    /// Whether `hart` can still get an interrupt without doing anything for it: from time alone, from
    /// what a device has under way, or, if somebody `outside` may begin something, from there. The
    /// processor's own rules are asked, as if each of these had come.
    fn may_be_interrupted(&self, hart: &mut ArchitecturalState, outside: bool) -> bool;
    /// What the program has written on its console so far.
    fn said(&self) -> &[u8];
    /// `characters` arrive on the serial port, after what is still to arrive.
    fn type_in(&mut self, characters: &[u8]);
    /// Hand what the board has sent to the other end of its `network`, and bring it what comes from there.
    /// `begins`: the board has just been switched on or reset. A board without that network does nothing.
    fn meet(&mut self, _network: &mut Network, _begins: bool) -> Result<(), String> {
        Ok(())
    }
    /// What has not arrived on the serial port, for the next start. Only a board that a program can
    /// reset is asked.
    fn take_input(&mut self) -> Vec<u8> {
        Vec::new()
    }
    /// The board after a cold reset, with `serial_input` still to arrive. Only one that a program can reset is asked.
    fn restarted(self, _serial_input: &[u8]) -> Self
    where
        Self: Sized,
    {
        self
    }
    /// All of the board's state goes to `by`, or comes from there. Only a board that has snapshots is asked.
    fn state(&mut self, _by: &mut Carrier<'_>) -> Result<(), Damaged> {
        Err(Damaged("a board without snapshots"))
    }
    /// What has begun and not ended, a few words for each. `hart` is where the supervisor sets its timer.
    fn under_way(&self, _hart: &ArchitecturalState) -> Vec<String> {
        Vec::new()
    }
    /// The run is over: the disk, with its power on, from a board that has one.
    fn into_disk(self) -> Option<VirtioBlk>
    where
        Self: Sized,
    {
        None
    }
    /// The run is over: the program's console text, whole.
    fn console(&mut self) -> &[u8];
    /// The run is over: what else there is to say about it, a line each.
    fn remarks(&mut self) -> Vec<String>;
}

/// What the interrupt rules say of `hart` as it is. A waiting processor wakes for any enabled
/// interrupt, whether or not it would be taken.
fn interrupted(hart: &mut ArchitecturalState) -> bool {
    if hart.hart_state().is_waiting() {
        interrupts::wake_pending(hart)
    } else {
        interrupts::pending(hart).is_some()
    }
}

/// [`interrupted`], with the supervisor's timer expired.
fn supervisor_timer_expired(hart: &mut ArchitecturalState) -> bool {
    let due = hart.csr_raw(CSR_STIMECMP);
    hart.csr_write_raw(CSR_STIMECMP, 0);
    let may = interrupted(hart);
    hart.csr_write_raw(CSR_STIMECMP, due);
    may
}

impl Machine for Netboard {
    fn ram_regions(&self) -> Vec<Region> {
        vec![netboard::map::RAM0]
    }

    fn place(&mut self, addr: u64, part: &[u8]) -> bool {
        self.load_image(addr, part).is_ok()
    }

    fn read(&self, addr: u64, out: &mut [u8]) {
        self.read_ram(addr, out).expect("the RAM has it");
    }

    fn step(&mut self, hart: &mut ArchitecturalState, seen: &mut Vec<HartEvent>) -> Step {
        match self.run_observed(hart, 1, seen) {
            netboard::Stop::Steps => Step::Went,
            netboard::Stop::Failed(error) => Step::Failed(error),
        }
    }

    /// This board drives no level (`OB-GC-ENV-INTERRUPT-SOURCES-V6`), so the processor's own timer
    /// is the only one.
    fn may_be_interrupted(&self, hart: &mut ArchitecturalState, _: bool) -> bool {
        supervisor_timer_expired(hart)
    }

    fn said(&self) -> &[u8] {
        self.uart0().sent()
    }

    fn type_in(&mut self, characters: &[u8]) {
        Netboard::type_in(self, characters);
    }

    fn console(&mut self) -> &[u8] {
        Netboard::console(self)
    }

    fn remarks(&mut self) -> Vec<String> {
        let mut said = Vec::new();
        for (number, frame) in (1..).zip(self.network()) {
            let digits: String = frame.iter().map(|byte| format!("{byte:02x}")).collect();
            let bytes = frame.len();
            said.push(format!("frame {number} sent, {bytes} bytes: {digits}"));
        }
        let frames = self.eth0().unread_frames();
        if frames > 0 {
            said.push(format!("recorded frames that never arrived: {frames}"));
        }
        let (unsent, unread) = self.uart0().left_over();
        if unsent > 0 {
            said.push(format!(
                "characters never sent, with the transmitter off: {unsent}"
            ));
        }
        if unread > 0 {
            said.push(never_read(unread));
        }
        let (serial, network) = (self.uart0().notes(), self.eth0().notes());
        if serial != Default::default() {
            said.push(format!("the serial port noted {serial:?}"));
        }
        if network != Default::default() {
            said.push(format!("the network chip noted {network:?}"));
        }
        said
    }
}

fn never_read(characters: usize) -> String {
    format!("characters of the serial input never read: {characters}")
}

impl Machine for Virtboard {
    fn ram_regions(&self) -> Vec<Region> {
        vec![virtboard::map::RAM0]
    }

    fn place(&mut self, addr: u64, part: &[u8]) -> bool {
        self.load_image(addr, part).is_ok()
    }

    fn read(&self, addr: u64, out: &mut [u8]) {
        self.read_ram(addr, out).expect("the RAM has it");
    }

    fn step(&mut self, hart: &mut ArchitecturalState, seen: &mut Vec<HartEvent>) -> Step {
        match self.run_observed(hart, 1, seen) {
            virtboard::Stop::Steps => Step::Went,
            virtboard::Stop::Asked(ask) => Step::Asked(ask),
            virtboard::Stop::Failed(error) => Step::Failed(error),
        }
    }

    /// `mtime` can reach any `mtimecmp`, and any `stimecmp`, by itself. Only the program can raise
    /// the software interrupt, and the serial port's pin is not connected.
    fn may_be_interrupted(&self, hart: &mut ArchitecturalState, _: bool) -> bool {
        // The board drives the levels again at its next step.
        hart.drive(Inputs {
            machine_software: self.clint0().software_pending(0),
            machine_timer: true,
            time: Some(self.clint0().mtime()),
            ..Inputs::default()
        });
        supervisor_timer_expired(hart)
    }

    fn said(&self) -> &[u8] {
        self.uart0().sent()
    }

    fn type_in(&mut self, characters: &[u8]) {
        Virtboard::type_in(self, characters);
    }

    fn take_input(&mut self) -> Vec<u8> {
        Virtboard::take_input(self)
    }

    fn restarted(self, serial_input: &[u8]) -> Self {
        Virtboard::new(serial_input)
    }

    fn state(&mut self, by: &mut Carrier<'_>) -> Result<(), Damaged> {
        self.carry(by)
    }

    fn under_way(&self, hart: &ArchitecturalState) -> Vec<String> {
        let steps = |due| due - self.clint0().mtime();
        a_timer(self.clint0(), hart, steps).into_iter().collect()
    }

    fn console(&mut self) -> &[u8] {
        Virtboard::console(self)
    }

    fn remarks(&mut self) -> Vec<String> {
        remarks_of(Some(self.uart0()), Some(self.clint0()), Some(self.test0()))
    }
}

/// What there is to say about the serial port, the timer block and the test device of a board that has them.
fn remarks_of(
    uart0: Option<&Line>,
    clint0: Option<&Clint>,
    test0: Option<&Finisher>,
) -> Vec<String> {
    let mut said = Vec::new();
    let (unread, notes) = uart0.map_or_else(Default::default, |line| (line.unread(), line.notes()));
    if unread > 0 {
        said.push(format!(
            "characters of the serial input that never arrived: {unread}"
        ));
    }
    if notes != Default::default() {
        said.push(format!("the serial port noted {notes:?}"));
    }
    for (count, what) in [
        (
            clint0.map_or(0, Clint::off_map),
            "the timer block's reserved offsets",
        ),
        (
            test0.map_or(0, Finisher::ignored),
            "the test device that mean nothing",
        ),
    ] {
        if count > 0 {
            said.push(format!("accesses to {what}: {count}"));
        }
    }
    said
}

impl Machine for Computer {
    fn ram_regions(&self) -> Vec<Region> {
        vec![computer::map::RAM0]
    }

    fn place(&mut self, addr: u64, part: &[u8]) -> bool {
        self.load_image(addr, part).is_ok()
    }

    fn read(&self, addr: u64, out: &mut [u8]) {
        self.read_ram(addr, out).expect("the RAM has it");
    }

    fn step(&mut self, hart: &mut ArchitecturalState, seen: &mut Vec<HartEvent>) -> Step {
        match self.run_observed(hart, 1, seen) {
            computer::Stop::Steps => Step::Went,
            computer::Stop::Asked(ask) => Step::Asked(ask),
            computer::Stop::Failed(error) => Step::Failed(error),
        }
    }

    /// As on the second board, and the interrupt controller may bring what the disk, the network card or
    /// the serial port has to say. Which of them the program listens to is not asked, so a program that
    /// waits for none may be thought to wait until all of them rest. A packet that has left and that the
    /// other end has not seen may still be answered.
    fn may_be_interrupted(&self, hart: &mut ArchitecturalState, outside: bool) -> bool {
        let now = self.inputs();
        let coming = outside || !self.rests() || !self.sent().is_empty();
        // The board drives the levels again at its next step.
        hart.drive(Inputs {
            machine_timer: true,
            machine_external: now.machine_external || coming,
            supervisor_external: now.supervisor_external || coming,
            ..now
        });
        supervisor_timer_expired(hart)
    }

    fn said(&self) -> &[u8] {
        self.base().uart0().sent()
    }

    fn type_in(&mut self, characters: &[u8]) {
        Computer::type_in(self, characters);
    }

    fn meet(&mut self, network: &mut Network, begins: bool) -> Result<(), String> {
        network.look(self, begins)
    }

    fn take_input(&mut self) -> Vec<u8> {
        Computer::take_input(self)
    }

    fn restarted(self, serial_input: &[u8]) -> Self {
        Computer::new(serial_input, self.into_parts().1)
    }

    fn into_disk(self) -> Option<VirtioBlk> {
        Some(self.into_parts().1)
    }

    fn state(&mut self, by: &mut Carrier<'_>) -> Result<(), Damaged> {
        self.carry(by)
    }

    fn under_way(&self, hart: &ArchitecturalState) -> Vec<String> {
        let mut begun = self.base().under_way(hart);
        if self.disk0().is_notified() {
            begun.push("a request to the disk".to_owned());
        }
        if self.net0().is_notified() {
            begun.push("a packet to send".to_owned());
        }
        // A recording is known to its end. Whoever sent this packet has done so by now.
        if let Some(steps) = self.packet_in().filter(|steps| *steps <= WIRE_TICKS) {
            begun.push(format!("a packet that arrives in {steps} steps"));
        }
        begun
    }

    fn console(&mut self) -> &[u8] {
        Computer::console(self)
    }

    fn remarks(&mut self) -> Vec<String> {
        let base = self.base();
        let mut said = remarks_of(Some(base.uart0()), Some(base.clint0()), Some(base.test0()));
        said.extend(remarks_of_masters(
            Some(self.plic0()),
            Some(self.disk0()),
            Some(self.net0()),
        ));
        said
    }
}

/// What there is to say about the interrupt controller, the disk and the network card of a board that has them.
fn remarks_of_masters(
    plic0: Option<&Plic>,
    disk0: Option<&VirtioBlk>,
    net0: Option<&VirtioNet>,
) -> Vec<String> {
    [
        (
            plic0.map_or(0, Plic::off_map),
            "the interrupt controller that reach no register",
        ),
        (
            disk0.map_or(0, VirtioBlk::forbidden),
            "the disk that a driver must not make",
        ),
        (
            net0.map_or(0, VirtioNet::forbidden),
            "the network card that a driver must not make",
        ),
    ]
    .into_iter()
    .filter(|(count, _)| *count > 0)
    .map(|(count, what)| format!("accesses to {what}: {count}"))
    .collect()
}

/// Whether `hart`, which has just stayed where it was, stays there for ever. A jump to itself may
/// have written the register it jumps through, so it is tried once more. The second jump writes
/// the same value again, so the pc and the two counters are all there is to put back. It reaches no
/// device, and the board's clock stands still for it.
fn stays_for_ever(board: &mut impl Machine, hart: &mut ArchitecturalState, outside: bool) -> bool {
    if board.may_be_interrupted(hart, outside) {
        return false;
    }
    if hart.hart_state().is_waiting() {
        return true;
    }
    let pc = hart.pc();
    let counters = [CSR_MCYCLE, CSR_MINSTRET].map(|counter| (counter, hart.csr_raw(counter)));
    let stayed = matches!(exec_rv64gc::step(hart, board), StepRv64gc::Executed) && hart.pc() == pc;
    hart.set_pc(pc);
    for (counter, value) in counters {
        hart.csr_write_raw(counter, value);
    }
    stayed
}

/// Why a program did not end well.
enum Halt {
    /// It asks for a reset, at this step.
    Reset(u64),
    /// It has not ended: this is where a snapshot is wanted.
    Snapshot,
    /// It has not ended, and its steps are spent.
    Spent(String),
    /// Anything else, in words.
    Failed(String),
}

/// What a request to the test device says of the program that made it.
fn asked(ask: Ask, step: u64) -> Result<String, Halt> {
    let failed = |how| Err(Halt::Failed(how));
    match ask {
        Ask::Pass(0) => Ok(format!("passed, as the program says, after {step} steps")),
        Ask::Pass(code) => failed(format!(
            "ended by the program with status {code}, after {step} steps"
        )),
        Ask::Fail(code) => failed(format!(
            "failed, as the program says, with code {code}, after {step} steps"
        )),
        Ask::Reset => Err(Halt::Reset(step)),
    }
}

/// The program's console text on its way to standard output, while the program still runs.
struct Console<W> {
    out: W,
    written: usize,
    failed: Option<std::io::Error>,
}

impl<W: Write> Console<W> {
    fn new(out: W) -> Self {
        Self {
            out,
            written: 0,
            failed: None,
        }
    }

    /// Write what `said`, the text so far, has gained. After a failure nothing more is written.
    fn show(&mut self, said: &[u8]) {
        if self.failed.is_some() || said.len() == self.written {
            return;
        }
        let shown = self.out.write_all(&said[self.written..]);
        self.failed = shown.and_then(|()| self.out.flush()).err();
        self.written = said.len();
    }
}

/// Who types on the serial port: a script, a person, both, or nobody.
struct Typist {
    script: Script,
    live: Option<Live>,
}

impl Typist {
    /// Whether anything may still be typed.
    fn may_type(&self) -> bool {
        self.live.is_some() || !self.script.is_done()
    }

    /// The keys that reach the board at `step`, or why the run ends there.
    fn look(&mut self, step: u64, said: &[u8]) -> Result<Vec<u8>, String> {
        let mut keys = self.script.look(step, said);
        if let Some(live) = &mut self.live {
            match live.look() {
                Look::Typed(more) => keys.extend(more),
                Look::Leave => return Err(format!("stopped after {step} steps: Ctrl-] was typed")),
            }
            live.write_down(step, &keys)
                .map_err(|why| format!("what was typed cannot be written down: {why}"))?;
        }
        Ok(keys)
    }
}

/// Who is outside the machine: at its serial port, and at the other end of its network.
struct Outside {
    typist: Typist,
    network: Network,
}

impl Outside {
    /// Whether anybody there may begin something, though the machine does nothing.
    fn may_begin(&self) -> bool {
        self.typist.may_type() || self.network.may_begin()
    }
}

/// How far a run has come.
#[derive(Debug, Default)]
struct Progress {
    /// The first step since the machine started last.
    first: u64,
    /// The steps taken. Those of an earlier start count too.
    taken: u64,
    /// How often the machine has started again.
    restarts: u64,
    /// The last trap since it started last.
    last: Option<Trap>,
    /// The first of the traps that the latest steps took without a break.
    chain: Option<Trap>,
}
carried!(Progress {
    first,
    taken,
    restarts,
    last,
    chain
});

impl Progress {
    /// The machine starts, and the next step is its first.
    fn starts(&mut self) {
        let Self {
            first,
            taken,
            restarts: _,
            last,
            chain,
        } = self;
        *first = *taken + 1;
        (*last, *chain) = (None, None);
    }
}

/// Run `hart` until its program ends, crashes, or has spent the budget of `request`: how it ended, or
/// why it did not. The console text goes to `console` as it comes, and `outside` types and answers. The
/// network is looked at when the board starts and each [`WIRE_TICKS`] after that, so that no answer comes
/// too late.
fn until_it_ends(
    board: &mut impl Machine,
    hart: &mut ArchitecturalState,
    progress: &mut Progress,
    request: &Request,
    outside: &mut Outside,
    shares: &mut Shares,
    console: &mut Console<impl Write>,
) -> Result<String, Halt> {
    let failed = |why| Err(Halt::Failed(why));
    let budget = request.steps;
    let snapshot = request.snapshot.as_ref().map(|(after, _)| *after);
    let goal = snapshot.map_or(budget, |after| after.min(budget));
    let Progress {
        first: first_step,
        taken,
        restarts: _,
        last,
        chain,
    } = progress;
    let first_step = *first_step;
    let mut events = Vec::new();
    for step in *taken + 1..=goal {
        if step % SHOW_EVERY == 0 {
            console.show(board.said());
            // Nobody reads on, as when the output is piped to `head`.
            if console.failed.is_some() {
                return failed(format!("stopped after {step} steps"));
            }
            match outside.typist.look(step, board.said()) {
                Ok(keys) => board.type_in(&keys),
                Err(why) => return failed(why),
            }
        }
        // A step is a tick, and the board's time is 0 before the first.
        if (step - first_step) % WIRE_TICKS == 0 {
            if let Err(why) = board.meet(&mut outside.network, step == first_step) {
                return failed(format!("stopped after {} steps: {why}", step - 1));
            }
        }
        let from_pc = hart.pc();
        if request.stop_at == Some(from_pc) {
            let taken = step - 1;
            return Ok(format!("stopped at {from_pc:#x}, after {taken} steps"));
        }
        shares.look(hart);
        match board.step(hart, &mut events) {
            Step::Went => {}
            Step::Asked(ask) => return asked(ask, step),
            Step::Failed(error) => return failed(format!("the model failed: {error:?}")),
            Step::Broke(why) => return failed(format!("the design failed: {why}")),
        }
        let quiet = events.is_empty();
        let before = chain.take();
        for event in events.drain(..) {
            shares.event(&event, hart);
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
            *last = Some(trap);
            let first = before.unwrap_or(trap);
            // A second trap in a row is at the first instruction of a handler. When it stays in
            // its mode it leads there again and changes nothing that matters, so the next will be
            // the same. After a first one that instruction may yet succeed: a trap changes the
            // mode that `mstatus.MPRV` selects.
            if before.is_some()
                && from == to
                && !board.may_be_interrupted(hart, outside.may_begin())
            {
                return failed(format!(
                    "crashed after {step} steps: {first}, and no handler runs at {handler:#x}"
                ));
            }
            *chain = Some(first);
        }
        if quiet && hart.pc() == from_pc && stays_for_ever(board, hart, outside.may_begin()) {
            return Ok(format!("ended after {step} steps"));
        }
    }
    *taken = goal;
    if snapshot == Some(goal) {
        return Err(Halt::Snapshot);
    }
    let trap = last.map_or_else(String::new, |trap| format!("; its last trap: {trap}"));
    Err(Halt::Spent(format!(
        "still running after {budget} steps{trap}"
    )))
}

/// Place what `image` loads in the board's RAM.
fn load<M: Machine>(board: &mut M, image: &elf::Image, bytes: &[u8]) -> Result<(), String> {
    let ram = board.ram_regions()[0];
    let mut placed: Vec<std::ops::Range<u64>> = Vec::new();
    // An empty segment has no bytes to lie anywhere.
    for segment in image.segments.iter().filter(|segment| segment.memsz > 0) {
        let part = &bytes[segment.offset..segment.offset + segment.filesz];
        let fits = ram.offset(segment.paddr, segment.memsz).is_some();
        if !fits || !board.place(segment.paddr, part) {
            return Err(format!(
                "{} bytes at {:#x} lie outside RAM, {:#x} to {:#x}",
                segment.memsz,
                segment.paddr,
                ram.base,
                ram.base + ram.size
            ));
        }
        let range = segment.paddr..segment.paddr + segment.memsz;
        if placed
            .iter()
            .any(|p| p.start < range.end && range.start < p.end)
        {
            return Err(format!("two of its parts overlap at {:#x}", range.start));
        }
        let held = segment.filesz as u64;
        board.clear(segment.paddr + held, segment.memsz - held);
        placed.push(range);
    }
    if !placed.iter().any(|part| part.contains(&image.entry)) {
        let entry = image.entry;
        return Err(format!("it starts at {entry:#x}, where it loads nothing"));
    }
    Ok(())
}

/// Run the program on the board that `new` makes, given what its wires will bring.
fn run<M: Machine>(
    request: &Request,
    new: impl FnOnce(&[u8], &[Vec<u8>], VirtioBlk) -> M,
) -> ExitCode {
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
    let script = match &request.serial_script {
        None => Script::default(),
        Some(path) => match std::fs::read_to_string(path) {
            Err(why) => return refused(path, &why),
            Ok(text) => match Script::read(&text) {
                Err(why) => return refused(path, &why),
                Ok(script) => script,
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
    // Without a file the disk has no sectors.
    let (file, disk) = match &request.disk {
        None => (None, VirtioBlk::new(Vec::new())),
        Some((path, read_only)) => match DiskFile::open(path, *read_only) {
            Err(why) => return refused(path, &why),
            Ok((file, disk)) => (Some((path, file)), disk),
        },
    };
    let ends = [
        &request.other_machine,
        &request.network_replay,
        &request.network_record,
    ];
    let [other, replay, record] = ends.map(Option::as_deref);
    let network = match Network::open(other, replay, record) {
        Err((what, why)) => return refused(&what, &why),
        Ok(network) => network,
    };
    let saved = match &request.resume {
        None => None,
        Some(path) => match Saved::read(path) {
            Err(why) => return refused(path, &why),
            Ok(saved) => Some((path, saved)),
        },
    };
    // What a snapshot has to say of the run, and must agree with to go on.
    let mut origin = Origin::default();
    if request.snapshot.is_some() || saved.is_some() {
        let given = file.as_ref().map(|(_, file)| (&disk, file.is_read_only()));
        origin = match Origin::new(&request.machine(), &bytes, given) {
            Err(why) => return refused("a snapshot", &why),
            Ok(origin) => origin,
        };
    }
    let start = |board: &mut M| ArchitecturalState::zeroed_at(board.start(image.entry));
    let mut shares = Shares::default();
    let mut progress = Progress::default();
    let mut shown = Console::new(std::io::stdout());
    let mut board = new(request.serial_input.as_bytes(), &recorded, disk);
    let mut hart = start(&mut board);
    let live = None;
    let typist = Typist { script, live };
    let mut outside = Outside { typist, network };
    if let Some((path, saved)) = saved {
        let next = std::mem::take(&mut outside.typist.script);
        let mut run = Run {
            hart: &mut hart,
            board: &mut board,
            progress: &mut progress,
            shares: &mut shares,
            outside: &mut outside,
        };
        origin = match saved.go_on(&origin, &mut run) {
            Err(why) => return refused(path, &why),
            Ok(origin) => origin,
        };
        if let Err(why) = goes_on(request, &progress, &mut outside.typist.script, next) {
            return refused(path, &why);
        }
        shown.written = board.said().len();
    } else {
        if let Err(why) = load(&mut board, &image, &bytes) {
            return refused(&request.program, &why);
        }
        progress.starts();
    }
    // Last, so that nothing is refused with the terminal prepared or an empty file left behind.
    if let Some(path) = &request.serial_live {
        match Live::open(path) {
            Err(why) => return refused(path, &why),
            Ok(live) => outside.typist.live = Some(live),
        }
    }
    let mut powered = false; // the disk still has its power when the command ends
    let mut spent = false;
    let end = loop {
        let mut end = until_it_ends(
            &mut board,
            &mut hart,
            &mut progress,
            request,
            &mut outside,
            &mut shares,
            &mut shown,
        );
        if let (Err(Halt::Snapshot), Some((after, path))) = (&end, &request.snapshot) {
            shown.show(board.said());
            if let Some(why) = shown.failed {
                return refused("standard output", &why);
            }
            let mut run = Run {
                hart: &mut hart,
                board: &mut board,
                progress: &mut progress,
                shares: &mut shares,
                outside: &mut outside,
            };
            if let Err(why) = snapshot::save(path, &origin, &mut run) {
                return refused(path, &why);
            }
            drop(outside.typist.live);
            let pc = hart.pc();
            let begun: String = board
                .under_way(&hart)
                .iter()
                .map(|what| format!("; {what}"))
                .collect();
            eprintln!(
                "board run: stopped after {after} steps, to go on from {path}; pc = {pc:#x}{begun}"
            );
            return ExitCode::SUCCESS;
        }
        // What left the board last, too.
        if let Err(why) = board.meet(&mut outside.network, false) {
            end = end.and(Err(Halt::Failed(why)));
        }
        let console = board.console();
        let unfinished = console.last().is_some_and(|&byte| byte != b'\n');
        shown.show(console);
        if let Some(why) = shown.failed {
            return refused("standard output", &why);
        }
        if unfinished {
            eprintln!(); // the report gets a line of its own on a terminal that shows both
        }
        match end {
            Ok(how) => break Ok(how),
            Err(Halt::Failed(why)) => break Err(why),
            Err(Halt::Spent(why)) => {
                spent = true;
                break Err(why);
            }
            Err(Halt::Snapshot) => unreachable!("it has been taken"),
            Err(Halt::Reset(step)) if progress.restarts >= request.restarts => {
                let why = "the program asks for a reset, and --restarts allows no other start";
                powered = true;
                break Err(format!("stopped after {step} steps: {why}"));
            }
            Err(Halt::Reset(step)) => {
                progress.restarts += 1;
                let restart = progress.restarts;
                eprintln!(
                    "board run: the program asks for a reset after {step} steps: restart {restart}"
                );
                let mut input = board.take_input();
                match outside.typist.look(step, board.said()) {
                    Ok(keys) => input.extend(keys),
                    Err(why) => break Err(why),
                }
                remarks(&mut board);
                outside.typist.script.starts_again();
                shares.starts_again();
                shown.written = 0;
                board = board.restarted(&input);
                hart = start(&mut board);
                if let Err(why) = load(&mut board, &image, &bytes) {
                    return refused(&request.program, &why);
                }
                progress.taken = step;
                progress.starts();
            }
        }
    };
    // The terminal is put back before the report.
    drop(outside.typist.live);
    if let Some(directory) = &request.save {
        if let Err(why) = save::save(directory, &hart, &board.ram()) {
            return refused(directory, &why);
        }
    }
    let mut code = report(&mut board, &hart, &end);
    if spent {
        code = ExitCode::from(SPENT);
    }
    if let Some(said) = shares.said() {
        eprintln!("{said}");
    }
    if let Some(left) = outside.typist.script.left() {
        eprintln!("{left}");
    }
    if let Some((after, _)) = &request.snapshot {
        eprintln!("no snapshot: the run ended first, not after {after} steps");
    }
    if file.is_none() && origin.has_a_file() {
        eprintln!("what the program wrote on the disk is not kept: the run began with --disk, and went on without it");
    }
    match outside.network.ends() {
        Ok(None) => {}
        Ok(Some(said)) => eprintln!("{said}"),
        Err(why) => {
            eprintln!("{why}");
            code = ExitCode::from(1);
        }
    }
    if let (Some((path, file)), Some(disk)) = (file, board.into_disk()) {
        let lost = if powered { 0 } else { disk.unflushed() };
        if lost > 0 {
            eprintln!(
                "sectors that the program wrote and never flushed, lost with the power: {lost}"
            );
        }
        let left = if powered {
            disk.contents()
        } else {
            disk.power_off()
        };
        if let Err(why) = file.keep(&left) {
            return refused(path, &why);
        }
    }
    code
}

/// Whether the run that `progress` comes from can go on as `request` says, with `next` to type when its own
/// `script` is done.
fn goes_on(
    request: &Request,
    progress: &Progress,
    script: &mut Script,
    next: Script,
) -> Result<(), String> {
    let taken = progress.taken;
    if taken >= request.steps {
        let steps = request.steps;
        return Err(format!(
            "it is after {taken} steps, and --steps allows {steps} in all"
        ));
    }
    if let Some((after, _)) = request
        .snapshot
        .as_ref()
        .filter(|(after, _)| *after <= taken)
    {
        return Err(format!(
            "it is after {taken} steps, and --snapshot-after wants to stop after {after}"
        ));
    }
    if request.serial_script.is_some() {
        script
            .goes_on_with(next)
            .map_err(|left| format!("{left}: --serial-script comes too early"))?;
    }
    Ok(())
}

/// The timer that expires next, the machine's or the supervisor's, if one is set.
fn a_timer(
    clint: &Clint,
    hart: &ArchitecturalState,
    steps_until: impl Fn(u64) -> u64,
) -> Option<String> {
    let now = clint.mtime();
    // One that has expired is not under way, and all ones is what a program writes for never.
    let due = [clint.mtimecmp(0), hart.csr_raw(CSR_STIMECMP)].into_iter();
    let next = due.filter(|due| *due > now && *due != u64::MAX).min()?;
    Some(format!(
        "a timer that expires in {} steps",
        steps_until(next)
    ))
}

/// What became of the run, on standard error.
fn report(
    board: &mut impl Machine,
    hart: &ArchitecturalState,
    end: &Result<String, String>,
) -> ExitCode {
    let (Ok(how) | Err(how)) = end;
    eprintln!(
        "board run: {how}; pc = {:#x}, x10 = {:#x}",
        hart.pc(),
        hart.read_x(10)
    );
    remarks(board);
    ExitCode::from(u8::from(end.is_err()))
}

fn remarks(board: &mut impl Machine) {
    for line in board.remarks() {
        eprintln!("{line}");
    }
}

fn probes(board: &str) -> ExitCode {
    let mut subjects = probe::SUBJECTS.iter();
    let Some(subject) = subjects.find(|subject| subject.board == board) else {
        return usage(&format!("board probe: {}", has_none(board, "probes")));
    };
    let mut failed = 0;
    for probe in subject.all() {
        match probe::run(subject, probe) {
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

    /// A user finds a board in the table of the project's book, or not at all. The command names the ones that it
    /// knows when it does not know one.
    #[test]
    fn the_book_lists_every_board_and_no_other() {
        let page = include_str!("../../../docs/book/src/using/first-steps.md");
        let rows = page.lines().filter_map(|row| row.strip_prefix("| `"));
        let listed: Vec<&str> = rows.map(|row| row.split('`').next().unwrap()).collect();
        let known = super::no_board("x").replace(" or ", ", ");
        assert_eq!(known, format!("no board x: {}", listed.join(", ")));
    }
}
