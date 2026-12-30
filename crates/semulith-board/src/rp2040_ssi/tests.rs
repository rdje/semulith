//! The interface of the flash memory against its dossier's expected reads, against its table of registers, against
//! the model of a flash memory on its lines, and against a second account of its rules.
//!
//! The values come from the expectation files, which were derived from the data sheet by hand. Only the stimulus,
//! prose there, is written here.
use super::*;
use crate::expectations::{pins, steps};
use crate::flash::Flash;
use crate::rp2040_bus::tests::{every_place, single_bits_of_each};
use semulith_core::env::AccessWidth::W;

const COMMAND: &str =
    include_str!("../../../../profiles/rp2040-ssi-lab-v0/expectations/command.expected.sexp");
const WINDOW: &str =
    include_str!("../../../../profiles/rp2040-ssi-lab-v0/expectations/window.expected.sexp");
const CAUSES_FILE: &str =
    include_str!("../../../../profiles/rp2040-ssi-lab-v0/expectations/causes.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/rp2040-ssi-lab-v0/registers.sexp");

/// What came over the lines, bit by bit, and the answers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lines {
    /// For each bit how many lines there were, and its level if the block gave one.
    pub bits: Vec<(u32, Option<bool>)>,
    /// What came back, a bit for each of those.
    pub answers: Vec<bool>,
    /// The levels of the select pin, and how many bits had passed then.
    pub selects: Vec<(bool, usize)>,
    /// The mode of each piece, once if they are the same.
    pub modes: Vec<u32>,
    /// What the far end says next. When it is empty, it says ones.
    pub says: VecDeque<bool>,
}

impl Lines {
    /// A far end that says `bytes`, the highest bit of each first.
    pub fn saying(bytes: &[u8]) -> Self {
        let bits = |byte: &u8| {
            (0..8)
                .rev()
                .map(|bit| byte >> bit & 1 != 0)
                .collect::<Vec<_>>()
        };
        Self {
            says: bytes.iter().flat_map(bits).collect(),
            ..Self::default()
        }
    }

    /// The number that `bits` make, the first one highest. `None` if the block let the lines go in one of them.
    pub fn number(bits: &[(u32, Option<bool>)]) -> Option<u64> {
        let mut levels = bits.iter().map(|(_, level)| *level);
        levels.try_fold(0, |high, level| Some(high << 1 | u64::from(level?)))
    }
}

impl Wires for Lines {
    fn select(&mut self, levels: u32) {
        self.selects.push((levels & 1 != 0, self.bits.len()));
    }

    fn transfer(&mut self, frame: Frame) -> u8 {
        assert!(
            (1..=8).contains(&frame.bits),
            "a piece has {} bits",
            frame.bits
        );
        if self.modes.last() != Some(&frame.mode) {
            self.modes.push(frame.mode);
        }
        let mut answer = 0;
        for bit in 0..frame.bits {
            let level = frame.sent.map(|sent| sent >> (7 - bit) & 1 != 0);
            self.bits.push((frame.lanes, level));
            let says = self.says.pop_front().unwrap_or(true);
            self.answers.push(says);
            answer |= u8::from(says) << (7 - bit);
        }
        if let Some(sent) = frame.sent {
            assert_eq!(
                u32::from(sent) & ((1 << (8 - frame.bits)) - 1),
                0,
                "bits that are not sent"
            );
        }
        answer
    }
}

fn at(name: &str) -> u64 {
    let row = REGISTERS
        .lines()
        .find(|row| row.contains(&format!("(id \"{name}\")")));
    let digits = row
        .unwrap()
        .split_once("(at 0x")
        .unwrap()
        .1
        .split_once(')')
        .unwrap()
        .0;
    u64::from_str_radix(digits, 16).unwrap()
}

fn load(ssi: &mut Ssi, offset: u64) -> u32 {
    ssi.load(offset, W).unwrap() as u32
}

fn store(ssi: &mut Ssi, offset: u64, data: u32) {
    ssi.store(offset, W, data.into()).unwrap();
}

/// The bits of `CTRLR0` for frames of `size` bits over `1 << fast` lines in the transfer mode `mode`.
pub const fn controls(size: u32, fast: u32, mode: u32) -> u32 {
    fast << 21 | (size - 1) << 16 | mode << 8
}

/// Those of `SPI_CTRLR0`: the command, the clocks of the pause, the codes of the instruction and of the lines, and the
/// bits of the address.
pub const fn shape(command: u32, pause: u32, instruction: u32, address: u32, lanes: u32) -> u32 {
    command << 24 | pause << 11 | instruction << 8 | (address / 4) << 2 | lanes
}

/// A block that is on, with a clock of 2 cycles.
fn started(controls: u32, count: u32, shape: u32) -> Ssi {
    let mut ssi = Ssi::new();
    for (at, data) in [
        (CTRLR0, controls),
        (CTRLR1, count),
        (SPI_CTRLR0, shape),
        (BAUDR, 2),
        (SER, 1),
        (SSIENR, 1),
    ] {
        store(&mut ssi, at, data);
    }
    ssi
}

/// Let it work until nothing is under way, and count the clocks. A transfer that never ends is an error.
fn finish(ssi: &mut Ssi, wires: &mut dyn Wires) -> u32 {
    let clocks = (0..200_000).find(|_| {
        ssi.advance(2, wires);
        load(ssi, SR) & BUSY == 0
    });
    clocks.expect("the transfer does not end")
}

/// A flash memory with the bytes 0, 1, 2 and so on, but four others at 0x100.
fn memory() -> Flash {
    let mut flash = Flash::new();
    let bytes: Vec<u8> = (0..0x1000_u32).map(|at| at as u8).collect();
    assert!(flash.put(0, &bytes));
    assert!(flash.put(0x100, &[0x11, 0x22, 0x33, 0x44]));
    flash
}

/// The memory, and the last level of its select pin.
struct Board {
    flash: Flash,
    is_selected: bool,
}

impl Wires for Board {
    fn select(&mut self, levels: u32) {
        self.is_selected = levels & 1 == 0;
        self.flash.select(levels);
    }

    fn transfer(&mut self, frame: Frame) -> u8 {
        self.flash.transfer(frame)
    }
}

type Act<'a> = &'a dyn Fn(&mut Ssi, &mut Board) -> Option<(u32, u64)>;

/// Replay `file`: each step does its own thing, and then everything that it names is looked at.
fn hold(file: &str, stimulus: &[Act<'_>]) {
    let mut ssi = Ssi::default();
    let mut board = Board {
        flash: memory(),
        is_selected: false,
    };
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        let fetched = act(&mut ssi, &mut board);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let number = match *name {
                "selected" => Some(board.is_selected.into()),
                "interrupt" => Some(ssi.is_requested().into()),
                // the divider is 2, and one clock is the block's own
                "clocks" => Some(fetched.unwrap().1 / 2 - 1),
                _ => None,
            };
            if let Some(number) = number {
                assert_eq!(value.parse(), Ok(number), "step {}: {name}", index + 1);
                continue;
            }
            let found = match *name {
                "word" => fetched.unwrap().0,
                _ => load(&mut ssi, at(name)),
            };
            let (mask, bits) = pins(value);
            assert_eq!(
                found & mask,
                bits,
                "step {}: {name} is {found:#x}",
                index + 1
            );
        }
    }
}

fn stores(ssi: &mut Ssi, list: &[(u64, u32)]) -> Option<(u32, u64)> {
    list.iter().for_each(|(at, data)| store(ssi, *at, *data));
    None
}

#[test]
fn a_command_that_reads() {
    let passes = |cycles: u64| {
        move |ssi: &mut Ssi, board: &mut Board| {
            ssi.advance(cycles, board);
            None
        }
    };
    hold(
        COMMAND,
        &[
            &|_, _| None,
            &|ssi, _| {
                stores(
                    ssi,
                    &[
                        (CTRLR0, 0x7_0300),
                        (CTRLR1, 3),
                        (BAUDR, 4),
                        (SER, 1),
                        (SSIENR, 1),
                    ],
                )
            },
            &|ssi, _| stores(ssi, &[(DR0, 3), (DR0, 0), (DR0, 1), (DR0, 0)]),
            &passes(4),
            &passes(128),
            &passes(128),
            &|_, _| None,
        ],
    );
}

#[test]
fn the_window_of_the_memory() {
    hold(
        WINDOW,
        &[
            &|ssi, board| {
                stores(
                    ssi,
                    &[
                        (CTRLR0, 0x1F_0300),
                        (BAUDR, 2),
                        (SPI_CTRLR0, 0x0300_0218),
                        (SER, 1),
                        (SSIENR, 1),
                    ],
                );
                ssi.fetch(0x1000_0100, board)
            },
            &|ssi, board| {
                stores(
                    ssi,
                    &[
                        (SSIENR, 0),
                        (CTRLR0, 0x5F_0300),
                        (SPI_CTRLR0, 0xEB00_3219),
                        (SSIENR, 1),
                    ],
                );
                ssi.fetch(0x1000_0100, board)
            },
        ],
    );
}

#[test]
fn queues_at_their_ends() {
    let reads = |at: u64| {
        move |ssi: &mut Ssi, _: &mut Board| {
            load(ssi, at);
            None
        }
    };
    hold(
        CAUSES_FILE,
        &[
            &|ssi, _| stores(ssi, &[(BAUDR, 2), (SSIENR, 1), (IMR, 0x3F)]),
            &|ssi, _| stores(ssi, &[(DR0, 1); 16]),
            &|ssi, _| stores(ssi, &[(DR0, 1)]),
            &|_, _| None,
            &reads(TXOICR),
            &reads(ICR),
            &|ssi, _| stores(ssi, &[(SSIENR, 0)]),
        ],
    );
}

/// Each read command of the memory, once with words in the queue and once through the window.
#[test]
fn a_flash_memory_is_read_in_six_ways() {
    // the command, the lines of address and data, and the clocks of the pause
    for (command, address, data, pause) in [
        (0x03, 1, 1, 0),
        (0x0B, 1, 1, 8),
        (0x3B, 1, 2, 8),
        (0x6B, 1, 4, 8),
        (0xBB, 2, 2, 4),
        (0xEB, 4, 4, 6),
    ] {
        let fast = [0, 0, 1, 1, 2][data];
        let lanes = u32::from(address > 1);
        let how = shape(command, pause, 2, 24, lanes);
        let mut flash = memory();
        // the block has no pause with one line, so a program sends a byte more
        let window = started(controls(32, fast, 3), 0, how);
        if data > 1 || pause == 0 {
            let fetched = window.clone().fetch(0x1300_0100, &mut flash);
            assert_eq!(
                fetched.unwrap().0,
                0x4433_2211,
                "{command:#x} through the window"
            );
        }
        let mut ssi = started(controls(8, fast, 3), 3, how);
        let header = [command, 0, 1, 0, 0];
        let words = if data == 1 && pause == 8 { 5 } else { 4 };
        header[..words]
            .iter()
            .for_each(|word| store(&mut ssi, DR0, *word));
        finish(&mut ssi, &mut flash);
        let bytes: Vec<u32> = (0..4).map(|_| load(&mut ssi, DR0)).collect();
        assert_eq!(bytes, [0x11, 0x22, 0x33, 0x44], "{command:#x} with words");
        assert_eq!(
            (flash.notes().unknown, flash.notes().out_of_form),
            (0, 0),
            "{command:#x}"
        );
    }
}

/// A sector is erased and a page is written, as the boot ROM does it, and read back through the window.
#[test]
fn a_flash_memory_is_written() {
    let mut flash = memory();
    let mut ssi = started(controls(8, 0, 0), 0, 0);
    let mut sends = |flash: &mut Flash, bytes: &[u32]| {
        bytes.iter().for_each(|byte| store(&mut ssi, DR0, *byte));
        finish(&mut ssi, flash);
        let answers: Vec<u32> = bytes.iter().map(|_| load(&mut ssi, DR0)).collect();
        answers
    };
    sends(&mut flash, &[0x06]);
    sends(&mut flash, &[0x20, 0, 0, 0]);
    assert_eq!(
        sends(&mut flash, &[0x05, 0])[1],
        3,
        "it is busy, and writing is enabled"
    );
    (0..45_001).for_each(|_| flash.passes(1_000_000));
    assert_eq!(sends(&mut flash, &[0x05, 0])[1], 0, "it is ready");
    sends(&mut flash, &[0x06]);
    sends(&mut flash, &[0x02, 0, 2, 0, 0xCA, 0xFE, 0xBA, 0xBE]);
    (0..401).for_each(|_| flash.passes(1_000_000));
    let mut window = started(controls(32, 2, 3), 0, shape(0xEB, 6, 2, 24, 1));
    let words = [0x200, 0x204].map(|at| window.fetch(at, &mut flash).unwrap().0);
    assert_eq!(words, [0xBEBA_FECA, 0xFFFF_FFFF]);
    assert_eq!(flash.notes(), crate::flash::Notes::default());
}

/// A generator of numbers that look random, always the same ones.
struct Dice(u64);

impl Dice {
    fn below(&mut self, end: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 20) % u64::from(end)) as u32
    }
}

/// What one transfer puts on the lines, told as the data sheet tells it: a list of parts, each with its lines, its bits,
/// and whether its answer is kept.
struct Told {
    parts: Vec<(u32, Vec<Option<bool>>, bool)>,
}

/// The lowest `count` bits of `word`, the highest one first.
fn bits_of(word: u64, count: u32) -> Vec<Option<bool>> {
    (0..count)
        .rev()
        .map(|bit| Some(word >> bit & 1 != 0))
        .collect()
}

/// The transfer that `words` make. All of them are in the queue when it begins.
fn told(size: u32, lines: u32, mode: u32, frames: u32, how: [u32; 4], words: &[u32]) -> Told {
    let [pause, instruction, address, lanes] = how;
    let mut words = words.iter().copied();
    let mut parts = Vec::new();
    let receives = |parts: &mut Vec<_>, level: Option<bool>| {
        parts.extend((0..frames).map(|_| (lines, vec![level; size as usize], true)));
    };
    if lines == 1 {
        match mode {
            0 | 1 => parts.extend(words.map(|word| (1, bits_of(word.into(), size), mode == 0))),
            2 => receives(&mut parts, Some(false)),
            _ => {
                parts.extend(words.map(|word| (1, bits_of(word.into(), size), false)));
                receives(&mut parts, Some(false));
            }
        }
        return Told { parts };
    }
    let first = if lanes > 1 { lines } else { 1 };
    let second = if lanes > 0 { lines } else { 1 };
    if instruction > 0 {
        parts.push((
            first,
            bits_of(words.next().unwrap().into(), instruction),
            false,
        ));
    }
    if address > 0 {
        let count = address.div_ceil(size) as usize;
        let all: Vec<_> = words
            .by_ref()
            .take(count)
            .flat_map(|word| bits_of(word.into(), size))
            .collect();
        let mut bits = vec![Some(false); (address as usize).saturating_sub(all.len())];
        bits.extend(&all[all.len().saturating_sub(address as usize)..]);
        parts.push((second, bits, false));
    }
    if mode < 2 {
        parts.extend(words.map(|word| (lines, bits_of(word.into(), size), false)));
    } else {
        if pause > 0 {
            parts.push((lines, vec![None; (pause * lines) as usize], false));
        }
        receives(&mut parts, None);
    }
    Told { parts }
}

/// Twenty thousand transfers of every kind: what goes over the lines, how long it takes, and what the queues hold.
#[test]
fn random_transfers_beside_a_second_account() {
    let mut dice = Dice(0x9E37_79B9_7F4A_7C15);
    let mut kinds = [0; 12];
    for round in 0..20_000 {
        let size = 4 + dice.below(29);
        let fast = dice.below(3);
        let lines = 1 << fast;
        let mode = dice.below(4);
        let frames = 1 + dice.below(20);
        let instruction = dice.below(4);
        let how = [
            dice.below(9),
            [0, 4, 8, 16][instruction as usize],
            4 * dice.below(16),
            dice.below(3),
        ];
        let [pause, _, address, lanes] = how;
        let header = u32::from(instruction > 0) + address.div_ceil(size);
        let is_command = mode > 1 && lines > 1;
        // a transfer that only receives takes its words from the queue; another word would begin the next one
        let more = if is_command || mode == 2 {
            0
        } else {
            dice.below(17 - header.min(16))
        };
        let least = if lines == 1 { 1 } else { header.max(1) };
        let count = if lines == 1 {
            more.clamp(1, 16)
        } else {
            (header + more).max(least)
        };
        if count > 16 {
            continue;
        }
        let words: Vec<u32> = (0..count).map(|_| dice.below(u32::MAX)).collect();
        let mut ssi = started(
            controls(size, fast, mode),
            frames - 1,
            shape(0, pause, instruction, address, lanes),
        );
        let says: Vec<u8> = (0..200).map(|_| dice.below(256) as u8).collect();
        let mut wires = Lines::saying(&says);
        words.iter().for_each(|word| store(&mut ssi, DR0, *word));
        let clocks = finish(&mut ssi, &mut wires);
        let is_dummy = is_command && header == 0;
        let Told { parts } = told(
            size,
            lines,
            mode,
            frames,
            how,
            if is_dummy { &[] } else { &words },
        );
        let bits: Vec<_> = parts
            .iter()
            .flat_map(|(lanes, bits, _)| bits.iter().map(|bit| (*lanes, *bit)))
            .collect();
        let what = format!("round {round}: {size} bits, {lines} lines, mode {mode}, {frames} frames, {how:?}, {words:x?}");
        assert_eq!(wires.bits, bits, "{what}");
        let all: u32 = parts
            .iter()
            .map(|(lanes, bits, _)| (bits.len() as u32).div_ceil(*lanes))
            .sum();
        assert_eq!(clocks, all, "{what}");
        assert_eq!(wires.selects, [(false, 0), (true, bits.len())], "{what}");
        let mut place = 0;
        let mut kept = Vec::new();
        for (_, bits, is_kept) in &parts {
            let answer = &wires.answers[place..place + bits.len()];
            place += bits.len();
            if *is_kept {
                kept.push(
                    answer
                        .iter()
                        .fold(0_u32, |high, bit| high << 1 | u32::from(*bit)),
                );
            }
        }
        assert_eq!(load(&mut ssi, TXFLR), 0, "{what}");
        assert_eq!(
            load(&mut ssi, RISR) >> 3 & 1,
            u32::from(kept.len() > 16),
            "{what}"
        );
        kept.truncate(16);
        assert_eq!(load(&mut ssi, RXFLR) as usize, kept.len(), "{what}");
        let taken: Vec<u32> = kept.iter().map(|_| load(&mut ssi, DR0)).collect();
        assert_eq!(taken, kept, "{what}");
        kinds[(mode * 3 + fast) as usize] += 1;
    }
    assert!(kinds.iter().all(|count| *count > 500), "{kinds:?}");
}

/// The same for the window: the command before the address, behind it, or none.
#[test]
fn random_fetches_beside_a_second_account() {
    let mut dice = Dice(0xD1B5_4A32_D192_ED03);
    for round in 0..5_000 {
        let fast = dice.below(3);
        let lines = 1 << fast;
        let [command, pause, lanes, at] = [256, 32, 3, u32::MAX].map(|end| dice.below(end));
        let length = 4 * (1 + dice.below(15));
        let (instruction, mode) = (dice.below(4), dice.below(4));
        let mut ssi = started(
            controls(32, fast, mode),
            7,
            shape(command, pause, instruction, length, lanes),
        );
        let says: Vec<u8> = (0..60).map(|_| dice.below(256) as u8).collect();
        let mut wires = Lines::saying(&says);
        let (word, cycles) = ssi.fetch(at, &mut wires).unwrap();
        let [first, second] = [[1, 1], [1, lines], [lines, lines]][lanes as usize];
        let mut parts = Vec::new();
        let place = u64::from(at & 0xFF_FFFF);
        let count = [0, 4, 8, 16][instruction as usize];
        parts.push((first, bits_of(command.into(), count)));
        let address = if count == 0 {
            place * 256 + u64::from(command)
        } else {
            place
        };
        parts.push((second, bits_of(address, length)));
        parts.push((lines, vec![None; (pause * lines) as usize]));
        parts.push((lines, vec![None; 32]));
        let bits: Vec<_> = parts
            .iter()
            .flat_map(|(lanes, bits)| bits.iter().map(|bit| (*lanes, *bit)))
            .collect();
        assert_eq!(wires.bits, bits, "round {round}");
        assert_eq!(
            wires.selects,
            [(false, 0), (true, bits.len())],
            "round {round}"
        );
        let clocks: u32 = parts
            .iter()
            .map(|(lanes, bits)| (bits.len() as u32).div_ceil(*lanes))
            .sum();
        assert_eq!(cycles, 2 * (u64::from(clocks) + 1), "round {round}");
        let answer = &wires.answers[bits.len() - 32..];
        let bytes = [0, 1, 2, 3].map(|byte| {
            let bits = &answer[8 * byte..8 * byte + 8];
            bits.iter()
                .fold(0_u8, |high, bit| high << 1 | u8::from(*bit))
        });
        assert_eq!(word, u32::from_le_bytes(bytes), "round {round}");
        assert_eq!(
            (load(&mut ssi, RXFLR), load(&mut ssi, SR)),
            (0, 6),
            "a fetch leaves the queues"
        );
    }
}

/// Cycles one at a time and many at once make the same.
#[test]
fn many_cycles_at_once() {
    let mut dice = Dice(0x2545_F491_4F6C_DD1D);
    let mut one = started(controls(8, 0, 0), 0, 0);
    store(&mut one, SSIENR, 0);
    store(&mut one, BAUDR, 6);
    store(&mut one, SSIENR, 1);
    let mut other = one.clone();
    let (mut lines, mut others) = (Lines::default(), Lines::default());
    for _ in 0..8_000 {
        match dice.below(4) {
            0 => {
                let word = dice.below(256);
                store(&mut one, DR0, word);
                store(&mut other, DR0, word);
            }
            1 => assert_eq!(load(&mut one, DR0), load(&mut other, DR0)),
            _ => {
                let cycles = dice.below(120);
                (0..cycles).for_each(|_| one.advance(1, &mut lines));
                other.advance(cycles.into(), &mut others);
            }
        }
        assert_eq!(one, other);
        assert_eq!(lines, others);
    }
    assert!(lines.bits.len() > 10_000);
}

/// A transfer that is cut leaves a memory that listens to the next one.
#[test]
fn a_transfer_that_is_cut() {
    let mut flash = memory();
    let mut ssi = started(controls(8, 0, 3), 0, 0);
    store(&mut ssi, DR0, 3);
    ssi.advance(6, &mut flash);
    store(&mut ssi, SSIENR, 0);
    assert_eq!(load(&mut ssi, SR), 6);
    // at once a fetch, without a cycle between
    store(&mut ssi, CTRLR0, controls(32, 0, 3));
    store(&mut ssi, SPI_CTRLR0, shape(3, 0, 2, 24, 0));
    store(&mut ssi, SSIENR, 1);
    assert_eq!(ssi.fetch(0x100, &mut flash).unwrap().0, 0x4433_2211);
    let mut lines = Lines::default();
    let mut other = started(controls(32, 0, 3), 0, shape(3, 0, 2, 24, 0));
    store(&mut other, DR0, 3);
    other.advance(6, &mut lines);
    store(&mut other, SSIENR, 0);
    store(&mut other, SSIENR, 1);
    other.fetch(0, &mut lines);
    let changes = [(false, 0), (true, 0), (false, 0), (true, 64)];
    assert_eq!(lines.selects, changes, "the fetch is a transfer of its own");
    let mut wires = Lines::default();
    store(&mut ssi, DR0, 3);
    ssi.advance(6, &mut wires);
    ssi.reset();
    ssi.advance(1, &mut wires);
    ssi.advance(1, &mut wires);
    assert_eq!(
        wires.selects,
        [(false, 0), (true, 0)],
        "a reset lets the memory go, once"
    );
}

/// What the block has counted outlives a reset.
#[test]
fn a_reset_leaves_the_notes() {
    let mut ssi = Ssi::new();
    store(&mut ssi, DR0, 1);
    store(&mut ssi, 0xFC, 1);
    store(&mut ssi, SSIENR, 1);
    store(&mut ssi, BAUDR, 2);
    let mut wanted = Ssi::new();
    wanted.notes = Notes {
        locked: 1,
        lost: 1,
        formats: 0,
    };
    wanted.off_map = 1;
    ssi.reset();
    assert_eq!(ssi, wanted);
    assert_eq!((ssi.notes(), ssi.off_map()), (wanted.notes, 1));
}

/// A mask hides a cause from the interrupt and from `ISR`, and a block that is off asks for nothing.
#[test]
fn what_is_asked_for() {
    let mut ssi = started(controls(8, 0, 0), 0, 0);
    store(&mut ssi, IMR, 0);
    assert_eq!(
        (
            load(&mut ssi, RISR),
            load(&mut ssi, ISR),
            ssi.is_requested()
        ),
        (TXE, 0, false)
    );
    store(&mut ssi, IMR, RXF);
    assert_eq!((load(&mut ssi, ISR), ssi.is_requested()), (0, false));
    store(&mut ssi, IMR, TXE);
    assert_eq!((load(&mut ssi, ISR), ssi.is_requested()), (TXE, true));
    store(&mut ssi, DMACR, 3);
    store(&mut ssi, DMARDLR, 0);
    assert!(ssi.requests().receive_burst && ssi.requests().transmit_burst);
    store(&mut ssi, SSIENR, 0);
    assert_eq!(ssi.requests(), Requests::default());
}

/// Only bit 0 of `SSIENR` turns the block on, and a block that is on keeps its queues when it is turned on again. One
/// that was off begins its first clock anew.
#[test]
fn the_switch() {
    let mut lines = Lines::default();
    let mut ssi = started(controls(8, 0, 0), 0, 0);
    for data in [0, 0xFFFF_FFFE] {
        store(&mut ssi, SSIENR, data);
        assert_eq!(load(&mut ssi, SSIENR), 0);
    }
    store(&mut ssi, BAUDR, 4);
    store(&mut ssi, SSIENR, 1);
    ssi.advance(3, &mut lines);
    store(&mut ssi, SSIENR, 0);
    store(&mut ssi, SSIENR, 1);
    store(&mut ssi, DR0, 0x55);
    store(&mut ssi, SSIENR, 1);
    assert_eq!(load(&mut ssi, TXFLR), 1);
    ssi.advance(3, &mut lines);
    assert_eq!(load(&mut ssi, SR) & BUSY, 0);
    ssi.advance(1, &mut lines);
    assert_eq!(load(&mut ssi, SR) & BUSY, BUSY);
}

/// `SER` decides for a fetch too whether the memory hears it.
#[test]
fn a_fetch_from_no_memory() {
    let mut lines = Lines::default();
    let mut ssi = started(controls(32, 0, 3), 0, shape(3, 0, 2, 24, 0));
    store(&mut ssi, SER, 0);
    assert_eq!(
        ssi.fetch(0x100, &mut lines).map(|(word, _)| word),
        Some(u32::MAX)
    );
    assert!(
        lines.selects.iter().all(|(level, _)| *level),
        "{:?}",
        lines.selects
    );
    store(&mut ssi, SER, 1);
    ssi.fetch(0x100, &mut lines).unwrap();
    assert_eq!(lines.selects.iter().filter(|(level, _)| !level).count(), 1);
}

/// A transfer over four lines waits for every word of its address, and is one piece for the memory, whatever `SSTE`
/// says.
#[test]
fn an_address_in_two_words() {
    let mut lines = Lines::default();
    let mut ssi = started(1 << 24 | controls(16, 2, 1), 0, shape(0, 0, 2, 24, 0));
    for (word, is_enough) in [(0x32, false), (0x12, false), (0x3456, true)] {
        store(&mut ssi, DR0, word);
        ssi.advance(2, &mut lines);
        assert_eq!(load(&mut ssi, SR) & BUSY != 0, is_enough, "{word:#x}");
    }
    store(&mut ssi, DR0, 0xABCD);
    store(&mut ssi, DR0, 0xEF01);
    finish(&mut ssi, &mut lines);
    assert_eq!(Lines::number(&lines.bits), Some(0x3212_3456_ABCD_EF01));
    assert_eq!(lines.selects, [(false, 0), (true, 64)]);
}

/// The choice for `SRL`, which is bit 11: what is sent comes back, and lines that nobody drives read ones.
#[test]
fn a_loop() {
    for (controls, given, wanted) in [
        (controls(8, 0, 0), 0xA5, 0xA5),
        (controls(8, 1, 2), 0x03, 0xFF),
    ] {
        let mut lines = Lines::saying(&[0x5A; 8]);
        let mut ssi = started(1 << 11 | controls, 0, shape(0, 0, 2, 0, 0));
        store(&mut ssi, DR0, given);
        finish(&mut ssi, &mut lines);
        assert_eq!((load(&mut ssi, RXFLR), load(&mut ssi, DR0)), (1, wanted));
    }
}

#[test]
fn single_bits_of_every_register() {
    let registers = [
        (CTRLR0, 0x017F_FFFF),
        (CTRLR1, 0xFFFF),
        (SSIENR, 1),
        (MWCR, 7),
        (SER, 1),
        (BAUDR, 0xFFFF),
        (TXFTLR, 0xFF),
        (RXFTLR, 0xFF),
        (IMR, 0x3F),
        (DMACR, 3),
        (DMATDLR, 0xFF),
        (DMARDLR, 0xFF),
        (RX_SAMPLE_DLY, 0xFF),
        (SPI_CTRLR0, 0xFF07_FB3F),
        (TXD_DRIVE_EDGE, 0xFF),
    ];
    single_bits_of_each(Ssi::new, &registers);
}

#[test]
fn the_registers_are_where_the_table_has_them() {
    every_place(REGISTERS, Ssi::new);
}
