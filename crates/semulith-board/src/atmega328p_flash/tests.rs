//! The program memory against its dossier's expected steps, against its table of registers, and against a list of all
//! its words while random boot loaders run.
//!
//! The values of the expectation files were derived from the data sheet by hand. Only the stimulus, prose there, is
//! written here.
use super::*;
use crate::atmega328p_bus::tests::every_place;
use crate::atmega328p_bus::ALL;
use crate::expectations::{pins, steps};

const PAGE_FILE: &str =
    include_str!("../../../../profiles/atmega328p-flash-lab-v0/expectations/page.expected.sexp");
const WINDOW: &str =
    include_str!("../../../../profiles/atmega328p-flash-lab-v0/expectations/window.expected.sexp");
const IDENTITY: &str = include_str!(
    "../../../../profiles/atmega328p-flash-lab-v0/expectations/identity.expected.sexp"
);
const REGISTERS: &str = include_str!("../../../../profiles/atmega328p-flash-lab-v0/registers.sexp");

/// BOOTSZ is 3 in the first.
const BOOT_FUSES: Fuses = Fuses {
    low: 0x62,
    high: 0xDF,
    extended: 0xFD,
};

/// A chip, and the byte that its last LPM has read.
struct Rig {
    flash: Flash,
    byte: u8,
}

impl Rig {
    fn new(fuses: Fuses) -> Self {
        Self {
            flash: Flash::new(&[0x5A; 0x1000], fuses, 0xFF, 0),
            byte: 0,
        }
    }

    fn cycles(&mut self, count: u32) {
        (0..count).for_each(|_| self.flash.cycle());
    }

    fn store(&mut self, control: u8) {
        self.flash.write(SPMCSR, control, ALL).unwrap();
        self.cycles(1);
    }

    fn spm(&mut self, control: u8, value: u16) {
        self.store(control);
        self.flash.store(0x3F00, 0x0100, value);
        self.cycles(1);
    }

    fn lpm(&mut self, control: u8, z: u16) {
        self.store(control);
        self.byte = self.flash.load(0x3F00, z);
        self.cycles(3);
    }

    /// 4.5 milliseconds.
    fn wait(&mut self) {
        (0..36_000).for_each(|_| self.flash.tick());
    }
}

/// Replay `file`: each step does its own thing, and then everything that it names is looked at.
fn hold(file: &str, mut rig: Rig, stimulus: &[&dyn Fn(&mut Rig)]) {
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        act(&mut rig);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let found: u32 = match *name {
                "spmcsr" => rig.flash.read(SPMCSR).unwrap().into(),
                "word" => rig.flash.fetch(0x80).into(),
                "asks" => rig.flash.requests().into(),
                "byte" => rig.byte.into(),
                _ => panic!("{name}"),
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

#[test]
fn a_boot_loader_writes_a_page() {
    hold(
        PAGE_FILE,
        Rig::new(BOOT_FUSES),
        &[
            &|rig| rig.spm(0x03, 0),
            &|rig| rig.wait(),
            &|rig| rig.spm(0x11, 0),
            &|rig| rig.spm(0x01, 0x1234),
            &|rig| rig.spm(0x05, 0),
            &|rig| {
                rig.wait();
                rig.spm(0x11, 0);
            },
        ],
    );
}

#[test]
fn four_cycles_for_an_spm() {
    hold(
        WINDOW,
        Rig::new(BOOT_FUSES),
        &[
            &|rig| rig.store(0x81),
            &|rig| rig.cycles(3),
            &|rig| rig.cycles(1),
            &|rig| rig.store(0x87),
        ],
    );
}

#[test]
fn which_chip_is_this() {
    hold(
        IDENTITY,
        Rig::new(Fuses::SHIPPED),
        &[
            &|rig| rig.lpm(0x21, 0),
            &|rig| rig.lpm(0x21, 2),
            &|rig| rig.lpm(0x21, 4),
            &|rig| rig.lpm(0x09, 0),
            &|rig| rig.lpm(0x09, 3),
            &|rig| rig.lpm(0x09, 1),
        ],
    );
}

/// Numbers that look random, and are the same in each run.
struct Random(u32);

impl Random {
    fn below(&mut self, end: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 4) % end
    }

    fn word(&mut self) -> u16 {
        self.below(0x1_0000) as u16
    }

    fn one_of<const N: usize>(&mut self, all: [u16; N]) -> u16 {
        all[self.below(N as u32) as usize]
    }
}

/// What the data sheet says of a memory, kept as a list of words.
struct List {
    words: Vec<u16>,
    next: [Option<u16>; 64],
    boot: u16,
    lock: u8,
    is_blocked: bool,
    /// The command, its page, R0, and the ticks that are left.
    busy: Option<(u8, usize, u8, u32)>,
}

impl List {
    fn may(&self, word: u16, application: u8, boot: u8) -> bool {
        self.lock & if word < self.boot { application } else { boot } != 0
    }

    /// SPM in time.
    fn spm(&mut self, control: u8, from: u16, z: u16, value: u16) {
        if control == 0x11 {
            self.next = [None; 64];
        }
        if from < self.boot {
            return;
        }
        let word = z % 0x8000 / 2;
        let is_allowed = self.may(word, 4, 16);
        match control {
            0x01 => {
                self.next[usize::from(word) % 64].get_or_insert(value);
                self.is_blocked = false;
            }
            0x11 => self.is_blocked = false,
            0x09 => self.busy = Some((control, 0, value as u8, 36_000)),
            0x03 | 0x05 if is_allowed => {
                self.busy = Some((control, usize::from(word) / 64, 0, 36_000));
                self.is_blocked |= word < 0x3800;
            }
            _ => {}
        }
    }

    fn pass(&mut self, ticks: u32) {
        let Some((control, page, bits, left)) = self.busy else {
            return;
        };
        if ticks < left {
            self.busy = Some((control, page, bits, left - ticks));
            return;
        }
        self.busy = None;
        let words = &mut self.words[page * 64..page * 64 + 64];
        match control {
            0x03 => words.fill(0xFFFF),
            0x05 => {
                for (word, next) in words
                    .iter_mut()
                    .zip(std::mem::replace(&mut self.next, [None; 64]))
                {
                    *word &= next.unwrap_or(0xFFFF);
                }
            }
            _ => self.lock &= bits | 0xC0,
        }
    }

    fn fetch(&self, word: u16) -> u16 {
        if self.is_blocked && word < 0x3800 {
            0xFFFF
        } else {
            self.words[usize::from(word)]
        }
    }

    fn lpm(&self, from: u16, z: u16) -> u8 {
        let word = z % 0x8000 / 2;
        let is_other = (from < self.boot) != (word < self.boot);
        if is_other && !self.may(word, 8, 32) {
            return 0xFF;
        }
        (self.fetch(word) >> (8 * (z % 2))) as u8
    }
}

/// Random commands, times, addresses, sections and lock bits.
#[test]
fn a_memory_and_a_list() {
    let mut random = Random(0xB007_10AD);
    let mut seen = [0; 8];
    for run in 0..24 {
        let size = random.below(4);
        let lock = 0xC3 | (random.one_of([0xF, 0xF, 0xF, 0xE, 0xD, 0xB, 0x7]) as u8) << 2;
        let program: Vec<u8> = (0..random.below(0x8001))
            .map(|_| random.below(256) as u8)
            .collect();
        let fuses = Fuses {
            low: 0xFF,
            high: 0xD8 | (size as u8) << 1,
            extended: 0xFD,
        };
        let mut flash = Flash::new(&program, fuses, lock, 0x80);
        let mut bytes = program;
        bytes.resize(0x8000, 0xFF);
        let mut list = List {
            words: bytes
                .chunks(2)
                .map(|pair| u16::from(pair[0]) + u16::from(pair[1]) * 256)
                .collect(),
            next: [None; 64],
            boot: [0x3800, 0x3C00, 0x3E00, 0x3F00][size as usize],
            lock,
            is_blocked: false,
            busy: None,
        };
        assert_eq!((flash.boot(), flash.start()), (list.boot, list.boot));
        for round in 0..600 {
            // Few pages, so that one command meets what another one has left.
            let page = random.one_of([
                0, 1, 0x5F, 0xDF, 0xE0, 0xEF, 0xF0, 0xF7, 0xF8, 0xFB, 0xFC, 0xFF,
            ]);
            let z = page * 0x80
                + random.below(4) as u16 * 0x2A
                + random.below(2) as u16
                + random.one_of([0, 0x8000]);
            let from = random.one_of([
                0,
                list.boot - 1,
                list.boot,
                list.boot,
                list.boot,
                0x3FFF,
                0x3FFF,
            ]);
            match random.below(10) {
                0..=5 => {
                    let is_last = round > 500 && random.below(20) == 0;
                    let control = if is_last {
                        0x09
                    } else {
                        random.one_of([1, 1, 1, 3, 5, 5, 0x11, 0x07, 0x00]) as u8
                    };
                    let (wait, value) = (random.below(6), random.word());
                    flash.write(SPMCSR, control, ALL).unwrap();
                    (0..=wait).for_each(|_| flash.cycle());
                    flash.store(from, z, value);
                    if list.busy.is_none() {
                        if wait < 4 {
                            list.spm(control, from, z, value);
                        } else if control == 0x11 {
                            list.next = [None; 64];
                        }
                        seen[usize::from(wait < 4) + 2 * usize::from(list.busy.is_some())] += 1;
                    }
                    (0..5).for_each(|_| flash.cycle());
                }
                6..=7 => {
                    let ticks = random.below(60_000);
                    (0..ticks).for_each(|_| flash.tick());
                    list.pass(ticks);
                    seen[4 + usize::from(list.busy.is_some())] += 1;
                }
                _ => {
                    assert_eq!(
                        flash.load(from, z),
                        list.lpm(from, z),
                        "run {run}, round {round}: LPM of {z:#x} at {from:#x}"
                    );
                    seen[6 + usize::from(list.is_blocked)] += 1;
                }
            }
            let word = z % 0x8000 / 2;
            assert_eq!(
                flash.fetch(word),
                list.fetch(word),
                "run {run}, round {round}: the word {word:#x}"
            );
            let command = list.busy.map_or(0, |busy| busy.0) | u8::from(list.is_blocked) << 6;
            assert_eq!(
                flash.read(SPMCSR),
                Some(command),
                "run {run}, round {round}"
            );
            assert_eq!(
                flash.is_halting(),
                list.busy.is_some_and(|busy| busy.0 != 9 && busy.1 >= 224)
            );
        }
        assert_eq!(
            (flash.words(), flash.lock()),
            (&list.words[..], list.lock),
            "run {run}"
        );
    }
    assert!(
        seen.iter()
            .enumerate()
            .all(|(index, count)| *count > 100 || index == 2),
        "{seen:?}"
    );
}

/// What the program does not fill reads as ones, and a program of an odd length has its last byte.
#[test]
fn a_program_that_is_shorter_than_the_memory() {
    let flash = Flash::new(&[1, 2, 3], Fuses::SHIPPED, 0xFF, 0);
    assert_eq!(flash.words()[..3], [0x0201, 0xFF03, 0xFFFF]);
    assert!(flash.words()[2..].iter().all(|word| *word == 0xFFFF));
}

#[test]
#[should_panic(expected = "program.len()")]
fn a_program_that_is_longer_than_the_memory() {
    let _ = Flash::new(&[0; SIZE + 1], Fuses::SHIPPED, 0xFF, 0);
}

/// A reset forgets a store that has not landed.
#[test]
fn a_reset_before_a_store_lands() {
    let mut rig = Rig::new(BOOT_FUSES);
    rig.flash.write(SPMCSR, 0x80, ALL).unwrap();
    rig.flash.reset();
    rig.cycles(2);
    assert_eq!(rig.flash.read(SPMCSR), Some(0));
}

#[test]
fn every_register_is_where_the_table_says() {
    every_place(REGISTERS, || Flash::new(&[], Fuses::SHIPPED, 0xFF, 0));
}
