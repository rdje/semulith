//! The flash interface against its dossier's expected reads, against its table of registers, against the model of a
//! flash memory, and against a second account of its rules.
//!
//! The values come from the expectation files, which were derived from the data sheet by hand. Only the stimulus,
//! prose there, is written here.
use super::*;
use crate::expectations::{pins, steps};
use crate::flash::{Flash, Notes, Part, SIZE};
use crate::rp2040_bus::tests::{every_place, single_bits_of_each};
use semulith_core::env::AccessWidth::W;

const DIRECT_FILE: &str =
    include_str!("../../../../profiles/rp2350-qmi-lab-v0/expectations/direct.expected.sexp");
const WINDOW_FILE: &str =
    include_str!("../../../../profiles/rp2350-qmi-lab-v0/expectations/window.expected.sexp");
const PANES_FILE: &str =
    include_str!("../../../../profiles/rp2350-qmi-lab-v0/expectations/panes.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/rp2350-qmi-lab-v0/registers.sexp");

const M0_RFMT: u64 = M0_TIMING + 4;
const M0_RCMD: u64 = M0_TIMING + 8;
const M0_WFMT: u64 = M0_TIMING + 0xC;
const M0_WCMD: u64 = M0_TIMING + 0x10;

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

fn load(qmi: &mut Qmi, offset: u64) -> u32 {
    qmi.load(offset, W).unwrap() as u32
}

fn store(qmi: &mut Qmi, offset: u64, data: u32) {
    qmi.store(offset, W, data.into()).unwrap();
}

fn stores(qmi: &mut Qmi, list: &[(u64, u32)]) {
    list.iter().for_each(|(at, data)| store(qmi, *at, *data));
}

/// A flash memory with the bytes 0, 1, 2 and so on, but four others at 0x100. After a read with the suffix A0h the next
/// one has no command.
fn memory() -> Flash {
    let mut flash = Flash::of(Part {
        size: SIZE,
        goes_on: true,
        has_second_status: true,
    });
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

type Answer = Option<Result<(u64, u64), Refusal>>;
type Act<'a> = &'a dyn Fn(&mut Qmi, &mut Board) -> Answer;

/// Replay `file`: each step does its own thing, and then everything that it names is looked at.
fn hold(file: &str, stimulus: &[Act<'_>]) {
    let mut qmi = Qmi::default();
    let mut board = Board {
        flash: memory(),
        is_selected: false,
    };
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        let answer = act(&mut qmi, &mut board);
        qmi.advance(0, &mut board);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let number = match *name {
                "selected" => Some(board.is_selected.into()),
                "cycles" => Some(answer.unwrap().unwrap().1),
                "refused" => Some(answer.unwrap().is_err().into()),
                _ => None,
            };
            if let Some(number) = number {
                assert_eq!(value.parse(), Ok(number), "step {}: {name}", index + 1);
                continue;
            }
            let found = match *name {
                "word" => answer.unwrap().unwrap().0 as u32,
                _ => load(&mut qmi, at(name)),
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

/// Four bytes at `address`.
fn reads(qmi: &mut Qmi, board: &mut Board, address: u32) -> Answer {
    Some(qmi.fetch(address, 4, true, board))
}

#[test]
fn a_program_asks_for_the_status() {
    let passes = |cycles: u64, pieces: &'static [(u64, u32)]| {
        move |qmi: &mut Qmi, board: &mut Board| {
            stores(qmi, pieces);
            qmi.advance(cycles, board);
            None
        }
    };
    hold(
        DIRECT_FILE,
        &[
            &|_, _| None,
            &passes(0, &[(DIRECT_CSR, 0x0180_0041)]),
            &|qmi, _| {
                store(qmi, DIRECT_TX, 0x10_0006);
                None
            },
            &passes(48, &[]),
            &passes(3, &[]),
            &passes(99, &[(DIRECT_TX, 0x10_0005), (DIRECT_TX, 0)]),
            &|_, _| None,
        ],
    );
}

#[test]
fn the_window_of_the_memory() {
    hold(
        WINDOW_FILE,
        &[
            &|qmi, board| reads(qmi, board, 0x100),
            &|qmi, board| reads(qmi, board, 0x104),
            &|qmi, board| {
                qmi.advance(66, board);
                None
            },
            &|qmi, board| {
                stores(
                    qmi,
                    &[(M0_TIMING, 4), (M0_RFMT, 0x4_92A8), (M0_RCMD, 0xA0EB)],
                );
                reads(qmi, board, 0x100)
            },
            &|qmi, board| {
                store(qmi, M0_RFMT, 0x4_82A8);
                Some(qmi.fetch(0x102, 2, true, board))
            },
            &|qmi, _| {
                store(qmi, M0_RFMT, 0x1004_92A8);
                None
            },
        ],
    );
}

#[test]
fn the_panes_of_a_window() {
    hold(
        PANES_FILE,
        &[
            &|qmi, board| {
                store(qmi, ATRANS0, 0x400_0FFF);
                reads(qmi, board, 0x1100)
            },
            &|qmi, board| {
                store(qmi, ATRANS0 + 4, 0x1_0000);
                reads(qmi, board, 0x40_0100)
            },
            &|qmi, board| reads(qmi, board, 0x40_1000),
            &|qmi, board| Some(qmi.fetch(0x100, 4, false, board)),
            &|qmi, board| {
                store(qmi, DIRECT_CSR, 1);
                reads(qmi, board, 0x40_0100)
            },
        ],
    );
}

/// Each read command of the memory, once through the window and once by hand.
#[test]
fn a_flash_memory_is_read_in_six_ways() {
    // the command, the codes for the lines of address and data, and the clocks of the pause
    for (command, address, data, pause) in [
        (0x03, 0, 0, 0),
        (0x0B, 0, 0, 8),
        (0x3B, 0, 1, 8),
        (0x6B, 0, 2, 8),
        (0xBB, 1, 1, 4),
        (0xEB, 2, 2, 6),
    ] {
        let mut flash = memory();
        let mut qmi = Qmi::new();
        // the pause has the lines of the address, and begins with 8 bits that say how the next read begins
        let bits = pause << address;
        let (suffix, bits) = if address > 0 {
            (2 << 14, bits - 8)
        } else {
            (0, bits)
        };
        let shape = PREFIX
            | suffix
            | (bits / 4) << 16
            | data << 8
            | address << 6
            | address << 4
            | address << 2;
        stores(
            &mut qmi,
            &[
                (M0_TIMING, 1),
                (M0_RFMT, shape),
                (M0_RCMD, 0xFF00 | command),
            ],
        );
        let (word, cycles) = qmi.fetch(0x100, 8, true, &mut flash).unwrap();
        assert_eq!(
            word, 0x0706_0504_4433_2211,
            "{command:#x} through the window"
        );
        assert_eq!(
            cycles,
            u64::from(8 + (24 >> address) + pause + (64 >> data)),
            "{command:#x}"
        );
        // by hand
        store(&mut qmi, DIRECT_CSR, EN | 1 << AUTO | 1 << CLKDIV);
        let sends = NOPUSH | OE;
        let mut pieces = vec![sends | command];
        pieces.extend([0, 1, 0].map(|byte| sends | address << 16 | byte));
        pieces.extend((0..(pause << address) / 8).map(|_| sends | address << 16 | 0xFF));
        pieces.extend([data << 16 | DWIDTH; 2]);
        let mut heard = Vec::new();
        for piece in pieces {
            while load(&mut qmi, DIRECT_CSR) & TXFULL != 0 {
                qmi.advance(1, &mut flash);
            }
            store(&mut qmi, DIRECT_TX, piece);
        }
        while load(&mut qmi, DIRECT_CSR) & (BUSY | RXEMPTY) != RXEMPTY {
            qmi.advance(1, &mut flash);
            if load(&mut qmi, DIRECT_CSR) & RXEMPTY == 0 {
                heard.push(load(&mut qmi, DIRECT_RX));
            }
        }
        assert_eq!(heard, [0x2211, 0x4433], "{command:#x} by hand");
        assert_eq!(
            (flash.notes().unknown, flash.notes().out_of_form),
            (0, 0),
            "{command:#x}"
        );
    }
}

/// A sector is erased by hand, a page is written through the window, and both are read back.
#[test]
fn a_flash_memory_is_written() {
    let mut flash = memory();
    let mut qmi = Qmi::new();
    let sends = |qmi: &mut Qmi, flash: &mut Flash, bytes: &[u32]| {
        store(qmi, DIRECT_CSR, EN | 1 << AUTO | 2 << CLKDIV);
        for byte in bytes {
            store(qmi, DIRECT_TX, *byte);
            qmi.advance(16, flash);
        }
        qmi.advance(1, flash);
        assert_eq!(load(qmi, DIRECT_CSR) & BUSY, 0);
        let answers: Vec<u32> = bytes.iter().map(|_| load(qmi, DIRECT_RX)).collect();
        store(qmi, DIRECT_CSR, 0);
        answers
    };
    sends(&mut qmi, &mut flash, &[0x06]);
    sends(&mut qmi, &mut flash, &[0x20, 0, 0, 0]);
    assert_eq!(
        sends(&mut qmi, &mut flash, &[0x05, 0])[1],
        3,
        "it is busy, and writing is enabled"
    );
    (0..45_001).for_each(|_| flash.passes(1_000_000));
    assert_eq!(sends(&mut qmi, &mut flash, &[0x05, 0])[1], 0, "it is ready");
    sends(&mut qmi, &mut flash, &[0x06]);
    // the command of the reset is the one that writes a page; two accesses make one transfer
    assert_eq!(qmi.put(0x200, &[0xCA, 0xFE], true, &mut flash), Ok(48 * 4));
    assert_eq!(qmi.put(0x202, &[0xBA, 0xBE], true, &mut flash), Ok(16 * 4));
    qmi.advance(66, &mut flash);
    (0..401).for_each(|_| flash.passes(1_000_000));
    assert_eq!(
        qmi.fetch(0x200, 8, true, &mut flash).map(|(word, _)| word),
        Ok(0xFFFF_FFFF_BEBA_FECA)
    );
    assert_eq!(flash.notes(), Notes::default());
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

    fn of<T: Copy>(&mut self, list: &[T]) -> T {
        list[self.below(list.len() as u32) as usize]
    }
}

/// What happens on the lines: a level of the select pins, or a bit on so many lines, with its level if it is driven.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Line {
    Select(u32),
    Bit(u32, Option<bool>),
}

/// Lines that write everything down, and answer with a byte that follows from the place.
#[derive(Default)]
struct Paper {
    lines: Vec<Line>,
    bits: usize,
}

/// The bit that comes in at a place of the paper.
const fn says(place: usize) -> bool {
    (place as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 63 != 0
}

impl Wires for Paper {
    fn select(&mut self, levels: u32) {
        self.lines.push(Line::Select(levels));
    }

    fn transfer(&mut self, frame: Frame) -> u8 {
        assert_eq!(frame.mode, 0);
        let mut answer = 0;
        for bit in 0..frame.bits {
            self.lines.push(Line::Bit(
                frame.lanes,
                frame.sent.map(|sent| sent >> (7 - bit) & 1 != 0),
            ));
            answer |= u8::from(says(self.bits)) << (7 - bit);
            self.bits += 1;
        }
        answer
    }
}

/// The rules of the windows told another way, with a clock that never stands still: when did a pin go low, and until
/// when does it stay so?
struct Told {
    now: u64,
    lines: Vec<Line>,
    bits: usize,
    /// The window, whether it is a write, the next address, when the pin went low, and when it rises.
    open: Option<(u32, bool, u32, u64, u64)>,
}

impl Told {
    fn passes(&mut self, cycles: u64) {
        self.now += cycles;
        if self.open.is_some_and(|(.., end)| self.now >= end) {
            self.closes();
        }
    }

    fn closes(&mut self) {
        if self.open.take().is_some() {
            self.lines.push(Line::Select(3));
        }
    }

    /// Bits on the lines that a code names, and the clocks that they take.
    fn part(&mut self, code: u32, bits: &[Option<bool>]) -> u64 {
        let lanes = [1, 2, 4, 4][(code & 3) as usize];
        self.lines
            .extend(bits.iter().map(|bit| Line::Bit(lanes, *bit)));
        self.bits += bits.len();
        (bits.len() as u64).div_ceil(lanes.into())
    }

    /// The highest bit first.
    fn number(word: u32, count: u32) -> Vec<Option<bool>> {
        (0..count)
            .rev()
            .map(|bit| Some(word >> bit & 1 != 0))
            .collect()
    }

    /// An access at `at` in the memory `window`: of so many bytes, or with these. `how` has its registers: the time,
    /// the shape and the command.
    fn access(
        &mut self,
        window: u32,
        at: u32,
        read: u32,
        write: Option<&[u8]>,
        how: [u32; 3],
    ) -> (u64, u64) {
        let [time, shape, command] = how;
        let clock = if time & 0xFF == 0 {
            256
        } else {
            u64::from(time & 0xFF)
        };
        let field = |low: u32, bits: u32| shape >> low & ((1 << bits) - 1);
        let slow = 1 + u64::from(field(28, 1));
        let is_write = write.is_some();
        let mut clocks = 0;
        let goes_on = matches!(self.open, Some((w, way, next, ..)) if (w, way, next) == (window, is_write, at));
        let since = match self.open {
            Some((.., since, _)) if goes_on => since,
            _ => {
                self.closes();
                self.lines.push(Line::Select(3 ^ (1 << window)));
                if field(12, 1) == 1 {
                    clocks += slow * self.part(field(0, 2), &Self::number(command & 0xFF, 8));
                }
                clocks += self.part(field(2, 2), &Self::number(at, 24));
                if field(14, 2) != 0 {
                    clocks += self.part(field(4, 2), &Self::number(command >> 8, 8));
                }
                let level = if field(6, 2) == 0 { Some(false) } else { None };
                clocks += slow * self.part(field(6, 2), &vec![level; 4 * field(16, 3) as usize]);
                self.now
            }
        };
        let mut word = 0;
        let count = write.map_or(read, |data| data.len() as u32);
        for byte in 0..count {
            let sent = write.map_or(vec![None; 8], |data| {
                Self::number(data[byte as usize].into(), 8)
            });
            let first = self.bits;
            clocks += self.part(field(8, 2), &sent);
            let heard = (0..8).fold(0, |high, bit| high << 1 | u64::from(says(first + bit)));
            word |= if is_write { 0 } else { heard << (8 * byte) };
        }
        self.now += clocks * clock;
        let next = at + count;
        let page = [1 << 30, 256, 1024, 4096][(time >> 28 & 3) as usize];
        let is_page = time >> 28 & 3 != 0 && next.is_multiple_of(page);
        let most = u64::from(time >> 17 & 63) * 64;
        let limit = if most == 0 { u64::MAX } else { since + most };
        let waits = u64::from(time >> 30) * 64;
        self.open = Some((window, is_write, next, since, 0));
        if waits == 0 || is_page || self.now >= limit {
            self.closes();
        } else {
            let end = (self.now + waits + clock.div_ceil(2)).min(limit);
            self.open = Some((window, is_write, next, since, end));
        }
        (word, clocks * clock)
    }
}

/// A hundred and twenty thousand steps with both windows.
#[test]
fn random_accesses_beside_a_second_account() {
    let mut dice = Dice(0x51A5_4E57_0B5E_55ED);
    let (mut went_on, mut refused) = (0, 0);
    for round in 0..1_200 {
        let mut qmi = Qmi::new();
        let mut paper = Paper::default();
        let mut told = Told {
            now: 0,
            lines: Vec::new(),
            bits: 0,
            open: None,
        };
        let mut registers = [[0x4000_0004, 0x1000, 0xA003, 0x1000, 0xA002]; 2];
        let mut panes: [(u32, u32); 8] =
            std::array::from_fn(|pane| ((pane as u32 % 4) << 10, 0x400));
        let mut place = 0;
        for step in 0..100 {
            let what = format!("round {round}, step {step}");
            match dice.below(12) {
                0 => {
                    let window = dice.below(2) as usize;
                    let time = dice.below(4) << 30
                        | dice.below(4) << 28
                        | dice.of(&[0, 0, 1, 2, 5, 9, 63]) << 17
                        | dice.of(&[0, 1, 2, 3, 4, 7, 255]);
                    // the bits that do nothing here
                    let more = dice.below(1 << 13) << 12 & 0x0381_F000 | dice.below(8) << 8;
                    store(&mut qmi, M0_TIMING + 20 * window as u64, time | more);
                    registers[window][0] = time;
                }
                1 => {
                    let (window, which) = (dice.below(2) as usize, dice.of(&[1, 3]));
                    let shape = dice.below(u32::MAX) & 0x1007_D3FF;
                    let command = dice.below(1 << 16);
                    let at = M0_TIMING + 20 * window as u64 + 4 * which as u64;
                    stores(&mut qmi, &[(at, shape), (at + 4, command)]);
                    (registers[window][which], registers[window][which + 1]) = (shape, command);
                }
                2 => {
                    let pane = dice.below(8) as usize;
                    let (base, size) = (
                        dice.below(0x1000),
                        dice.of(&[0, 1, 2, 0x3FF, 0x400, 0x400, 0x401, 0x7FF]),
                    );
                    store(&mut qmi, ATRANS0 + 4 * pane as u64, size << 16 | base);
                    panes[pane] = (base, size);
                }
                3 | 4 => {
                    let cycles = dice.of(&[0, 1, 2, 62, 63, 64, 65, 66, 67, 128, 130, 200, 320]);
                    qmi.advance(cycles, &mut paper);
                    told.passes(cycles);
                }
                _ => {
                    if dice.below(4) == 0 {
                        place = dice.below(1 << 25);
                    } else if dice.below(4) == 0 {
                        // near a border of a page or a pane
                        place = (place & !0xFF_F000 | dice.below(4) << 22 | 0xFF0)
                            .wrapping_sub(dice.below(3) << 12)
                            % (1 << 25);
                    }
                    let is_translated = dice.below(6) != 0;
                    let bytes = dice.of(&[1, 2, 4, 8]);
                    place &= !(bytes - 1);
                    let data: Vec<u8> = (0..bytes).map(|_| dice.below(256) as u8).collect();
                    let write = (dice.below(4) == 0).then_some(&data[..]);
                    let window = place >> 24;
                    let (base, size) = panes[(place >> 22) as usize];
                    let sector = place >> 12 & 0x3FF;
                    let answer = match write {
                        Some(data) => qmi
                            .put(place, data, is_translated, &mut paper)
                            .map(|cycles| (0, cycles)),
                        None => qmi.fetch(place, bytes, is_translated, &mut paper),
                    };
                    let is_there = !is_translated || sector < size;
                    if is_there {
                        let at = if is_translated {
                            (base * 4096 + place % (1 << 22)) % (1 << 24)
                        } else {
                            place % (1 << 24)
                        };
                        let [time, rfmt, rcmd, wfmt, wcmd] = registers[window as usize];
                        let how = if write.is_some() {
                            [time, wfmt, wcmd]
                        } else {
                            [time, rfmt, rcmd]
                        };
                        let before = told.lines.len();
                        let wanted = told.access(window, at, bytes, write, how);
                        went_on += u32::from(!matches!(told.lines[before], Line::Select(_)));
                        assert_eq!(answer, Ok(wanted), "{what}");
                    } else {
                        refused += 1;
                        assert_eq!(answer, Err(Refusal::Unmapped), "{what}");
                    }
                    place = (place + bytes) % (1 << 25);
                }
            }
            assert_eq!(paper.lines, told.lines, "{what}");
            paper.lines.clear();
            told.lines.clear();
        }
    }
    assert!(
        went_on > 5_000 && refused > 5_000,
        "{went_on} went on, {refused} were refused"
    );
}

/// The direct mode told another way: cycle by cycle, one bit of the line after another.
#[derive(Default)]
struct ByHand {
    on: bool,
    held: u32,
    follows: u32,
    divider: u32,
    waiting: Vec<u32>,
    heard: Vec<u32>,
    /// The piece that is out, the byte of it, and the cycles until this byte ends.
    out: Option<(u32, u32, u32)>,
    answer: u32,
    rest: u32,
    lines: Vec<Line>,
    bits: usize,
    levels: u32,
}

impl ByHand {
    fn period(&self) -> u32 {
        if self.divider == 0 {
            256
        } else {
            self.divider
        }
    }

    fn is_busy(&self) -> bool {
        self.out.is_some() || self.rest > 0 || self.on && !self.waiting.is_empty()
    }

    fn pins(&mut self) {
        let low = self.held | if self.is_busy() { self.follows } else { 0 };
        if self.levels != 3 - low {
            self.levels = 3 - low;
            self.lines.push(Line::Select(self.levels));
        }
    }

    fn byte(&mut self, piece: u32, byte: u32) {
        let lanes = [1, 2, 4, 4][(piece >> 16 & 3) as usize];
        let is_driven = lanes == 1 || piece >> 19 & 1 == 1;
        for bit in (0..8).rev() {
            let level = piece >> (8 * byte + bit) & 1 == 1;
            self.lines
                .push(Line::Bit(lanes, is_driven.then_some(level)));
            self.answer |= u32::from(says(self.bits)) << (8 * byte + bit);
            self.bits += 1;
        }
        self.out = Some((piece, byte, 8 / lanes * self.period()));
    }

    /// Everything that happens at one moment.
    fn moment(&mut self) {
        if let Some((piece, byte, 0)) = self.out {
            if byte == 0 && piece >> 18 & 1 == 1 {
                self.byte(piece, 1);
            } else {
                self.out = None;
                self.rest = self.period().div_ceil(2);
                if piece >> 20 & 1 == 0 {
                    self.heard.push(self.answer);
                }
            }
        }
        if self.out.is_none() && self.on && !self.waiting.is_empty() && self.heard.len() < 4 {
            let piece = self.waiting.remove(0);
            (self.answer, self.rest) = (0, 0);
            self.byte(piece, 0);
        }
    }

    fn passes(&mut self, cycles: u64) {
        self.pins();
        self.moment();
        for _ in 0..cycles {
            match &mut self.out {
                Some((.., left)) => *left -= 1,
                None => self.rest = self.rest.saturating_sub(1),
            }
            self.moment();
        }
        self.pins();
    }

    fn status(&self) -> u32 {
        let flag = |is_set: bool, bit: u32| u32::from(is_set) << bit;
        let (tx, rx) = (self.waiting.len() as u32, self.heard.len() as u32);
        flag(self.on, 0)
            | flag(self.is_busy(), 1)
            | self.held << 2
            | self.follows << 6
            | flag(tx == 4, 10)
            | flag(tx == 0, 11)
            | tx << 12
            | flag(rx == 0, 16)
            | flag(rx == 4, 17)
            | rx << 18
            | self.divider << 22
    }
}

/// Two hundred thousand steps in the direct mode.
#[test]
fn random_pieces_beside_a_second_account() {
    let mut dice = Dice(0xD1EC_7A0D_E5EE_D001);
    for round in 0..1_000 {
        let mut qmi = Qmi::new();
        let mut paper = Paper::default();
        let mut told = ByHand {
            divider: 6,
            levels: 3,
            ..ByHand::default()
        };
        for step in 0..200 {
            let what = format!("round {round}, step {step}");
            match dice.below(10) {
                0 => {
                    (told.on, told.held) = (dice.below(5) > 0, dice.of(&[0, 0, 0, 1, 2, 3]));
                    (told.follows, told.divider) =
                        (dice.below(4), dice.of(&[0, 1, 1, 2, 3, 4, 5, 6, 255]));
                    let delay = dice.below(4) << 30;
                    let bits = u32::from(told.on)
                        | told.held << 2
                        | told.follows << 6
                        | told.divider << 22;
                    store(&mut qmi, DIRECT_CSR, bits | delay);
                    let found = load(&mut qmi, DIRECT_CSR) >> 30;
                    assert_eq!(found, delay >> 30, "{what}");
                    store(&mut qmi, DIRECT_CSR, bits);
                }
                1..=4 => {
                    let piece = dice.below(1 << 21);
                    store(&mut qmi, DIRECT_TX, piece);
                    if told.waiting.len() < 4 {
                        told.waiting.push(piece);
                    }
                }
                5 | 6 => {
                    let wanted = if told.heard.is_empty() {
                        0
                    } else {
                        told.heard.remove(0)
                    };
                    assert_eq!(load(&mut qmi, DIRECT_RX), wanted, "{what}");
                }
                _ => {
                    let cycles = dice.of(&[0, 1, 2, 3, 7, 8, 9, 16, 33, 100, 1_000]);
                    qmi.advance(cycles, &mut paper);
                    told.passes(cycles);
                }
            }
            assert_eq!(load(&mut qmi, DIRECT_CSR), told.status(), "{what}");
            assert_eq!(paper.lines, told.lines, "{what}");
            paper.lines.clear();
            told.lines.clear();
        }
    }
}

/// After a reset only the pins and the count are left, which no register shows.
#[test]
fn a_reset_clears_everything() {
    let mut qmi = Qmi::new();
    let mut board = Board {
        flash: memory(),
        is_selected: false,
    };
    store(&mut qmi, 0x800, 1);
    stores(
        &mut qmi,
        &[
            (M0_WFMT, 0),
            (M0_WCMD, 0),
            (ATRANS0 + 28, 0),
            (DIRECT_CSR, 0x0100_0045),
        ],
    );
    stores(&mut qmi, &[(DIRECT_TX, 1), (DIRECT_TX, 2), (DIRECT_TX, 3)]);
    qmi.advance(33, &mut board);
    qmi.reset();
    assert_eq!(qmi.off_map(), 1);
    assert_eq!(
        qmi,
        Qmi {
            off_map: 1,
            levels: 2,
            ..Qmi::new()
        }
    );
    qmi.advance(0, &mut board);
    assert!(!board.is_selected);
    assert_eq!(
        qmi,
        Qmi {
            off_map: 1,
            ..Qmi::new()
        }
    );
}

#[test]
fn single_bits_of_every_register() {
    let mut list = Vec::new();
    for window in [M0_TIMING, M1_TIMING] {
        let masks = [0xF3FF_F7FF, 0x1007_D3FF, 0xFFFF, 0x1007_D3FF, 0xFFFF];
        list.extend(
            masks
                .iter()
                .enumerate()
                .map(|(n, mask)| (window + 4 * n as u64, *mask)),
        );
    }
    list.extend((0..8).map(|pane| (ATRANS0 + 4 * pane, 0x07FF_0FFF)));
    single_bits_of_each(Qmi::new, &list);
}

#[test]
fn the_registers_are_where_the_table_has_them() {
    every_place(REGISTERS, Qmi::new);
}
