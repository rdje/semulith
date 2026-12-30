//! The watchdog against its dossier's expected reads, against its table of registers, and against a second account of
//! its rules.
//!
//! The values come from the expectation files, which were derived from the product specification by hand. Only the
//! stimulus, prose there, is written here.
use super::*;
use crate::nrf52_bus::tests::{every_place, offset_of, replay};
use semulith_core::env::AccessWidth::W;

const REQUESTS: &str =
    include_str!("../../../../profiles/nrf52833-wdt-lab-v0/expectations/requests.expected.sexp");
const INTERRUPT: &str =
    include_str!("../../../../profiles/nrf52833-wdt-lab-v0/expectations/interrupt.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/nrf52833-wdt-lab-v0/registers.sexp");
/// The value of a request, as Table "RR[n]" of §6.34.4.10 has it.
const ASKS: u32 = 0x6E52_4635;

/// What a program or the slow clock does. A register goes by its name in the dossier.
enum Act {
    Store(&'static str, u32),
    Steps(u32),
}
use Act::{Steps, Store};

fn hold(file: &str, stimulus: &[&[Act]]) {
    replay(
        REGISTERS,
        file,
        &mut Watchdog::new(),
        stimulus,
        |watchdog, act| match act {
            Store(name, data) => {
                watchdog
                    .store(offset_of(REGISTERS, name), W, (*data).into())
                    .unwrap();
                None
            }
            Steps(count) => {
                let resets = (0..*count).filter(|_| watchdog.step(Doing::Runs)).count();
                Some(("reset", resets as u32))
            }
        },
    );
}

#[test]
fn two_requests_and_then_silence() {
    hold(
        REQUESTS,
        &[
            &[],
            &[
                Store("crv", 4),
                Store("rren", 0x81),
                Store("start", 1),
                Steps(4),
            ],
            &[Store("rr0", ASKS)],
            &[Store("rr7", ASKS), Steps(4)],
            &[Store("crv", 7), Steps(1)],
        ],
    );
}

#[test]
fn a_last_interrupt_before_the_reset() {
    hold(
        INTERRUPT,
        &[
            &[
                Store("intenset", 1),
                Store("crv", 16),
                Store("start", 1),
                Steps(17),
            ],
            &[Store("rr0", ASKS), Steps(1)],
            &[Steps(1)],
        ],
    );
}

#[test]
fn every_place_of_the_block() {
    every_place(REGISTERS, Watchdog::new);
}

#[test]
fn a_running_watchdog_needs_its_clock() {
    let mut watchdog = Watchdog::default();
    assert!(!watchdog.is_running());
    watchdog.start(START);
    assert!(watchdog.is_running());
}

/// The rules once more in another way: the moment of the end, counted in the steps that are no pause.
#[derive(Default)]
struct Second {
    /// The steps that count so far.
    now: u64,
    /// The step at which the counter is over, once the watchdog has been started.
    end: Option<u64>,
    /// Steps that are left between the event and the reset.
    last: u32,
    settings: [u32; 3],
    asked: Vec<usize>,
    event: bool,
    interrupts: bool,
}

impl Second {
    fn new() -> Self {
        Self {
            settings: [u32::MAX, 1, 1],
            ..Self::default()
        }
    }

    fn reload(&mut self) {
        self.end = Some(self.now + u64::from(self.settings[0]) + 1);
        self.asked.clear();
    }

    fn missing(&self) -> u32 {
        let is_missing = |n: &usize| self.settings[1] >> n & 1 != 0 && !self.asked.contains(n);
        (0..8).filter(is_missing).map(|n| 1 << n).sum()
    }

    fn asks(&mut self, register: usize) {
        if self.end.is_some() && self.missing() >> register & 1 != 0 {
            self.asked.push(register);
            if self.missing() == 0 {
                self.reload();
            }
        }
    }

    /// A step of the clock; whether the chip is reset.
    fn step(&mut self, doing: Doing) -> bool {
        if self.last != 0 {
            self.last -= 1;
            return self.last == 0;
        }
        let rests = match doing {
            Doing::Runs => false,
            Doing::Sleeps => !matches!(self.settings[2], 1 | 9),
            Doing::IsHalted => self.settings[2] < 8,
        };
        if rests || self.end.is_none() {
            return false;
        }
        self.now += 1;
        if self.end != Some(self.now) {
            return false;
        }
        self.event = true;
        self.last = if self.interrupts { 2 } else { 0 };
        !self.interrupts
    }
}

#[test]
fn twenty_thousand_steps_beside_a_second_account() {
    let mut seed = 0x5283_3034_u64;
    let mut next = move |below: u32| {
        seed = seed
            .wrapping_mul(0x5851_F42D_4C95_7F2D)
            .wrapping_add(0x1405_7B7E_F767_814F);
        (seed >> 33) as u32 % below
    };
    let (mut watchdog, mut second) = (Watchdog::new(), Second::new());
    let (mut resets, mut late, mut reloads) = (0, 0, 0);
    for step in 0..20_000 {
        let what = next(16);
        let mut store = |name: &str, data: u32| {
            watchdog
                .store(offset_of(REGISTERS, name), W, data.into())
                .unwrap();
        };
        match what {
            0 | 1 => {
                let which = next(3) as usize;
                let value = [
                    next(40),
                    next(4) | next(2) << 7,
                    [0, 1, 8, 9][next(4) as usize],
                ][which];
                store(
                    ["crv", "rren", "config"][which],
                    if which == 0 { value } else { value | 0xFF00 },
                );
                if second.end.is_none() {
                    second.settings[which] = value;
                }
            }
            2 => {
                if second.end.is_none() {
                    // The value after a reset would take a day and a half.
                    second.settings[0] = next(40);
                    store("crv", second.settings[0]);
                }
                store("start", 1);
                if second.end.is_none() {
                    second.reload();
                }
            }
            3..=7 => {
                let register = [0, 1, 7, next(8)][next(4) as usize];
                let is_one = next(8) != 0;
                store(
                    &format!("rr{register}"),
                    if is_one { ASKS } else { next(1 << 30) },
                );
                let end = second.end;
                if is_one {
                    second.asks(register as usize);
                }
                reloads += u32::from(end != second.end);
            }
            8 => {
                second.interrupts = next(2) == 0;
                store(
                    if second.interrupts {
                        "intenset"
                    } else {
                        "intenclr"
                    },
                    1,
                );
            }
            9 => {
                store("timeout", 0);
                second.event = false;
            }
            _ => {
                let doing =
                    [Doing::Runs, Doing::Runs, Doing::Sleeps, Doing::IsHalted][next(4) as usize];
                for _ in 0..1 + next(8) {
                    let wanted = second.step(doing);
                    late += u32::from(second.last == 2);
                    assert_eq!(watchdog.step(doing), wanted, "step {step}: the reset");
                    if wanted {
                        resets += 1;
                        assert_eq!(
                            watchdog.signals.kept(),
                            second.event.into(),
                            "step {step}: the event"
                        );
                        (watchdog, second) = (Watchdog::new(), Second::new());
                        break;
                    }
                }
            }
        }
        let place = format!("step {step}, act {what}");
        for (name, wanted) in [
            ("runstatus", second.end.is_some().into()),
            ("reqstatus", second.missing()),
            ("crv", second.settings[0]),
            ("rren", second.settings[1]),
            ("config", second.settings[2]),
            ("timeout", second.event.into()),
        ] {
            assert_eq!(
                watchdog.load(offset_of(REGISTERS, name), W),
                Ok(wanted.into()),
                "{place}: {name}"
            );
        }
        assert_eq!(
            watchdog.signals.is_requested(),
            second.event && second.interrupts,
            "{place}"
        );
    }
    assert!(
        resets > 200 && late > 50 && reloads > 200,
        "{resets} resets, {late} of them later, {reloads} reloads"
    );
}
