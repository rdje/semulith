//! The port against its dossier's expected reads, against its table of registers, and against a second account of its
//! rules.
//!
//! The values come from the expectation file, which was derived from the product specification by hand. Only the
//! stimulus, prose there, is written here.
use super::*;
use crate::nrf52_bus::tests::{every_place, offset_of, replay};
use semulith_core::env::AccessWidth::W;

const BUTTON: &str =
    include_str!("../../../../profiles/nrf52833-gpio-lab-v0/expectations/button.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/nrf52833-gpio-lab-v0/registers.sexp");

/// What a program or the board does. A register goes by its name in the dossier.
enum Act {
    Store(&'static str, u32),
    Wires(u32),
    /// Look at what pin 5 does.
    Five,
    /// Look at DETECT.
    Detect,
    /// Look whether it has risen.
    Edges,
}
use Act::{Detect, Edges, Five, Store, Wires};

#[test]
fn a_button_that_waits_and_a_light() {
    let stimulus: [&[Act]; 8] = [
        &[Wires(u32::MAX), Five, Detect],
        &[Store("pin_cnf14", 0x0003_000C), Detect],
        &[Wires(!0x4000), Detect, Edges],
        &[Store("latch", 0x4000), Edges],
        &[Wires(u32::MAX), Detect],
        &[
            Store("latch", 0x4000),
            Store("dirset", 0x20),
            Store("outset", 0x20),
            Five,
        ],
        &[Store("pin_cnf5", 0x601), Five],
        &[Store("outclr", 0x20), Five],
    ];
    replay(
        REGISTERS,
        BUTTON,
        &mut Port::new(32),
        &stimulus,
        |port, act| match act {
            Store(name, data) => {
                port.store(offset_of(REGISTERS, name), W, (*data).into())
                    .unwrap();
                None
            }
            Wires(levels) => {
                port.see(*levels);
                None
            }
            Five => Some(("drives5", port.drive(5) as u32)),
            Detect => Some(("detect", port.detects().into())),
            Edges => Some(("edges", port.take_edge().into())),
        },
    );
}

#[test]
fn every_place_of_the_block() {
    every_place(REGISTERS, || Port::new(32));
}

/// One pin of the second account, with everything that belongs to it.
#[derive(Clone, Copy, Default)]
struct Pin {
    is_output: bool,
    is_high: bool,
    is_connected: bool,
    pull: u32,
    drive: u32,
    sense: u32,
    has_latched: bool,
    wire: bool,
    taken: Taken,
}

impl Pin {
    fn sees(&self) -> Option<bool> {
        (self.is_connected || self.taken.is_connected).then_some(self.wire)
    }

    fn signals(&self) -> bool {
        matches!(
            (self.sense, self.sees()),
            (2, Some(true)) | (3, Some(false))
        )
    }

    fn drives(&self) -> Drive {
        let is_high = self.taken.level.unwrap_or(self.is_high);
        let lets_go = if is_high {
            self.drive >= 6
        } else {
            self.drive == 4 || self.drive == 5
        };
        if self.taken.is_output.unwrap_or(self.is_output) && !lets_go {
            return if is_high { Drive::High } else { Drive::Low };
        }
        match self.pull {
            1 => Drive::PullsDown,
            3 => Drive::PullsUp,
            _ => Drive::Nothing,
        }
    }

    fn word(&self) -> u32 {
        u32::from(self.is_output)
            + 2 * u32::from(!self.is_connected)
            + 4 * self.pull
            + 0x100 * self.drive
            + 0x1_0000 * self.sense
    }
}

#[test]
fn twenty_thousand_steps_beside_a_second_account() {
    let mut seed = 0x5283_3008_u64;
    let mut next = move |below: u32| {
        seed = seed
            .wrapping_mul(0x5851_F42D_4C95_7F2D)
            .wrapping_add(0x1405_7B7E_F767_814F);
        (seed >> 33) as u32 % below
    };
    let (mut rises, mut lets_go) = (0, 0);
    for round in 0..40 {
        let count = [10, 32][round % 2];
        let mut port = Port::new(count);
        let mut pins = vec![Pin::default(); count as usize];
        let (mut is_latched, mut detected) = (false, false);
        for step in 0..500 {
            let (what, pin) = (next(12), next(count) as usize);
            let bits = next(1 << 16) << 16 | next(1 << 16);
            let few = bits
                & (next(1 << 16) << 16 | next(1 << 16))
                & (next(1 << 16) << 16 | next(1 << 16));
            let mut store = |name: &str, data: u32| {
                port.store(offset_of(REGISTERS, name), W, data.into())
                    .unwrap();
            };
            // Bits of LATCH that are left by a clear operation make a new edge.
            let mut clears = false;
            match what {
                0 => {
                    (0..count).for_each(|n| pins[n as usize].is_high = bits >> n & 1 != 0);
                    store("out", bits);
                }
                1 | 2 => {
                    (0..count)
                        .filter(|n| few >> n & 1 != 0)
                        .for_each(|n| pins[n as usize].is_high = what == 1);
                    store(if what == 1 { "outset" } else { "outclr" }, few);
                }
                3 => {
                    (0..count).for_each(|n| pins[n as usize].is_output = bits >> n & 1 != 0);
                    store("dir", bits);
                }
                4 | 5 => {
                    (0..count)
                        .filter(|n| few >> n & 1 != 0)
                        .for_each(|n| pins[n as usize].is_output = what == 4);
                    store(if what == 4 { "dirset" } else { "dirclr" }, few);
                }
                6 | 7 => {
                    let one = &mut pins[pin];
                    (one.is_output, one.is_connected) = (next(2) == 0, next(4) != 0);
                    (one.pull, one.drive, one.sense) = (next(4), next(8), next(4));
                    store(&format!("pin_cnf{pin}"), one.word() | bits & 0xFFFC_F8F0);
                }
                8 => {
                    let data = if next(4) == 0 { 0 } else { bits };
                    (0..count)
                        .filter(|n| data >> n & 1 != 0)
                        .for_each(|n| pins[n as usize].has_latched = false);
                    clears = data != 0;
                    store("latch", data);
                }
                9 => {
                    is_latched = next(2) == 0;
                    store("detectmode", bits & !1 | u32::from(is_latched));
                }
                10 => {
                    let one = |n: u32| (n < 2).then_some(n == 0);
                    pins[pin].taken = Taken {
                        is_output: one(next(4)),
                        level: one(next(4)),
                        is_connected: next(4) == 0,
                    };
                    port.take(pin as u32, pins[pin].taken);
                }
                _ => {
                    // Few pins change at once, so that DETECT falls sometimes.
                    (0..count)
                        .filter(|n| few >> n & 1 != 0)
                        .for_each(|n| pins[n as usize].wire ^= true);
                    port.see(
                        (0..count)
                            .fold(0, |wires, n| wires | u32::from(pins[n as usize].wire) << n),
                    );
                }
            }
            let place = format!("round {round}, step {step}, act {what}");
            pins.iter_mut()
                .filter(|pin| pin.signals())
                .for_each(|pin| pin.has_latched = true);
            let is_left = pins.iter().any(|pin| pin.has_latched);
            let detects = if is_latched {
                is_left
            } else {
                pins.iter().any(Pin::signals)
            };
            let rise = detects && !detected || is_latched && clears && is_left;
            detected = detects;
            assert_eq!(
                (port.detects(), port.take_edge()),
                (detects, rise),
                "{place}"
            );
            let word = |is_so: &dyn Fn(&Pin) -> bool| {
                (0..count).fold(0, |bits, n| bits | u64::from(is_so(&pins[n as usize])) << n)
            };
            for (name, wanted) in [
                ("out", word(&|pin| pin.is_high)),
                ("dir", word(&|pin| pin.is_output)),
                ("in", word(&|pin| pin.sees() == Some(true))),
                ("latch", word(&|pin| pin.has_latched)),
                ("detectmode", is_latched.into()),
                (&format!("pin_cnf{pin}"), pins[pin].word().into()),
            ] {
                assert_eq!(
                    port.load(offset_of(REGISTERS, name), W),
                    Ok(wanted),
                    "{place}: {name}"
                );
            }
            for (n, pin) in pins.iter().enumerate() {
                assert_eq!(port.drive(n as u32), pin.drives(), "{place}: pin {n}");
                lets_go += u32::from(
                    pin.taken.is_output.unwrap_or(pin.is_output) && pin.drives() == Drive::Nothing,
                );
            }
            rises += u32::from(rise);
        }
    }
    assert!(
        rises > 500 && lets_go > 5000,
        "{rises} edges, {lets_go} outputs that let go"
    );
}
