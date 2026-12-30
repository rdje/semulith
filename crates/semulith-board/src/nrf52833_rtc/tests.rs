//! The real-time counter against its dossier's expected reads, against its table of registers, and against a second
//! account of its rules.
//!
//! The values come from the expectation files, which were derived from the product specification by hand. Only the
//! stimulus, prose there, is written here.
use super::*;
use crate::nrf52_bus::tests::{every_place, offset_of, replay};
use semulith_core::env::AccessWidth::W;

const SECOND: &str =
    include_str!("../../../../profiles/nrf52833-rtc-lab-v0/expectations/second.expected.sexp");
const OVERFLOW: &str =
    include_str!("../../../../profiles/nrf52833-rtc-lab-v0/expectations/overflow.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/nrf52833-rtc-lab-v0/registers.sexp");

/// What a program or the slow clock does. A register goes by its name in the dossier.
enum Act {
    Store(&'static str, u32),
    Falls,
    Rises,
    /// A falling and a rising edge, so many times.
    Pairs(u32),
}
use Act::{Falls, Pairs, Rises, Store};

fn hold(file: &str, stimulus: &[&[Act]]) {
    replay(
        REGISTERS,
        file,
        &mut Counter::new(true),
        stimulus,
        |counter, act| {
            match act {
                Store(name, data) => counter
                    .store(offset_of(REGISTERS, name), W, (*data).into())
                    .unwrap(),
                Falls => counter.clock(false),
                Rises => counter.clock(true),
                Pairs(count) => (0..2 * count).for_each(|edge| counter.clock(edge % 2 == 1)),
            }
            None
        },
    );
}

#[test]
fn a_period_of_two() {
    hold(
        SECOND,
        &[
            &[],
            &[
                Store("prescaler", 1),
                Store("cc0", 2),
                Store("intenset", 0x1_0000),
                Store("start", 1),
                Pairs(1),
            ],
            &[Pairs(1)],
            &[Pairs(2)],
            &[Store("prescaler", 7), Store("clear", 1)],
            &[Falls],
            &[Rises],
        ],
    );
}

#[test]
fn the_end_of_the_counter() {
    hold(
        OVERFLOW,
        &[
            &[
                Store("evten", 3),
                Store("start", 1),
                Store("trigovrflw", 1),
                Pairs(1),
            ],
            &[Pairs(15)],
            &[Pairs(1)],
        ],
    );
}

#[test]
fn every_place_of_the_block() {
    every_place(REGISTERS, || Counter::new(true));
}

#[test]
fn the_clock_is_needed_while_something_waits_for_it() {
    let mut counter = Counter::new(false);
    assert!(!counter.needs_its_clock());
    counter.start(START);
    assert!(counter.needs_its_clock());
    counter.clock(false);
    assert!(
        counter.needs_its_clock(),
        "a task that has seen the falling edge"
    );
    counter.clock(true);
    assert!(counter.needs_its_clock(), "the counter runs");
    counter.start(STOP);
    (0..2).for_each(|edge| counter.clock(edge == 1));
    assert!(!counter.needs_its_clock());
}

/// The rules once more in another way: a list of what waits, with the number of the rising edge at which it counts.
#[derive(Default)]
struct Second {
    /// The slow clock's rising edges so far, and whether it is high.
    edge: u64,
    is_high: bool,
    /// Tasks, each with its edge.
    tasks: Vec<(u64, &'static str)>,
    /// The edge at which the period began, while the counter runs.
    begun: Option<u64>,
    counter: u32,
    prescaler: u32,
    /// Everything that was written to each register, and the first edge that compares with it.
    compares: [Vec<(u64, u32)>; 4],
    evten: u32,
    enabled: u32,
    events: u32,
}

impl Second {
    fn asks(&mut self, task: &'static str) {
        // While the clock is high its next edge falls, and the one behind it rises.
        let edge = self.edge + if self.is_high { 1 } else { 2 };
        let opposite = match task {
            "start" => "stop",
            "stop" => "start",
            "clear" => "trigovrflw",
            _ => "clear",
        };
        self.tasks.retain(|one| *one != (edge, opposite));
        self.tasks.push((edge, task));
    }

    fn is_started(&self) -> bool {
        self.begun.is_some() || self.tasks.iter().any(|(_, task)| *task == "start")
    }

    fn rises(&mut self) {
        self.edge += 1;
        let edge = self.edge;
        let now = |task: &str| self.tasks.contains(&(edge, task));
        let (starts, stops, clears, jumps) =
            (now("start"), now("stop"), now("clear"), now("trigovrflw"));
        self.tasks.retain(|(due, _)| *due > edge);
        if starts {
            // The edge that starts the counter is the first one of its period.
            self.begun = Some(edge - 1);
        }
        if stops {
            self.begun = None;
        }
        if clears || jumps {
            self.counter = if jumps { 0xFF_FFF0 } else { 0 };
            self.begun = self.begun.map(|_| edge);
        } else if self
            .begun
            .is_some_and(|begun| edge - begun == u64::from(self.prescaler) + 1)
        {
            self.begun = Some(edge);
            self.counter = (self.counter + 1) % (1 << 24);
            let mut found = 1;
            if self.counter == 0 {
                found |= 2;
            }
            for (index, values) in self.compares.iter().enumerate() {
                let known = values.iter().rev().find(|(first, _)| *first <= edge);
                if known.map_or(0, |(_, value)| *value) == self.counter {
                    found |= 1 << (16 + index);
                }
            }
            self.events |= found & (self.evten | self.enabled);
        }
    }
}

#[test]
fn twenty_thousand_steps_beside_a_second_account() {
    let mut seed = 0x5283_3020_u64;
    let mut next = move |below: u32| {
        seed = seed
            .wrapping_mul(0x5851_F42D_4C95_7F2D)
            .wrapping_add(0x1405_7B7E_F767_814F);
        (seed >> 33) as u32 % below
    };
    let (mut requested, mut compared, mut over) = (0, 0, 0);
    for round in 0..50 {
        let mut counter = Counter::new(true);
        let mut second = Second::default();
        for step in 0..400 {
            let (what, index) = (next(20), next(4) as usize);
            let event = [0, 1, 16, 17, 18, 19][next(6) as usize];
            let mut store = |name: &str, data: u32| {
                counter
                    .store(offset_of(REGISTERS, name), W, data.into())
                    .unwrap();
            };
            match what {
                0 | 1 => {
                    let task = ["start", "start", "start", "stop", "clear", "trigovrflw"]
                        [next(6) as usize];
                    store(task, 1);
                    second.asks(task);
                }
                2..=5 => {
                    let value = (second.counter + next(6)) % (1 << 24);
                    store(&format!("cc{index}"), value | next(4) << 24);
                    second.compares[index].push((second.edge + 2, value));
                }
                6 => {
                    let value = next(4);
                    store("prescaler", value | next(4) << 12);
                    if !second.is_started() {
                        second.prescaler = value;
                    }
                }
                7 => {
                    store("evtenset", 1 << event | 0xF0);
                    second.evten |= 1 << event;
                }
                8 => {
                    store("evtenclr", 1 << event);
                    second.evten &= !(1 << event);
                }
                9 => {
                    store("intenset", 1 << event);
                    second.enabled |= 1 << event;
                }
                10 => {
                    store("intenclr", 1 << event);
                    second.enabled &= !(1 << event);
                }
                11 => {
                    let name = [
                        "tick", "ovrflw", "compare0", "compare1", "compare2", "compare3",
                    ];
                    let which = next(6) as usize;
                    store(name[which], 0);
                    second.events &= !(1 << [0, 1, 16, 17, 18, 19][which]);
                }
                _ => {
                    for _ in 0..1 + next(8) {
                        second.is_high = !second.is_high;
                        counter.clock(second.is_high);
                        let before = second.events;
                        if second.is_high {
                            second.rises();
                        }
                        let raised = counter.signals.take_raised();
                        let new = second.events & !before;
                        assert_eq!(
                            new & second.evten & !raised,
                            0,
                            "round {round}, step {step}: goes on"
                        );
                        assert_eq!(
                            raised & !second.evten,
                            0,
                            "round {round}, step {step}: goes on"
                        );
                        (compared, over) =
                            (compared + (new >> 16).count_ones(), over + (new >> 1 & 1));
                    }
                }
            }
            let place = format!("round {round}, step {step}, act {what}");
            assert_eq!(counter.counter, second.counter, "{place}");
            assert_eq!(counter.is_running, second.begun.is_some(), "{place}");
            assert_eq!(counter.prescaler, second.prescaler, "{place}");
            assert_eq!(counter.signals.kept(), second.events, "{place}");
            let wanted = second.events & second.enabled != 0;
            assert_eq!(counter.signals.is_requested(), wanted, "{place}");
            requested += u32::from(wanted);
        }
    }
    assert!(
        requested > 1000 && compared > 400 && over > 20,
        "{requested} steps with an interrupt, {compared} compares, {over} overflows"
    );
}
