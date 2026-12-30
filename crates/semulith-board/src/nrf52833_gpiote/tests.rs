//! The tasks and events of pins against their dossier's expected reads, against their table of registers, and against a
//! second account of their rules.
//!
//! The values come from the expectation files, which were derived from the product specification by hand. Only the
//! stimulus, prose there, is written here.
use super::*;
use crate::nrf52_bus::tests::{every_place, offset_of, replay};
use semulith_core::env::AccessWidth::W;

const BLINK: &str =
    include_str!("../../../../profiles/nrf52833-gpiote-lab-v0/expectations/blink.expected.sexp");
const EDGE: &str =
    include_str!("../../../../profiles/nrf52833-gpiote-lab-v0/expectations/edge.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/nrf52833-gpiote-lab-v0/registers.sexp");

/// What a program, the pins or the clock does. A register goes by its name in the dossier.
enum Act {
    Store(&'static str, u32),
    /// The levels of the first port.
    Pins(u32),
    Detects,
    Cycle,
    /// Look at what pin 21 of the first port gets.
    Level,
}
use Act::{Cycle, Detects, Level, Pins, Store};

fn hold(file: &str, stimulus: &[&[Act]]) {
    replay(
        REGISTERS,
        file,
        &mut PinEvents::new(),
        stimulus,
        |device, act| {
            match act {
                Store(name, data) => device
                    .store(offset_of(REGISTERS, name), W, (*data).into())
                    .unwrap(),
                Pins(levels) => device.see([*levels, 0]),
                Detects => device.detects(),
                Cycle => device.tick(),
                Level => return Some(("level", device.taken(0, 21).level.map_or(2, u32::from))),
            }
            None
        },
    );
}

#[test]
fn a_light_that_a_task_toggles() {
    hold(
        BLINK,
        &[
            &[Level],
            &[Store("config2", 0x0013_1503), Level],
            &[Store("out2", 1), Level],
            &[Cycle, Store("out2", 1), Level],
            &[Cycle, Store("clr2", 1), Cycle, Store("set2", 1), Level],
            &[
                Cycle,
                Store("set2", 1),
                Store("clr2", 1),
                Store("out2", 1),
                Level,
            ],
            &[Store("config2", 0), Level],
        ],
    );
}

#[test]
fn a_button_that_interrupts() {
    hold(
        EDGE,
        &[
            &[
                Store("config0", 0x0002_0E01),
                Store("intenset", 1),
                Pins(1 << 14),
            ],
            &[Pins(0)],
            &[Store("in0", 0), Pins(1 << 14)],
            &[Detects],
            &[Store("intenset", 0x8000_0000)],
        ],
    );
}

#[test]
fn every_place_of_the_block() {
    every_place(REGISTERS, PinEvents::new);
}

/// One channel of the second account. It keeps the tasks of a cycle and works them out when it is asked.
#[derive(Clone, Default)]
struct Second {
    mode: u32,
    port: usize,
    pin: u32,
    polarity: u32,
    /// The level at the begin of the cycle.
    begun: bool,
    tasks: Vec<&'static str>,
    last: Option<bool>,
}

impl Second {
    fn level(&self) -> bool {
        if self.tasks.contains(&"out") {
            match self.polarity {
                0 => self.begun,
                1 => true,
                2 => false,
                _ => !self.begun,
            }
        } else if self.tasks.contains(&"clr") {
            false
        } else {
            self.begun || self.tasks.contains(&"set")
        }
    }
}

#[test]
fn twenty_thousand_steps_beside_a_second_account() {
    let mut seed = 0x5283_3009_u64;
    let mut next = move |below: u32| {
        seed = seed
            .wrapping_mul(0x5851_F42D_4C95_7F2D)
            .wrapping_add(0x1405_7B7E_F767_814F);
        (seed >> 33) as u32 % below
    };
    let mut device = PinEvents::new();
    let mut channels = vec![Second::default(); 8];
    let (mut events, mut enabled, mut pins) = (0_u32, 0_u32, [0_u32; 2]);
    let (mut edges, mut conflicts) = (0, 0);
    for step in 0..20_000 {
        let (what, n) = (next(16), next(8) as usize);
        let mut store = |name: String, data: u32| {
            device
                .store(offset_of(REGISTERS, &name), W, data.into())
                .unwrap();
        };
        match what {
            0 | 1 => {
                // Few pins, so that channels meet.
                let one = Second {
                    mode: next(4),
                    port: next(2) as usize,
                    pin: 28 + next(4),
                    polarity: next(4),
                    begun: next(2) == 1,
                    ..Second::default()
                };
                let word =
                    one.mode + 0x100 * one.pin + 0x2000 * one.port as u32 + 0x1_0000 * one.polarity;
                store(
                    format!("config{n}"),
                    word + 0x10_0000 * u32::from(one.begun) + (next(1 << 11) << 21),
                );
                channels[n] = one;
            }
            2..=6 => {
                let task = ["out", "set", "clr"][next(3) as usize];
                store(format!("{task}{n}"), 1);
                if channels[n].mode == 3 {
                    channels[n].tasks.push(task);
                    conflicts += u32::from(channels[n].tasks.len() > 1);
                }
            }
            7..=10 => {
                pins[next(2) as usize] ^= 1 << (28 + next(4));
                device.see(pins);
                for (event, one) in channels.iter_mut().enumerate() {
                    let now = pins[one.port] >> one.pin & 1 != 0;
                    let is_edge = match (one.last, now) {
                        (Some(false), true) => one.polarity == 1 || one.polarity == 3,
                        (Some(true), false) => one.polarity >= 2,
                        _ => false,
                    };
                    if one.mode == 1 && is_edge {
                        events |= 1 << event;
                        edges += 1;
                    }
                    one.last = (one.mode == 1).then_some(now);
                }
            }
            11 => {
                device.detects();
                events |= 1 << 31;
            }
            12 => {
                let name = if next(9) == 0 {
                    "port".to_owned()
                } else {
                    format!("in{n}")
                };
                events &= !(1 << if name == "port" { 31 } else { n });
                store(name, 0);
            }
            13 => {
                enabled |= 1 << n;
                store("intenset".to_owned(), 1 << n | 0x7F00);
            }
            14 => {
                enabled &= !(1 << n);
                store("intenclr".to_owned(), 1 << n);
            }
            _ => {
                device.tick();
                for one in &mut channels {
                    one.begun = one.level();
                    one.tasks.clear();
                }
            }
        }
        assert_eq!(device.signals.kept(), events, "step {step}, act {what}");
        assert_eq!(
            device.signals.is_requested(),
            events & enabled != 0,
            "step {step}, act {what}"
        );
        for (port, pin) in (0..2).flat_map(|port| (28..32).map(move |pin| (port, pin))) {
            let own = channels
                .iter()
                .find(|one| matches!(one.mode, 1 | 3) && (one.port, one.pin) == (port, pin));
            let wanted = own.map_or_else(Taken::default, |one| Taken {
                is_output: Some(one.mode == 3),
                level: (one.mode == 3).then(|| one.level()),
                is_connected: one.mode == 1,
            });
            assert_eq!(
                device.taken(port, pin),
                wanted,
                "step {step}, act {what}: P{port}.{pin}"
            );
        }
    }
    assert!(
        edges > 500 && conflicts > 400,
        "{edges} edges, {conflicts} tasks at the same time as another"
    );
}
