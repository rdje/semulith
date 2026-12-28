//! The goldfish clock against its dossier's expected values, at every place of its block, and against a
//! second account of it.
//!
//! The values come from the expectation files, which were worked out from the source by hand. Only the
//! stimulus, prose there, is written here.
use super::*;
use crate::expectations::{steps, Pinned};
use crate::registers::tests::{every_place_of, of_part};
use crate::registers::Access;
use AccessWidth::W;

const TIME: &str =
    include_str!("../../../../profiles/goldfish-rtc-lab-v0/expectations/time.expected.sexp");
const ALARM: &str =
    include_str!("../../../../profiles/goldfish-rtc-lab-v0/expectations/alarm.expected.sexp");
const MOVED: &str =
    include_str!("../../../../profiles/goldfish-rtc-lab-v0/expectations/moved.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/goldfish-rtc-lab-v0/registers.sexp");

/// One thing that happens to a clock.
#[derive(Clone, Copy, Debug)]
enum Do {
    Write(u64, u32),
    Pass(u64),
    Reset,
}
use Do::{Pass, Reset, Write};

/// Hold everything a step names to its value, in its order: a read may change what the next one gives.
fn observe(clock: &mut Goldfish, number: usize, pinned: &[Pinned<'_>]) {
    assert!(!pinned.is_empty(), "step {number} pins nothing");
    for (name, value) in pinned {
        let wanted = match value.strip_prefix("0x") {
            Some(digits) => u64::from_str_radix(digits, 16).unwrap(),
            None => value.parse().unwrap(),
        };
        let mut read = |offset| clock.load(offset, W).unwrap();
        let found = match *name {
            "time_low" => read(TIME_LOW),
            "time_high" => read(TIME_HIGH),
            "alarm_low" => read(ALARM_LOW),
            "alarm_high" => read(ALARM_HIGH),
            "irq_enabled" => read(IRQ_ENABLED),
            "alarm_status" => read(ALARM_STATUS),
            "line" => clock.line().into(),
            other => panic!("no such name: {other}"),
        };
        assert_eq!(found, wanted, "step {number}: {name}");
    }
}

/// Replay `file` on a clock that is switched on at `date`.
fn hold(file: &str, date: u64, stimulus: &[&[Do]]) {
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    let mut clock = Goldfish::new(date);
    for (index, things) in stimulus.iter().enumerate() {
        for thing in *things {
            match *thing {
                Write(offset, data) => clock.store(offset, W, data.into()).unwrap(),
                Pass(ns) => clock.pass(ns),
                Reset => clock.reset(),
            }
        }
        observe(&mut clock, index + 1, &steps[index]);
    }
}

#[test]
fn the_time_is_read_and_written_in_halves() {
    let stimulus: [&[Do]; 6] = [
        &[],
        &[Pass(100)],
        &[],
        &[Write(TIME_LOW, 0x1234_5678)],
        &[Write(TIME_HIGH, 1), Pass(5)],
        &[Reset, Pass(3)],
    ];
    hold(TIME, 0x1884_7A2B_FFFF_FF9C, &stimulus);
}

#[test]
fn an_alarm_rings_at_its_time_or_at_once() {
    let stimulus: [&[Do]; 9] = [
        &[Write(ALARM_HIGH, 0), Write(ALARM_LOW, 1500)],
        &[Pass(499)],
        &[Pass(1)],
        &[Write(IRQ_ENABLED, 1)],
        &[Write(CLEAR_INTERRUPT, 0)],
        &[Write(ALARM_LOW, 1500)],
        &[Write(CLEAR_ALARM, 0)],
        &[Write(IRQ_ENABLED, 0xFFFF_FFFE)],
        &[Write(IRQ_ENABLED, 0xFFFF_FFFF)],
    ];
    hold(ALARM, 1000, &stimulus);
}

#[test]
fn a_written_time_does_not_move_the_alarm() {
    let stimulus: [&[Do]; 5] = [
        &[
            Write(IRQ_ENABLED, 1),
            Write(ALARM_LOW, 2000),
            Write(TIME_LOW, 5000),
        ],
        &[Pass(999)],
        &[Pass(1)],
        &[
            Write(CLEAR_INTERRUPT, 0),
            Write(ALARM_LOW, 10_000),
            Write(CLEAR_ALARM, 0),
            Pass(5000),
        ],
        &[Write(ALARM_LOW, 20_000), Reset, Pass(10_000)],
    ];
    hold(MOVED, 1000, &stimulus);
}

#[test]
fn every_place_of_the_block_is_where_the_dossier_has_it() {
    every_place_of(&of_part(REGISTERS), SIZE, |way, offset, width| {
        let mut clock = Goldfish::new(0);
        match way {
            Access::Read => clock.load(offset, width).map(|_| ()),
            _ => clock.store(offset, width, 0),
        }?;
        Ok(clock.off_map() == 0)
    });
    for offset in (SIZE..0x1000).step_by(4) {
        let mut clock = Goldfish::new(0);
        assert_eq!(
            clock.load(offset, W),
            Err(Failure::AccessFault),
            "{offset:#x}"
        );
        assert_eq!(
            clock.store(offset, W, 0),
            Err(Failure::AccessFault),
            "{offset:#x}"
        );
        assert_eq!(clock, Goldfish::new(0), "{offset:#x}");
    }
}

/// What was kept of a clock comes back whole.
#[test]
fn a_clock_is_carried_whole() {
    let mut clock = Goldfish::new(0x1884_7A2B_FFFF_FF9C);
    clock.load(TIME_LOW, W).unwrap();
    for (offset, data) in [(ALARM_HIGH, 0x1884_7A2C), (ALARM_LOW, 7), (IRQ_ENABLED, 1)] {
        clock.store(offset, W, data).unwrap();
    }
    clock.load(0x20, W).unwrap();
    let mut other = Goldfish::new(0);
    crate::carry::Carrier::back(&crate::carry::Carrier::out(&mut clock.clone()), &mut other)
        .unwrap();
    assert_eq!(other, clock);
    assert!(clock.waits().is_some() && clock.off_map() == 1);
}

/// The clock told in another way: as moments of a machine whose own count nobody can write.
#[derive(Default)]
struct Account {
    /// Nanoseconds since the machine was switched on, and the time that a program sees at 0 of them.
    now: u128,
    offset: u64,
    kept: u64,
    alarm: [u64; 2],
    due: Option<u128>,
    /// When the last request came and when the last one was cleared, as places in the order of events.
    came: usize,
    cleared: usize,
    enabled: bool,
}

impl Account {
    fn time(&self) -> u64 {
        self.offset.wrapping_add(self.now as u64)
    }

    fn does(&mut self, thing: Do, place: usize) {
        match thing {
            Pass(ns) => self.now += u128::from(ns),
            Reset => {
                *self = Self {
                    now: self.now,
                    offset: self.offset,
                    kept: self.kept,
                    ..Self::default()
                };
            }
            Write(TIME_LOW, half) => {
                let old = self.time() % (1 << 32);
                self.offset = self.offset.wrapping_add(u64::from(half)).wrapping_sub(old);
            }
            Write(TIME_HIGH, half) => {
                let distance = u64::from(half).wrapping_sub(self.time() >> 32);
                self.offset = self.offset.wrapping_add(distance << 32);
            }
            Write(ALARM_HIGH, half) => self.alarm[1] = half.into(),
            Write(ALARM_LOW, half) => {
                self.alarm[0] = half.into();
                let alarm = self.alarm[1] * (1 << 32) + self.alarm[0];
                self.due = Some(self.now + u128::from(alarm.saturating_sub(self.time())));
            }
            Write(IRQ_ENABLED, value) => self.enabled = value % 2 == 1,
            Write(CLEAR_ALARM, _) => self.due = None,
            Write(CLEAR_INTERRUPT, _) => self.cleared = place,
            Write(..) => {}
        }
        if self.due.is_some_and(|due| due <= self.now) {
            self.due = None;
            self.came = place;
        }
    }

    fn reads(&mut self, offset: u64) -> u64 {
        match offset {
            TIME_LOW => {
                self.kept = self.time() >> 32;
                self.time() % (1 << 32)
            }
            TIME_HIGH => self.kept,
            ALARM_LOW => self.alarm[0],
            ALARM_HIGH => self.alarm[1],
            IRQ_ENABLED => self.enabled.into(),
            ALARM_STATUS => self.due.is_some().into(),
            _ => 0,
        }
    }

    fn line(&self) -> bool {
        self.enabled && self.came > self.cleared
    }
}

#[test]
fn random_programs_agree_with_a_second_account() {
    let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
    let mut next = move |many: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 20) % many
    };
    let (mut rang, mut waited, mut high) = (0, 0, 0);
    for round in 0..4000 {
        // Half of the programs begin near an overflow of the low half, and half near the last time of all.
        let date = [0xFFFF_FF00, 0xFFFF_FFFF_FFFF_FF00][next(2) as usize] + next(256);
        let mut clock = Goldfish::new(date);
        let mut account = Account {
            offset: date,
            ..Account::default()
        };
        for place in 1..60 {
            let near = |time: u64, by: u64| (time % (1 << 32)) as u32 ^ by as u32;
            let thing = match next(12) {
                0..=2 => Pass(next(400)),
                3 => Reset,
                4 => Write(
                    ALARM_HIGH,
                    [(clock.time() >> 32) as u32, 0, 1][next(3) as usize],
                ),
                5..=6 => Write(ALARM_LOW, near(clock.time(), next(512))),
                7 => Write(TIME_LOW, near(clock.time(), next(512))),
                8 => Write(
                    TIME_HIGH,
                    [(clock.time() >> 32) as u32, 0, 1][next(3) as usize],
                ),
                9 => Write(IRQ_ENABLED, next(4) as u32),
                10 => Write(CLEAR_INTERRUPT, next(2) as u32),
                _ => Write(
                    [CLEAR_ALARM, ALARM_STATUS, 0x20][next(3) as usize],
                    next(2) as u32,
                ),
            };
            match thing {
                Write(offset, data) => clock.store(offset, W, data.into()).unwrap(),
                Pass(ns) => clock.pass(ns),
                Reset => clock.reset(),
            }
            account.does(thing, place);
            let offset = 4 * next(9);
            let found = (clock.load(offset, W).unwrap(), clock.line());
            let wanted = (account.reads(offset), account.line());
            assert_eq!(
                found, wanted,
                "round {round}, place {place}: {thing:?}, {offset:#x}"
            );
            rang += u32::from(account.came == place);
            waited += u32::from(account.due.is_some());
            high += u32::from(found.1);
        }
    }
    assert!(
        rang > 10_000 && waited > 30_000 && high > 20_000,
        "{rang} rang, {waited} waited, {high} levels"
    );
}
