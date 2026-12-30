//! The contract checks of the analog comparator, realized (`MCU-AVR.2`).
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
        id: "CHK-COMPARATOR-MAP-POS",
        obligation: "OB-COMPARATOR-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-MAP-NEG",
        obligation: "OB-COMPARATOR-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-ABSENT-BITS-POS",
        obligation: "OB-COMPARATOR-ABSENT-BITS",
        evidence: Evidence::Keeps(absent_bits),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-ABSENT-BITS-NEG",
        obligation: "OB-COMPARATOR-ABSENT-BITS",
        evidence: Evidence::Refuses(absent_bits, Wrong::Bus(Fault::KeepsAbsentBits)),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-READ-ONLY-POS",
        obligation: "OB-COMPARATOR-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-READ-ONLY-NEG",
        obligation: "OB-COMPARATOR-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-OUTPUT-POS",
        obligation: "OB-COMPARATOR-OUTPUT",
        evidence: Evidence::Keeps(output),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-OUTPUT-NEG",
        obligation: "OB-COMPARATOR-OUTPUT",
        evidence: Evidence::Refuses(output, Wrong::TheOtherWayRound),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-EXACT-POS",
        obligation: "OB-COMPARATOR-EXACT",
        evidence: Evidence::Keeps(exact),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-EXACT-NEG",
        obligation: "OB-COMPARATOR-EXACT",
        evidence: Evidence::Refuses(exact, Wrong::NeedsTenMillivolts),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-DELAY-POS",
        obligation: "OB-COMPARATOR-DELAY",
        evidence: Evidence::Keeps(delay),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-DELAY-NEG",
        obligation: "OB-COMPARATOR-DELAY",
        evidence: Evidence::Refuses(delay, Wrong::OneStage),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-REFERENCE-POS",
        obligation: "OB-COMPARATOR-REFERENCE",
        evidence: Evidence::Keeps(reference),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-REFERENCE-NEG",
        obligation: "OB-COMPARATOR-REFERENCE",
        evidence: Evidence::Refuses(reference, Wrong::ReferenceTakesTheOtherPlace),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-OFF-POS",
        obligation: "OB-COMPARATOR-OFF",
        evidence: Evidence::Keeps(off),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-OFF-NEG",
        obligation: "OB-COMPARATOR-OFF",
        evidence: Evidence::Refuses(off, Wrong::NeverOff),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-OFF-OUTPUT-POS",
        obligation: "OB-COMPARATOR-OFF-OUTPUT",
        evidence: Evidence::Keeps(off_output),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-OFF-OUTPUT-NEG",
        obligation: "OB-COMPARATOR-OFF-OUTPUT",
        evidence: Evidence::Refuses(off_output, Wrong::OffIsHigh),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-EVENT-POS",
        obligation: "OB-COMPARATOR-EVENT",
        evidence: Evidence::Keeps(event),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-EVENT-NEG",
        obligation: "OB-COMPARATOR-EVENT",
        evidence: Evidence::Refuses(event, Wrong::EdgesExchanged),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-MODE-RESERVED-POS",
        obligation: "OB-COMPARATOR-MODE-RESERVED",
        evidence: Evidence::Keeps(mode_reserved),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-MODE-RESERVED-NEG",
        obligation: "OB-COMPARATOR-MODE-RESERVED",
        evidence: Evidence::Refuses(mode_reserved, Wrong::ReservedIsEveryChange),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-FLAG-TIME-POS",
        obligation: "OB-COMPARATOR-FLAG-TIME",
        evidence: Evidence::Keeps(flag_time),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-FLAG-TIME-NEG",
        obligation: "OB-COMPARATOR-FLAG-TIME",
        evidence: Evidence::Refuses(flag_time, Wrong::EventBeforeTheStages),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-FLAG-CLEAR-POS",
        obligation: "OB-COMPARATOR-FLAG-CLEAR",
        evidence: Evidence::Keeps(flag_clear),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-FLAG-CLEAR-NEG",
        obligation: "OB-COMPARATOR-FLAG-CLEAR",
        evidence: Evidence::Refuses(flag_clear, Wrong::FlagStaysWithAOne),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-FLAG-TOGETHER-POS",
        obligation: "OB-COMPARATOR-FLAG-TOGETHER",
        evidence: Evidence::Keeps(flag_together),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-FLAG-TOGETHER-NEG",
        obligation: "OB-COMPARATOR-FLAG-TOGETHER",
        evidence: Evidence::Refuses(flag_together, Wrong::StoreWinsAgainstTheEvent),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-CHANGE-POS",
        obligation: "OB-COMPARATOR-CHANGE",
        evidence: Evidence::Keeps(change),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-CHANGE-NEG",
        obligation: "OB-COMPARATOR-CHANGE",
        evidence: Evidence::Refuses(change, Wrong::AnotherModeIsAnEvent),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-INTERRUPT-POS",
        obligation: "OB-COMPARATOR-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-INTERRUPT-NEG",
        obligation: "OB-COMPARATOR-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::AsksWithoutAcie),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-CAPTURE-POS",
        obligation: "OB-COMPARATOR-CAPTURE",
        evidence: Evidence::Keeps(capture),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-CAPTURE-NEG",
        obligation: "OB-COMPARATOR-CAPTURE",
        evidence: Evidence::Refuses(capture, Wrong::TimerGetsTheLateOutput),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-CUT-OFF-POS",
        obligation: "OB-COMPARATOR-CUT-OFF",
        evidence: Evidence::Keeps(cut_off),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-CUT-OFF-NEG",
        obligation: "OB-COMPARATOR-CUT-OFF",
        evidence: Evidence::Refuses(cut_off, Wrong::CutsTheOtherPin),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-RESET-POS",
        obligation: "OB-COMPARATOR-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-RESET-NEG",
        obligation: "OB-COMPARATOR-RESET",
        evidence: Evidence::Refuses(reset, Wrong::ControlSurvivesAReset),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-START-POS",
        obligation: "OB-COMPARATOR-START",
        evidence: Evidence::Keeps(start),
    },
    ContractCheck {
        id: "CHK-COMPARATOR-START-NEG",
        obligation: "OB-COMPARATOR-START",
        evidence: Evidence::Refuses(start, Wrong::FirstValueIsAnEvent),
    },
];

fn same<T: PartialEq + std::fmt::Debug>(found: T, wanted: T, why: &str) -> Result<(), String> {
    held(found == wanted, || {
        format!("{why}: {found:?}, not {wanted:?}")
    })
}

impl Bench {
    /// AIN0 is higher than AIN1, or lower, for so many cycles.
    fn higher(&mut self, is_higher: bool, cycles: u32) {
        self.block.now.minus = 2_000_000;
        self.block.now.plus = if is_higher { 3_000_000 } else { 1_000_000 };
        (0..cycles).for_each(|_| self.block.cycle());
    }

    fn output(&mut self) -> Result<bool, String> {
        Ok(self.load(ACSR)? & OUTPUT != 0)
    }

    fn event(&mut self) -> Result<bool, String> {
        Ok(self.load(ACSR)? & EVENT != 0)
    }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.higher(false, 3);
    bench.store(ACSR, 0x4F & !REFERENCE)?;
    bench.store(DIDR1, 1)?;
    bench.reads(ACSR, 0x0F, "ACSR")?;
    bench.reads(DIDR1, 1, "DIDR1")
}

fn absent_bits(wrong: Option<Wrong>) -> Result<(), String> {
    Bench::new(wrong).has_no_absent_bits()
}

fn read_only(wrong: Option<Wrong>) -> Result<(), String> {
    Bench::new(wrong).ignores_a_store_to_what_is_read_only()
}

fn output(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for (plus, minus, wanted) in [
        (5_000_000, 0, true),
        (0, 5_000_000, false),
        (2_520_000, 2_500_000, true),
        (2_500_000, 2_520_000, false),
    ] {
        (bench.block.now.plus, bench.block.now.minus) = (plus, minus);
        (0..3).for_each(|_| bench.block.cycle());
        same(bench.output()?, wanted, &format!("{plus} against {minus}"))?;
    }
    Ok(())
}

/// The choice: it has none.
fn exact(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for (plus, wanted) in [(2_500_001, true), (2_500_000, false), (2_499_999, false)] {
        (bench.block.now.plus, bench.block.now.minus) = (plus, 2_500_000);
        (0..3).for_each(|_| bench.block.cycle());
        same(bench.output()?, wanted, &format!("{plus} against 2500000"))?;
    }
    Ok(())
}

fn delay(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.higher(false, 3);
    for is_higher in [true, false] {
        bench.higher(is_higher, 1);
        same(bench.output()?, !is_higher, "after one edge")?;
        bench.higher(is_higher, 1);
        same(bench.output()?, is_higher, "after two edges")?;
    }
    Ok(())
}

fn reference(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(ACSR, REFERENCE)?;
    for (minus, wanted) in [(1_000_000, true), (1_200_000, false)] {
        for plus in [0, 5_000_000] {
            (bench.block.now.plus, bench.block.now.minus) = (plus, minus);
            (0..3).for_each(|_| bench.block.cycle());
            same(
                bench.output()?,
                wanted,
                &format!("1.1 V against {minus}, with {plus} at AIN0"),
            )?;
        }
    }
    Ok(())
}

fn off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.higher(false, 3);
    bench.store(ACSR, DISABLE)?;
    bench.higher(false, 3);
    let before = bench.output()?;
    bench.higher(true, 3);
    same(bench.output()?, before, "another voltage")?;
    bench.store(ACSR, 0)?;
    bench.higher(true, 2);
    same(bench.output()?, true, "it has power again")
}

/// The choice: 0.
fn off_output(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.higher(true, 3);
    bench.store(ACSR, DISABLE)?;
    bench.higher(true, 2);
    same(bench.output()?, false, "without power")
}

fn event(wrong: Option<Wrong>) -> Result<(), String> {
    for (mode, at_rise, at_fall) in [(0, true, true), (2, false, true), (3, true, false)] {
        let mut bench = Bench::new(wrong);
        bench.higher(false, 3);
        bench.store(ACSR, mode)?;
        for (is_higher, wanted) in [(true, at_rise), (false, at_fall)] {
            bench.higher(is_higher, 4);
            same(
                bench.event()?,
                wanted,
                &format!("ACIS at {mode}, to {is_higher}"),
            )?;
            bench.store(ACSR, mode | EVENT)?;
        }
        bench.higher(false, 20);
        same(bench.event()?, false, "no change")?;
    }
    Ok(())
}

/// The choice: none.
fn mode_reserved(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(ACSR, 1)?;
    bench.higher(true, 4);
    bench.higher(false, 4);
    same(bench.event()?, false, "both changes")
}

/// The choice: together.
fn flag_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.higher(false, 3);
    bench.higher(true, 1);
    same(bench.event()?, false, "the first stage")?;
    bench.higher(true, 1);
    same(bench.event()?, true, "ACO")
}

fn flag_clear(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.higher(false, 3);
    bench.higher(true, 4);
    bench.store(ACSR, 0)?;
    same(bench.event()?, true, "a zero leaves it")?;
    bench.store(ACSR, EVENT)?;
    same(bench.event()?, false, "a one clears it")?;
    bench.higher(false, 4);
    same(bench.event()?, true, "one more change")?;
    bench.block.comparator.taken();
    same(bench.event()?, false, "the interrupt clears it")
}

/// The choice: it is.
fn flag_together(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.higher(false, 3);
    bench.higher(true, 1);
    bench.store(ACSR, EVENT)?;
    same(bench.event()?, true, "the store and the event")
}

/// The choice: it does not.
fn change(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.higher(true, 3);
    for mode in [3, 2, 0, 3, 1, 2] {
        bench.store(ACSR, mode)?;
        bench.higher(true, 2);
        same(bench.event()?, false, &format!("ACIS becomes {mode}"))?;
    }
    Ok(())
}

fn interrupt(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.higher(false, 3);
    bench.higher(true, 4);
    same(bench.block.requests(), false, "ACIE is 0")?;
    bench.store(ACSR, INTERRUPTS)?;
    same(bench.block.requests(), true, "ACIE is 1")?;
    bench.store(ACSR, INTERRUPTS | EVENT)?;
    same(bench.block.requests(), false, "ACI is 0")
}

fn capture(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.higher(false, 3);
    same(bench.block.captures(), None, "ACIC is 0")?;
    bench.store(ACSR, CAPTURES)?;
    same(bench.block.captures(), Some(false), "ACIC is 1")?;
    bench.higher(true, 1);
    same(bench.block.captures(), Some(true), "in the first cycle")
}

fn cut_off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for (value, wanted) in [
        (0, [false, false]),
        (1, [true, false]),
        (2, [false, true]),
        (3, [true, true]),
    ] {
        bench.store(DIDR1, value)?;
        same(bench.block.cuts_off(), wanted, &format!("DIDR1 at {value}"))?;
    }
    Ok(())
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.higher(false, 3);
    bench.higher(true, 3);
    bench.higher(false, 3);
    bench.store(ACSR, 0x4F)?;
    bench.store(DIDR1, 3)?;
    bench.block.reset();
    bench.reads(ACSR, 0, "ACSR")?;
    bench.reads(DIDR1, 0, "DIDR1")
}

/// The choice: nothing, and ACO has it at once.
fn start(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.higher(true, 1);
    bench.reads(ACSR, OUTPUT, "the first cycle")?;
    bench.higher(true, 3);
    bench.reads(ACSR, OUTPUT, "a little later")?;
    bench.block.reset();
    bench.higher(true, 4);
    bench.reads(ACSR, OUTPUT, "after a reset")
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/atmega328p-comparator-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
