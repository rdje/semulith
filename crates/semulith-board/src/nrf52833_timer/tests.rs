//! The timer against its dossier's expected reads, against its table of registers, and against a second account of
//! its rules.
//!
//! The values come from the expectation files, which were derived from the product specification by hand. Only the
//! stimulus, prose there, is written here.
use super::*;
use crate::nrf52_bus::tests::{every_place, replay};
use crate::nrf52_bus::{INTENCLR, INTENSET, SHORTS};
use semulith_core::env::AccessWidth::W;

const PERIOD: &str =
    include_str!("../../../../profiles/nrf52833-timer-lab-v0/expectations/period.expected.sexp");
const COUNTER: &str =
    include_str!("../../../../profiles/nrf52833-timer-lab-v0/expectations/counter.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/nrf52833-timer-lab-v0/registers.sexp");
/// Offset of the register of the first compare's event.
const FIRST: u64 = 0x140;

/// What a program or the clock does.
#[derive(Clone, Copy)]
enum Act {
    Store(u64, u32),
    Task(u32),
    Cycles(u32),
    Counts(u32),
}
use Act::{Counts, Cycles, Store, Task};

fn act(timer: &mut Timer, act: Act) {
    match act {
        Store(offset, data) => timer.store(offset, W, data.into()).unwrap(),
        Task(task) => timer.store(u64::from(4 * task), W, 1).unwrap(),
        Cycles(count) => (0..count).for_each(|_| timer.tick()),
        Counts(count) => (0..count).for_each(|_| timer.store(8, W, 1).unwrap()),
    }
}

fn hold(file: &str, mut timer: Timer, stimulus: &[&[Act]]) {
    replay(REGISTERS, file, &mut timer, stimulus, |timer, one| {
        act(timer, *one);
        None
    });
}

#[test]
fn a_period_of_three_steps() {
    hold(
        PERIOD,
        Timer::new(false),
        &[
            &[],
            &[
                Store(PRESCALER, 1),
                Store(CC, 3),
                Store(SHORTS, 1),
                Store(INTENSET, 0x1_0000),
                Task(START),
            ],
            &[Cycles(5), Task(CAPTURE + 1)],
            &[Cycles(1), Task(CAPTURE + 1)],
            &[Store(FIRST, 0), Cycles(8)],
            &[Task(STOP), Store(FIRST, 0), Cycles(100), Task(CAPTURE + 1)],
        ],
    );
}

#[test]
fn a_counter_of_eight_bits() {
    hold(
        COUNTER,
        Timer::new(true),
        &[
            &[
                Store(MODE, 1),
                Store(BITMODE, 1),
                Store(CC + 8, 0x100),
                Store(CC + 12, 0xFF),
                Task(START),
            ],
            &[Cycles(100), Counts(254), Task(CAPTURE)],
            &[Counts(1)],
            &[Counts(1), Task(CAPTURE)],
        ],
    );
}

#[test]
fn every_place_of_the_block() {
    every_place(REGISTERS, || Timer::new(true));
}

/// The rules once more in another way: time is one number that only grows, and the counter is what has passed since
/// the moment at which it was 0.
#[derive(Default)]
struct Second {
    now: u64,
    /// The moment at which the counter was 0, while the timer runs.
    zero: Option<u64>,
    /// The counter while it does not run.
    rest: u64,
    stopped_at: Option<u64>,
    prescaler: u32,
    bits: u32,
    is_counter: bool,
    compares: [u32; 6],
    shorts: u32,
    enabled: u32,
    events: u32,
}

impl Second {
    fn counter(&self) -> u64 {
        let steps = match self.zero {
            Some(zero) if !self.is_counter => self.rest + ((self.now - zero) >> self.prescaler),
            _ => self.rest,
        };
        steps % (1 << self.bits)
    }

    fn arrive(&mut self) {
        let (now, size) = (self.counter(), 1_u64 << self.bits);
        let there: Vec<_> = (0..6)
            .filter(|n| u64::from(self.compares[*n as usize]) % size == now)
            .collect();
        for n in there {
            self.events |= 1 << n;
            if self.shorts >> n & 1 != 0 {
                self.clear();
            }
            if self.shorts >> (8 + n) & 1 != 0 {
                self.stop();
            }
        }
    }

    fn cycle(&mut self) {
        let before = self.counter();
        self.now += 1;
        if self.counter() != before {
            self.arrive();
        }
    }

    fn count(&mut self) {
        if self.is_counter && self.zero.is_some() {
            self.rest = (self.rest + 1) % (1 << self.bits);
            self.arrive();
        }
    }

    fn start(&mut self) {
        if self.zero.is_none() && self.stopped_at != Some(self.now) {
            self.zero = Some(self.now);
        }
    }

    fn stop(&mut self) {
        self.rest = self.counter();
        (self.zero, self.stopped_at) = (None, Some(self.now));
    }

    fn clear(&mut self) {
        self.rest = 0;
        self.zero = self.zero.map(|_| self.now);
    }
}

#[test]
fn twenty_thousand_steps_beside_a_second_account() {
    let (mut seed, mut requested, mut met) = (0x5283_3028_u64, 0, 0);
    let mut next = move |below: u32| {
        seed = seed
            .wrapping_mul(0x5851_F42D_4C95_7F2D)
            .wrapping_add(0x1405_7B7E_F767_814F);
        (seed >> 33) as u32 % below
    };
    for round in 0..100 {
        let mut timer = Timer::new(true);
        let mut second = Second {
            prescaler: next(4),
            is_counter: next(3) == 0,
            ..Second::default()
        };
        let width = next(4);
        second.bits = [16, 8, 24, 32][width as usize];
        for (offset, data) in [
            (PRESCALER, second.prescaler),
            (MODE, second.is_counter.into()),
            (BITMODE, width),
        ] {
            act(&mut timer, Store(offset, data));
        }
        for step in 0..200 {
            let index = next(6);
            match next(16) {
                0 | 1 => {
                    act(&mut timer, Task(START));
                    second.start();
                }
                2 => {
                    act(&mut timer, Task(STOP));
                    second.stop();
                }
                3 => {
                    act(&mut timer, Task(CLEAR));
                    second.clear();
                }
                4 => {
                    act(&mut timer, Task(CAPTURE + index));
                    second.compares[index as usize] = second.counter() as u32;
                }
                5..=7 => {
                    let near = second.counter() as u32 + next(12);
                    let value = near
                        ^ if next(4) == 0 {
                            0x0100_0000 << next(8)
                        } else {
                            0
                        };
                    act(&mut timer, Store(CC + u64::from(4 * index), value));
                    second.compares[index as usize] = value;
                }
                8 => {
                    let shorts = if next(3) == 0 { 0x101 << index } else { 0 };
                    act(&mut timer, Store(SHORTS, shorts));
                    second.shorts = shorts;
                }
                9 => {
                    act(&mut timer, Store(INTENSET, 0x1_0000 << index));
                    second.enabled |= 1 << index;
                }
                10 => {
                    act(&mut timer, Store(INTENCLR, 0x1_0000 << index));
                    second.enabled &= !(1 << index);
                }
                11 => {
                    act(&mut timer, Store(FIRST + u64::from(4 * index), 0));
                    second.events &= !(1 << index);
                }
                12 | 13 => {
                    act(&mut timer, Counts(1));
                    second.count();
                }
                _ => {
                    let count = 1 + next(40);
                    act(&mut timer, Cycles(count));
                    (0..count).for_each(|_| second.cycle());
                }
            }
            let place = format!("round {round}, step {step}");
            assert_eq!(u64::from(timer.counter), second.counter(), "{place}");
            assert_eq!(timer.is_running(), second.zero.is_some(), "{place}");
            assert_eq!(timer.compares, second.compares, "{place}");
            assert_eq!(timer.signals.kept(), second.events << COMPARE, "{place}");
            let wanted = second.events & second.enabled != 0;
            assert_eq!(timer.signals.is_requested(), wanted, "{place}");
            (requested, met) = (
                requested + u32::from(wanted),
                met + second.events.count_ones(),
            );
        }
    }
    assert!(
        requested > 1000 && met > 5000,
        "{requested} steps with an interrupt, {met} events"
    );
}
