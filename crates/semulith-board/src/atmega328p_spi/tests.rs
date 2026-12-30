//! The SPI port against its dossier's expected steps, against its table of registers, against an observer that knows
//! only Figures 19-3 and 19-4, and against another port of the same kind.
//!
//! The values of the expectation files were derived from the data sheet by hand. Only the stimulus, prose there, is
//! written here.
use super::*;
use crate::atmega328p_bus::tests::every_place;
use crate::atmega328p_bus::ALL;
use crate::expectations::{pins, steps};

const GIVES: &str =
    include_str!("../../../../profiles/atmega328p-spi-lab-v0/expectations/master.expected.sexp");
const TAKES: &str =
    include_str!("../../../../profiles/atmega328p-spi-lab-v0/expectations/slave.expected.sexp");
const TWO: &str =
    include_str!("../../../../profiles/atmega328p-spi-lab-v0/expectations/fault.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/atmega328p-spi-lab-v0/registers.sexp");

/// Nobody speaks, and SCK is low.
const REST: Inputs = Inputs {
    select: true,
    is_select_input: true,
    clock: false,
    to_slave: true,
    to_master: true,
};

/// A port and the wires around it.
struct Wired {
    spi: Spi,
    now: Inputs,
}

impl Wired {
    fn new(now: Inputs) -> Self {
        Self {
            spi: Spi::new(),
            now,
        }
    }

    fn cycles(&mut self, count: u32) {
        (0..count).for_each(|_| self.spi.cycle(self.now));
    }

    fn store(&mut self, at: u16, data: u8) {
        self.spi.write(at, data, ALL).unwrap();
        self.cycles(1);
    }

    fn read(&mut self, at: u16) -> u32 {
        self.spi.read(at).unwrap().into()
    }

    /// Bits for a slave, the highest first. SCK is high at rest, four cycles low and four high. What it sends, taken
    /// when SCK rises.
    fn clock_in(&mut self, data: u8, bits: u32) -> u32 {
        self.now.select = false;
        self.cycles(4);
        let mut sent = 0;
        for bit in 0..bits {
            (self.now.clock, self.now.to_slave) = (false, data << bit & 0x80 != 0);
            self.cycles(4);
            sent = sent << 1 | number(self.spi.pins().to_master);
            self.now.clock = true;
            self.cycles(4);
        }
        sent
    }
}

/// The level of a pin, or 2 for an input.
fn number(drive: Drive) -> u32 {
    match drive {
        Drive::Level(level) => level.into(),
        Drive::Input => 2,
        Drive::Free => 3,
    }
}

/// A step: what it does, and what it found.
type Act<'a> = &'a dyn Fn(&mut Wired) -> u32;

/// Replay `file`: each step does its own thing, and then everything that it names is looked at, in its order.
fn hold(file: &str, mut wired: Wired, stimulus: &[Act]) {
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        let value = act(&mut wired);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, wanted) in step {
            let found = match *name {
                "spcr" => wired.read(SPCR),
                "spsr" => wired.read(SPSR),
                "sck" => number(wired.spi.pins().clock),
                "mosi" => number(wired.spi.pins().to_slave),
                "miso" => number(wired.spi.pins().to_master),
                "asks" => wired.spi.requests().into(),
                "value" | "sent" => value,
                _ => panic!("{name}"),
            };
            let (mask, bits) = pins(wanted);
            assert_eq!(
                found & mask,
                bits,
                "step {}: {name} is {found:#x}",
                index + 1
            );
        }
    }
}

/// Let cycles pass with a slave that sends 0x35 and changes MISO when SCK goes low. `from` cycles since the store have
/// passed already.
fn answered(wired: &mut Wired, from: u32, count: u32) -> u32 {
    for cycle in from..from + count {
        wired.now.to_master = 0x35 << (cycle / 4) & 0x80 != 0;
        wired.cycles(1);
    }
    0
}

#[test]
fn a_byte_in_each_direction() {
    let store = |at, data| {
        move |wired: &mut Wired| {
            wired.store(at, data);
            0
        }
    };
    hold(
        GIVES,
        Wired::new(REST),
        &[
            &store(SPCR, 0x50),
            &store(SPDR, 0xA6),
            &|wired| answered(wired, 0, 2),
            &|wired| answered(wired, 2, 2),
            &store(SPDR, 0xFF),
            &|wired| answered(wired, 5, 26),
            &|wired| answered(wired, 31, 1),
            &|wired| wired.read(SPDR),
        ],
    );
}

#[test]
fn chosen_and_left_too_early() {
    let leave = |wired: &mut Wired| {
        wired.now.select = true;
        wired.cycles(1);
    };
    hold(
        TAKES,
        Wired::new(Inputs {
            clock: true,
            ..REST
        }),
        &[
            &|wired| {
                wired.store(SPCR, 0x4C);
                wired.store(SPDR, 0x9A);
                0
            },
            &|wired| wired.clock_in(0xC3, 8),
            &|wired| {
                let value = wired.read(SPDR);
                wired.store(SPDR, 0x11);
                value
            },
            &|wired| {
                wired.clock_in(0xFF, 3);
                leave(wired);
                0
            },
            &|wired| {
                wired.store(SPDR, 0x22);
                wired.clock_in(0x5A, 8)
            },
            &|wired| wired.read(SPDR),
        ],
    );
}

#[test]
fn two_masters() {
    hold(
        TWO,
        Wired::new(REST),
        &[
            &|wired| {
                wired.store(SPCR, 0xD0);
                wired.store(SPDR, 0x55);
                wired.now.select = false;
                wired.cycles(1);
                0
            },
            &|wired| {
                wired.spi.taken();
                0
            },
            &|wired| {
                wired.now.select = true;
                wired.store(SPCR, 0xD0);
                0
            },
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

    fn byte(&mut self) -> u8 {
        self.below(256) as u8
    }
}

fn level(drive: Drive) -> bool {
    match drive {
        Drive::Level(level) => level,
        other => panic!("{other:?} has no level"),
    }
}

/// What a byte looks like at the pins of a master in the four modes: SCK and MOSI before the first edge, and after each
/// of the sixteen. Figure 19-3 has a new bit with every edge back, and Figure 19-4 with every edge that leaves the
/// level of rest.
fn drawn(mode: u8, bits: &[bool; 8], edge: usize) -> (bool, Option<bool>) {
    let (is_high_at_rest, is_late) = (mode & 2 != 0, mode & 1 != 0);
    let clock = is_high_at_rest != (edge % 2 == 1);
    let bit = if is_late {
        edge.div_ceil(2)
    } else {
        edge / 2 + 1
    };
    // Before the first bit and after the last one the figures show nothing.
    (
        clock,
        bit.checked_sub(1).and_then(|bit| bits.get(bit)).copied(),
    )
}

/// Every mode, order and rate against the figures: each cycle of a byte, with a slave that shows its bit only around
/// the edge at which the figures have it taken.
#[test]
fn every_mode_as_the_figures_draw_it() {
    let mut random = Random(0x0F1E_2D3C);
    for setting in 0..64_u8 {
        let (mode, is_low_first, rate, double) = (
            setting & 3,
            setting & 4 != 0,
            setting >> 3 & 3,
            setting >> 5,
        );
        let half = [[2, 8, 32, 64], [1, 4, 16, 32]][usize::from(double)][usize::from(rate)];
        let mut wired = Wired::new(REST);
        wired.store(SPSR, double);
        wired.store(SPCR, 0x50 | u8::from(is_low_first) << 5 | mode << 2 | rate);
        for _ in 0..3 {
            let (data, answer) = (random.byte(), random.byte());
            let bits = |byte: u8| {
                std::array::from_fn(|bit| byte >> if is_low_first { bit } else { 7 - bit } & 1 != 0)
            };
            let (sent, came): ([bool; 8], [bool; 8]) = (bits(data), bits(answer));
            wired.store(SPDR, data);
            for cycle in 0..16 * half {
                let edge = cycle / half;
                let (clock, bit) = drawn(mode, &sent, edge);
                let pins = wired.spi.pins();
                assert_eq!(
                    level(pins.clock),
                    clock,
                    "setting {setting:#x}, cycle {cycle}"
                );
                assert!(
                    bit.is_none_or(|bit| bit == level(pins.to_slave)),
                    "setting {setting:#x}, cycle {cycle}"
                );
                assert_eq!(
                    wired.spi.read(SPSR),
                    Some(double),
                    "setting {setting:#x}, cycle {cycle}"
                );
                // The edge that ends this level is one that takes a bit in every second case.
                let is_last = cycle % half == half - 1;
                let takes = is_last && (edge % 2 == 1) == (mode & 1 != 0);
                wired.now.to_master = came[edge / 2] == takes;
                wired.cycles(1);
            }
            assert_eq!(level(wired.spi.pins().clock), mode & 2 != 0);
            assert_eq!(
                wired.spi.read(SPSR),
                Some(0x80 | double),
                "setting {setting:#x}"
            );
            assert_eq!(wired.spi.read(SPDR), Some(answer), "setting {setting:#x}");
            let cycles = random.below(9);
            wired.cycles(cycles);
        }
    }
}

/// Two ports, one of them the master, in every mode and order and at every rate that a slave is ensured to follow.
#[test]
fn two_ports_exchange_their_bytes() {
    let mut random = Random(0x600D_F00D);
    for setting in 0..64_u8 {
        let (common, rate, double) = ((setting & 7) << 2, setting >> 3 & 3, setting >> 5);
        // CPHA, CPOL and DORD.
        let common = common & 0b1100 | (common & 0b1_0000) << 1;
        if double == 1 && rate == 0 {
            continue;
        }
        let (mut one, mut other) = (Spi::new(), Spi::new());
        for (spi, control) in [
            (&mut one, 0x50 | common | rate),
            (&mut other, 0x40 | common),
        ] {
            spi.write(SPSR, double, ALL).unwrap();
            spi.cycle(REST);
            spi.write(SPCR, control, ALL).unwrap();
            spi.cycle(REST);
        }
        let mut select = true;
        let pass = |one: &mut Spi, other: &mut Spi, select: bool, cycles: u32| {
            for _ in 0..cycles {
                let (pins, answer) = (one.pins(), other.pins());
                let wires = Inputs {
                    select,
                    is_select_input: true,
                    clock: level(pins.clock),
                    to_slave: level(pins.to_slave),
                    to_master: matches!(answer.to_master, Drive::Level(true)),
                };
                one.cycle(Inputs {
                    select: false,
                    is_select_input: false,
                    ..wires
                });
                other.cycle(wires);
            }
        };
        let mut last = None;
        for round in 0..6 {
            let (data, answer) = (random.byte(), random.byte());
            // Every third time the slave has nothing new, and sends back what it received last.
            let is_new = round % 3 != 2;
            if select || random.below(3) == 0 {
                select = true;
                pass(&mut one, &mut other, select, 3);
                select = false;
                pass(&mut one, &mut other, select, 3);
            }
            if is_new {
                other.write(SPDR, answer, ALL).unwrap();
            }
            pass(&mut one, &mut other, select, 2);
            one.write(SPDR, data, ALL).unwrap();
            pass(&mut one, &mut other, select, 16 * 64 + 4);
            assert_eq!(
                other.read(SPSR).unwrap() & 0xC0,
                0x80,
                "setting {setting:#x}"
            );
            assert_eq!(one.read(SPSR).unwrap() & 0xC0, 0x80, "setting {setting:#x}");
            assert_eq!(other.read(SPDR), Some(data), "setting {setting:#x}");
            let wanted = if is_new { answer } else { last.unwrap() };
            assert_eq!(
                one.read(SPDR),
                Some(wanted),
                "setting {setting:#x}, round {round}"
            );
            last = Some(data);
        }
    }
}

/// A reset forgets a store that has not landed, and a byte on its way.
#[test]
fn a_reset_in_the_middle() {
    let mut wired = Wired::new(REST);
    wired.store(SPCR, 0x50);
    wired.store(SPDR, 0xFF);
    wired.cycles(7);
    wired.spi.write(SPCR, 0x50, ALL).unwrap();
    wired.spi.reset();
    wired.cycles(100);
    assert_eq!(
        (wired.read(SPCR), wired.read(SPSR), wired.read(SPDR)),
        (0, 0, 0)
    );
    assert_eq!(number(wired.spi.pins().clock), 3);
}

#[test]
fn every_register_is_where_the_table_says() {
    every_place(REGISTERS, Spi::new);
}
