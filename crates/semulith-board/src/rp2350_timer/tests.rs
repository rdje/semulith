//! The timer against its dossier's expected reads, against its table of registers, and against a second account
//! of its rules.
//!
//! The values come from the expectation files, which were derived from the data sheet by hand.
//! Only the stimulus, prose there, is written here.
use super::*;
use crate::expectations::{pins, steps};
use crate::rp2040_bus::tests::{every_place, single_bits_of_each};
use crate::rp2040_bus::PLACE;
use semulith_core::env::AccessWidth::W;

const TIME: &str =
    include_str!("../../../../profiles/rp2350-timer-lab-v0/expectations/time.expected.sexp");
const ALARM: &str =
    include_str!("../../../../profiles/rp2350-timer-lab-v0/expectations/alarm.expected.sexp");
const LOCK: &str =
    include_str!("../../../../profiles/rp2350-timer-lab-v0/expectations/lock.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/rp2350-timer-lab-v0/registers.sexp");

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

/// Replay `file`: each step first does its own thing, and then everything that it names is looked at.
fn hold(file: &str, timer: &mut Timer, stimulus: &[&dyn Fn(&mut Timer)]) {
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        act(timer);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            if let Some(line) = name.strip_prefix("line") {
                let is_requested = timer.is_requested(line.parse().unwrap());
                assert_eq!(
                    u8::from(is_requested).to_string(),
                    *value,
                    "step {}: {name}",
                    index + 1
                );
                continue;
            }
            let (mask, bits) = pins(value);
            let found = timer.load(at(name), W).unwrap() as u32;
            assert_eq!(
                found & mask,
                bits,
                "step {}: {name} is {found:#x}",
                index + 1
            );
        }
    }
}

/// A tick, and the cycles of 150 MHz in it.
fn tick(timer: &mut Timer) {
    timer.advance(150, 1);
}

fn store(offset: u64, data: u64) -> impl Fn(&mut Timer) {
    move |timer| timer.store(offset, W, data).unwrap()
}

#[test]
fn the_time_is_set_and_read() {
    let set = |timer: &mut Timer| {
        store(TIMELW, 0xFFFF_FFFE)(timer);
        store(TIMEHW, 1)(timer);
    };
    hold(TIME, &mut Timer::new(), &[&set, &tick, &tick, &|_| {}]);
}

#[test]
fn an_alarm_in_three_microseconds() {
    let arm = |timer: &mut Timer| {
        store(INTE, 4)(timer);
        store(ALARM0 + 8, 3)(timer);
    };
    let two = |timer: &mut Timer| timer.advance(300, 2);
    let clear = store(INTR + 3 * PLACE, 4);
    hold(
        ALARM,
        &mut Timer::default(),
        &[&|_| {}, &arm, &two, &tick, &tick, &clear],
    );
}

#[test]
fn a_timer_that_counts_cycles_and_is_locked() {
    let arm = |timer: &mut Timer| {
        [(INTE, 1), (ALARM0, 1000), (LOCKED, 1)].map(|(at, data)| store(at, data)(timer))
    };
    let open = |timer: &mut Timer| [TIMELW, TIMEHW, LOCKED].map(|at| store(at, 0)(timer));
    let change = |timer: &mut Timer| {
        [(SOURCE, 0), (PAUSE, 1), (ARMED, 1)].map(|(at, data)| store(at, data)(timer))
    };
    let cycles = |timer: &mut Timer| {
        store(SOURCE, 1)(timer);
        timer.advance(750, 5);
    };
    hold(
        LOCK,
        &mut Timer::new(),
        &[
            &|timer| timer.advance(750, 5),
            &cycles,
            &|timer| {
                arm(timer);
            },
            &|timer| {
                open(timer);
            },
            &|timer| {
                change(timer);
            },
            &|timer| timer.advance(244, 1),
            &|timer| timer.advance(1, 0),
            &store(INTR, 1),
            &Timer::reset,
        ],
    );
}

/// A stretch of time at once is the same as tick by tick, wherever the alarms are.
#[test]
fn time_at_once_or_tick_by_tick() {
    let mut seed = 0x2350_u64;
    let mut next = |below: u64| {
        seed = seed
            .wrapping_mul(0x5851_F42D_4C95_7F2D)
            .wrapping_add(0x1405_7B7E_F767_814F);
        (seed >> 32) % below
    };
    let mut fired = 0;
    for _ in 0..1_000 {
        let mut timer = Timer::new();
        let start = [next(1 << 40), 0xFFFF_FFF0, u64::MAX - 7][next(3) as usize];
        store(TIMELW, start & 0xFFFF_FFFF)(&mut timer);
        store(TIMEHW, start >> 32)(&mut timer);
        for alarm in 0..4 {
            store(
                ALARM0 + 4 * alarm,
                start.wrapping_add(next(40)) & 0xFFFF_FFFF,
            )(&mut timer);
        }
        store(SOURCE, next(2))(&mut timer);
        store(PAUSE, u64::from(next(8) == 0))(&mut timer);
        let mut other = timer.clone();
        let (cycles, ticks) = (next(40), next(40));
        timer.advance(cycles, ticks);
        for one in 0..40 {
            other.advance(u64::from(one < cycles), u64::from(one < ticks));
        }
        assert_eq!(
            timer, other,
            "{cycles} cycles with {ticks} ticks from {start:#x}"
        );
        fired += timer.load(INTR, W).unwrap().count_ones();
    }
    assert!(fired > 1_000, "only {fired} alarms have fired");
}

/// An alarm for the time that has just passed comes after a whole turn of the lower half.
#[test]
fn a_turn_of_the_lower_half() {
    let mut timer = Timer::new();
    timer.advance(0, 10);
    store(ALARM0, 9)(&mut timer);
    timer.advance(0, u64::from(u32::MAX) - 1);
    assert_eq!((timer.time(), timer.load(INTR, W)), (0x1_0000_0008, Ok(0)));
    timer.advance(0, 1);
    assert_eq!((timer.time(), timer.load(INTR, W)), (0x1_0000_0009, Ok(1)));
}

/// The rules once more in another way: the time is counted from where it was set, and an alarm knows how many
/// ticks are left until it fires.
#[derive(Default)]
struct Second {
    since: u64,
    ticks: u64,
    left: [Option<u32>; 4],
    lines: [bool; 4],
}

impl Second {
    fn time(&self) -> u64 {
        self.since.wrapping_add(self.ticks)
    }

    fn arm(&mut self, alarm: usize, time: u32) {
        self.left[alarm] = Some(time.wrapping_sub(self.time() as u32));
        self.fire();
    }

    fn fire(&mut self) {
        for (left, line) in self.left.iter_mut().zip(&mut self.lines) {
            if *left == Some(0) {
                (*left, *line) = (None, true);
            }
        }
    }

    fn tick(&mut self) {
        self.ticks += 1;
        for left in self.left.iter_mut().flatten() {
            *left = left.wrapping_sub(1);
        }
        self.fire();
    }

    fn set(&mut self, time: u64) {
        let by = (time as u32).wrapping_sub(self.time() as u32);
        (self.since, self.ticks) = (time, 0);
        for left in self.left.iter_mut().flatten() {
            *left = left.wrapping_sub(by);
        }
        self.fire();
    }
}

#[test]
fn ten_thousand_steps_beside_a_second_account() {
    let (mut timer, mut second) = (Timer::new(), Second::default());
    timer.store(INTE, W, 0xF).unwrap();
    let (mut seed, mut fired) = (0x2040_u64, 0);
    for step in 0..10_000 {
        seed = seed
            .wrapping_mul(0x5851_F42D_4C95_7F2D)
            .wrapping_add(0x1405_7B7E_F767_814F);
        let (what, alarm, near) = (
            seed >> 60,
            (seed >> 58 & 3) as usize,
            (seed >> 50 & 15) as u32,
        );
        match what {
            0 | 1 => {
                let time = (second.time() as u32).wrapping_add(near).wrapping_sub(2);
                timer
                    .store(ALARM0 + 4 * alarm as u64, W, time.into())
                    .unwrap();
                second.arm(alarm, time);
            }
            2 => {
                timer.store(ARMED, W, 1 << alarm).unwrap();
                second.left[alarm] = None;
            }
            3 => {
                timer.store(INTR, W, 1 << alarm).unwrap();
                second.lines[alarm] = false;
            }
            4 => {
                let time = second.time().wrapping_add(near.into()).wrapping_sub(4)
                    ^ (seed >> 40 & 1) << 35;
                timer.store(TIMELW, W, time & 0xFFFF_FFFF).unwrap();
                timer.store(TIMEHW, W, time >> 32).unwrap();
                second.set(time);
            }
            _ => {
                tick(&mut timer);
                second.tick();
            }
        }
        let lines = [0, 1, 2, 3].map(|alarm| timer.is_requested(alarm));
        assert_eq!(
            (timer.time(), lines),
            (second.time(), second.lines),
            "step {step}"
        );
        let armed = (0..4).fold(0, |bits, at| {
            bits | u64::from(second.left[at].is_some()) << at
        });
        assert_eq!(timer.load(ARMED, W), Ok(armed), "step {step}");
        fired += lines.iter().filter(|line| **line).count();
    }
    assert!(fired > 1_000, "only {fired} lines were seen");
}

#[test]
fn a_reset_leaves_who_is_debugged() {
    let mut timer = Timer::new();
    timer.set_debugged(1, true);
    timer.load(0x4C, W).unwrap();
    timer.reset();
    tick(&mut timer);
    assert_eq!((timer.time(), timer.off_map()), (0, 1));
    timer.set_debugged(1, false);
    tick(&mut timer);
    assert_eq!(timer.time(), 1);
}

#[test]
fn it_stands_as_long_as_one_processor_is_debugged() {
    let mut timer = Timer::new();
    timer.set_debugged(0, true);
    timer.set_debugged(1, true);
    for (processor, wanted) in [(0, 0), (1, 1)] {
        timer.set_debugged(processor, false);
        tick(&mut timer);
        assert_eq!(timer.time(), wanted, "without processor {processor}");
    }
}

#[test]
fn a_reserved_bit_is_no_pause() {
    let mut timer = Timer::new();
    timer.store(PAUSE, W, 0xFFFF_FFFE).unwrap();
    tick(&mut timer);
    assert_eq!((timer.load(PAUSE, W), timer.time()), (Ok(0), 1));
}

#[test]
fn the_upper_half_alone_after_a_power_up() {
    let mut timer = Timer::new();
    tick(&mut timer);
    timer.store(TIMEHW, W, 2).unwrap();
    assert_eq!(timer.time(), 2 << 32);
}

/// A write to one flag changes no other, and one to an alarm at another place changes its bits.
#[test]
fn single_bits_of_every_register() {
    let fields = [
        (DBGPAUSE, 6),
        (PAUSE, 1),
        (SOURCE, 1),
        (INTE, 15),
        (INTF, 15),
    ];
    single_bits_of_each(Timer::new, &fields);
    single_bits_of_each(
        Timer::new,
        &[0, 4, 8, 12].map(|alarm| (ALARM0 + alarm, u32::MAX)),
    );
    for bit in 0..4 {
        let mut timer = Timer::new();
        for alarm in 0..4 {
            timer.store(ALARM0 + 4 * alarm, W, 1).unwrap();
        }
        tick(&mut timer);
        timer.store(INTR, W, 1 << bit).unwrap();
        assert_eq!(timer.load(INTR, W), Ok(15 ^ 1 << bit));
    }
}

#[test]
fn the_registers_are_where_the_table_has_them() {
    every_place(REGISTERS, Timer::new);
}
