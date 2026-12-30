//! The contract checks of the prescaler, realized (`MCU-AVR.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::atmega328p_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the blocks that each break one of the contract's obligations.
//!
//! Where the data sheet leaves a point open, the examination holds the model to its own choice, which is not a
//! fact about the chip: the first line of each says so.
use super::*;
use crate::atmega328p_bus::tests::Fault;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};

mod wrong;
use wrong::{Bench, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-PRESCALER-MAP-POS",
        obligation: "OB-PRESCALER-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-PRESCALER-MAP-NEG",
        obligation: "OB-PRESCALER-MAP",
        evidence: Evidence::Refuses(map, Wrong::Elsewhere),
    },
    ContractCheck {
        id: "CHK-PRESCALER-ABSENT-BITS-POS",
        obligation: "OB-PRESCALER-ABSENT-BITS",
        evidence: Evidence::Keeps(absent_bits),
    },
    ContractCheck {
        id: "CHK-PRESCALER-ABSENT-BITS-NEG",
        obligation: "OB-PRESCALER-ABSENT-BITS",
        evidence: Evidence::Refuses(absent_bits, Wrong::Bus(Fault::KeepsAbsentBits)),
    },
    ContractCheck {
        id: "CHK-PRESCALER-SELECT-POS",
        obligation: "OB-PRESCALER-SELECT",
        evidence: Evidence::Keeps(select),
    },
    ContractCheck {
        id: "CHK-PRESCALER-SELECT-NEG",
        obligation: "OB-PRESCALER-SELECT",
        evidence: Evidence::Refuses(select, Wrong::ChoicesExchanged),
    },
    ContractCheck {
        id: "CHK-PRESCALER-STOP-POS",
        obligation: "OB-PRESCALER-STOP",
        evidence: Evidence::Keeps(stop),
    },
    ContractCheck {
        id: "CHK-PRESCALER-STOP-NEG",
        obligation: "OB-PRESCALER-STOP",
        evidence: Evidence::Refuses(stop, Wrong::ZeroIsEveryCycle),
    },
    ContractCheck {
        id: "CHK-PRESCALER-DIVIDE-POS",
        obligation: "OB-PRESCALER-DIVIDE",
        evidence: Evidence::Keeps(divide),
    },
    ContractCheck {
        id: "CHK-PRESCALER-DIVIDE-NEG",
        obligation: "OB-PRESCALER-DIVIDE",
        evidence: Evidence::Refuses(divide, Wrong::TakesTwiceAsLong),
    },
    ContractCheck {
        id: "CHK-PRESCALER-FREE-POS",
        obligation: "OB-PRESCALER-FREE",
        evidence: Evidence::Keeps(free),
    },
    ContractCheck {
        id: "CHK-PRESCALER-FREE-NEG",
        obligation: "OB-PRESCALER-FREE",
        evidence: Evidence::Refuses(free, Wrong::RunsWhenItIsUsed),
    },
    ContractCheck {
        id: "CHK-PRESCALER-PHASE-POS",
        obligation: "OB-PRESCALER-PHASE",
        evidence: Evidence::Keeps(phase),
    },
    ContractCheck {
        id: "CHK-PRESCALER-PHASE-NEG",
        obligation: "OB-PRESCALER-PHASE",
        evidence: Evidence::Refuses(phase, Wrong::BeginsHalfway),
    },
    ContractCheck {
        id: "CHK-PRESCALER-SET-BACK-POS",
        obligation: "OB-PRESCALER-SET-BACK",
        evidence: Evidence::Keeps(set_back),
    },
    ContractCheck {
        id: "CHK-PRESCALER-SET-BACK-NEG",
        obligation: "OB-PRESCALER-SET-BACK",
        evidence: Evidence::Refuses(set_back, Wrong::SetsNothingBack),
    },
    ContractCheck {
        id: "CHK-PRESCALER-CLEARS-ITSELF-POS",
        obligation: "OB-PRESCALER-CLEARS-ITSELF",
        evidence: Evidence::Keeps(clears_itself),
    },
    ContractCheck {
        id: "CHK-PRESCALER-CLEARS-ITSELF-NEG",
        obligation: "OB-PRESCALER-CLEARS-ITSELF",
        evidence: Evidence::Refuses(clears_itself, Wrong::BitsStay),
    },
    ContractCheck {
        id: "CHK-PRESCALER-HOLD-POS",
        obligation: "OB-PRESCALER-HOLD",
        evidence: Evidence::Keeps(hold),
    },
    ContractCheck {
        id: "CHK-PRESCALER-HOLD-NEG",
        obligation: "OB-PRESCALER-HOLD",
        evidence: Evidence::Refuses(hold, Wrong::HoldsNothing),
    },
    ContractCheck {
        id: "CHK-PRESCALER-RELEASE-POS",
        obligation: "OB-PRESCALER-RELEASE",
        evidence: Evidence::Keeps(release),
    },
    ContractCheck {
        id: "CHK-PRESCALER-RELEASE-NEG",
        obligation: "OB-PRESCALER-RELEASE",
        evidence: Evidence::Refuses(release, Wrong::StaysHeld),
    },
    ContractCheck {
        id: "CHK-PRESCALER-HOLD-DIRECT-POS",
        obligation: "OB-PRESCALER-HOLD-DIRECT",
        evidence: Evidence::Keeps(hold_direct),
    },
    ContractCheck {
        id: "CHK-PRESCALER-HOLD-DIRECT-NEG",
        obligation: "OB-PRESCALER-HOLD-DIRECT",
        evidence: Evidence::Refuses(hold_direct, Wrong::HoldsEveryClock),
    },
    ContractCheck {
        id: "CHK-PRESCALER-EXTERNAL-POS",
        obligation: "OB-PRESCALER-EXTERNAL",
        evidence: Evidence::Keeps(external),
    },
    ContractCheck {
        id: "CHK-PRESCALER-EXTERNAL-NEG",
        obligation: "OB-PRESCALER-EXTERNAL",
        evidence: Evidence::Refuses(external, Wrong::EdgesExchanged),
    },
    ContractCheck {
        id: "CHK-PRESCALER-EXTERNAL-TIME-POS",
        obligation: "OB-PRESCALER-EXTERNAL-TIME",
        evidence: Evidence::Keeps(external_time),
    },
    ContractCheck {
        id: "CHK-PRESCALER-EXTERNAL-TIME-NEG",
        obligation: "OB-PRESCALER-EXTERNAL-TIME",
        evidence: Evidence::Refuses(external_time, Wrong::EdgesCountAtOnce),
    },
    ContractCheck {
        id: "CHK-PRESCALER-SHORT-PULSE-POS",
        obligation: "OB-PRESCALER-SHORT-PULSE",
        evidence: Evidence::Keeps(short_pulse),
    },
    ContractCheck {
        id: "CHK-PRESCALER-SHORT-PULSE-NEG",
        obligation: "OB-PRESCALER-SHORT-PULSE",
        evidence: Evidence::Refuses(short_pulse, Wrong::SeesShortPulses),
    },
    ContractCheck {
        id: "CHK-PRESCALER-TIMER-2-POS",
        obligation: "OB-PRESCALER-TIMER-2",
        evidence: Evidence::Keeps(timer_2),
    },
    ContractCheck {
        id: "CHK-PRESCALER-TIMER-2-NEG",
        obligation: "OB-PRESCALER-TIMER-2",
        evidence: Evidence::Refuses(timer_2, Wrong::ForgetsTimer2),
    },
    ContractCheck {
        id: "CHK-PRESCALER-TIMER-2-APART-POS",
        obligation: "OB-PRESCALER-TIMER-2-APART",
        evidence: Evidence::Keeps(timer_2_apart),
    },
    ContractCheck {
        id: "CHK-PRESCALER-TIMER-2-APART-NEG",
        obligation: "OB-PRESCALER-TIMER-2-APART",
        evidence: Evidence::Refuses(timer_2_apart, Wrong::DoesNotWaitForTimer2),
    },
    ContractCheck {
        id: "CHK-PRESCALER-RESET-POS",
        obligation: "OB-PRESCALER-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-PRESCALER-RESET-NEG",
        obligation: "OB-PRESCALER-RESET",
        evidence: Evidence::Refuses(reset, Wrong::StaysHeldAfterAReset),
    },
];

impl Bench {
    /// The two timers have chosen these clocks.
    fn with(wrong: Option<Wrong>, choices: [u8; 2]) -> Self {
        let mut bench = Self::new(wrong);
        bench.block.choices = choices;
        bench
    }

    /// Hold the number of times that each timer counts in so many cycles.
    fn counts(&mut self, cycles: u32, wanted: [u32; 2], why: &str) -> Result<(), String> {
        self.block.counts = [0; 2];
        (0..cycles).for_each(|_| self.block.cycle());
        let found = self.block.counts;
        held(found == wanted, || {
            format!("{why}: the timers count {found:?} times, not {wanted:?}")
        })
    }

    /// The number of cycles until timer 0 counts.
    fn first(&mut self) -> u32 {
        self.block.counts = [0; 2];
        (1..=2048)
            .find(|_| {
                self.block.cycle();
                self.block.counts[0] != 0
            })
            .unwrap_or(0)
    }

    /// Hold how often the prescaler of timer 2 has been set back.
    fn resets(&self, wanted: u32, why: &str) -> Result<(), String> {
        let found = self.block.resets;
        held(found == wanted, || {
            format!("{why}: set back {found} times, not {wanted}")
        })
    }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(0x43, 0x83)?;
    bench.reads(0x43, 0x83, "all three bits")
}

fn absent_bits(wrong: Option<Wrong>) -> Result<(), String> {
    Bench::new(wrong).has_no_absent_bits()
}

fn select(wrong: Option<Wrong>) -> Result<(), String> {
    for (choice, wanted) in [
        (0, 0),
        (1, 1024),
        (2, 128),
        (3, 16),
        (4, 4),
        (5, 1),
        (6, 2),
        (7, 3),
    ] {
        for choices in [[choice, 0], [0, choice]] {
            let mut bench = Bench::with(wrong, choices);
            // Three rising edges, and two falling ones.
            for pins in [0b11, 0, 0b11, 0, 0b11] {
                bench.block.connect(pins);
                (0..3).for_each(|_| bench.block.cycle());
            }
            (0..1009).for_each(|_| bench.block.cycle());
            let sum = bench.block.counts[0] + bench.block.counts[1];
            held(sum == wanted, || {
                format!("the choice {choice} counts {sum} times, not {wanted}")
            })?;
        }
    }
    Ok(())
}

fn stop(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, [0, 0]);
    bench.block.connect(0b11);
    bench.counts(5000, [0, 0], "nothing chosen")
}

fn divide(wrong: Option<Wrong>) -> Result<(), String> {
    Bench::with(wrong, [2, 3]).counts(64 * 5, [40, 5], "8 and 64")?;
    Bench::with(wrong, [4, 5]).counts(1024 * 3, [12, 3], "256 and 1024")
}

fn free(wrong: Option<Wrong>) -> Result<(), String> {
    let mut seen = Vec::new();
    for idle in 0..8 {
        let mut bench = Bench::new(wrong);
        bench.counts(idle, [0, 0], "nothing chosen")?;
        bench.block.choices = [2, 0];
        let first = bench.first();
        held((1..=9).contains(&first), || {
            format!("the first clock comes after {first} cycles")
        })?;
        seen.push(first);
    }
    seen.sort_unstable();
    seen.dedup();
    held(seen.len() == 8, || {
        format!("the idle time makes no difference: {seen:?}")
    })
}

/// The choice: after a whole period.
fn phase(wrong: Option<Wrong>) -> Result<(), String> {
    for (choice, period) in [(2, 8), (3, 64), (4, 256), (5, 1024)] {
        let mut bench = Bench::with(wrong, [choice, 0]);
        let first = bench.first();
        held(first == period, || {
            format!("after a reset the first clock comes after {first} cycles")
        })?;
        bench.counts(5, [0, 0], "in between")?;
        bench.store(GTCCR, TIMERS_0_1)?;
        let first = bench.first();
        held(first == period, || {
            format!("set back, the first clock comes after {first} cycles")
        })?;
    }
    Ok(())
}

fn set_back(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, [3, 3]);
    for _ in 0..5 {
        bench.counts(40, [0, 0], "never 64 cycles in a row")?;
        bench.store(GTCCR, TIMERS_0_1)?;
    }
    bench.counts(64, [1, 1], "a whole period")
}

fn clears_itself(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for bits in [TIMERS_0_1, TIMER_2, TIMERS_0_1 | TIMER_2] {
        bench.store(GTCCR, bits)?;
        bench.reads(GTCCR, 0, "at once")?;
    }
    Ok(())
}

fn hold(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, [2, 3]);
    bench.store(GTCCR, HOLD | TIMERS_0_1)?;
    bench.reads(GTCCR, HOLD | TIMERS_0_1, "held")?;
    bench.counts(500, [0, 0], "held")?;
    bench.store(GTCCR, HOLD)?;
    bench.reads(GTCCR, HOLD, "TSM alone")?;
    bench.counts(64, [8, 1], "nothing is held")?;
    bench.store(GTCCR, HOLD | TIMER_2)?;
    bench.reads(GTCCR, HOLD | TIMER_2, "timer 2 is")?;
    bench.counts(64, [8, 1], "the other two run on")
}

fn release(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, [2, 2]);
    bench.store(GTCCR, HOLD | TIMER_2 | TIMERS_0_1)?;
    bench.counts(21, [0, 0], "held")?;
    bench.store(GTCCR, 0)?;
    bench.reads(GTCCR, 0, "all bits")?;
    bench.counts(80, [10, 10], "both together")
}

/// The choice: it goes on.
fn hold_direct(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, [1, 7]);
    bench.store(GTCCR, HOLD | TIMERS_0_1)?;
    bench.block.connect(0b10);
    bench.counts(5, [5, 1], "without the prescaler")
}

fn external(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, [6, 7]);
    bench.block.connect(0b11);
    bench.counts(5, [0, 1], "up")?;
    bench.block.connect(0);
    bench.counts(5, [1, 0], "down")?;
    bench.block.connect(0b01);
    bench.counts(5, [0, 0], "T0 up, which is not chosen")?;
    bench.block.connect(0b10);
    bench.counts(5, [1, 1], "T0 down and T1 up")
}

fn external_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, [7, 6]);
    bench.block.connect(0b11);
    for count in [0, 0, 1, 0] {
        bench.counts(1, [count, 0], "one cycle after the other, up")?;
    }
    bench.block.connect(0);
    for count in [0, 0, 1, 0] {
        bench.counts(1, [0, count], "and down")?;
    }
    Ok(())
}

/// The choice: it is seen if the clock samples it.
fn short_pulse(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, [7, 7]);
    bench.block.connect(0b11);
    bench.block.connect(0);
    bench.counts(6, [0, 0], "over before the end of the cycle")
}

fn timer_2(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(GTCCR, TIMERS_0_1)?;
    bench.resets(0, "another bit")?;
    bench.store(GTCCR, TIMER_2)?;
    bench.counts(9, [0, 0], "nothing chosen")?;
    bench.resets(1, "once")
}

fn timer_2_apart(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.block.block.set_timer2_apart(true);
    bench.store(GTCCR, TIMER_2)?;
    bench.counts(9, [0, 0], "nothing chosen")?;
    bench.reads(GTCCR, TIMER_2, "the slow clock has not come")?;
    bench.block.block.timer2_was_reset();
    bench.reads(GTCCR, 0, "it has")?;
    bench.store(GTCCR, HOLD | TIMER_2)?;
    bench.block.block.timer2_was_reset();
    bench.reads(GTCCR, HOLD | TIMER_2, "with TSM the bit stays")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, [2, 0]);
    bench.store(GTCCR, HOLD | TIMER_2 | TIMERS_0_1)?;
    bench.block.reset();
    bench.reads(GTCCR, 0, "after a reset")?;
    bench.counts(8, [1, 0], "nothing is held")
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/atmega328p-prescaler-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
