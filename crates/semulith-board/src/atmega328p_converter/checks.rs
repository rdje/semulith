//! The contract checks of the analog-to-digital converter, realized (`MCU-AVR.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::atmega328p_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the blocks that each break one of the contract's obligations.
//!
//! Where the data sheet leaves a point open, the examination holds the model to its own choice, which is not a
//! fact about the chip: the first line of each says so.
//!
//! The pin AREF has 5.12 V, so that a step is 5 mV.
use super::*;
use crate::atmega328p_bus::tests::Fault;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};

mod wrong;
use wrong::{Bench, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-CONVERTER-MAP-POS",
        obligation: "OB-CONVERTER-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-CONVERTER-MAP-NEG",
        obligation: "OB-CONVERTER-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-CONVERTER-ABSENT-BITS-POS",
        obligation: "OB-CONVERTER-ABSENT-BITS",
        evidence: Evidence::Keeps(absent_bits),
    },
    ContractCheck {
        id: "CHK-CONVERTER-ABSENT-BITS-NEG",
        obligation: "OB-CONVERTER-ABSENT-BITS",
        evidence: Evidence::Refuses(absent_bits, Wrong::Bus(Fault::KeepsAbsentBits)),
    },
    ContractCheck {
        id: "CHK-CONVERTER-RESULT-POS",
        obligation: "OB-CONVERTER-RESULT",
        evidence: Evidence::Keeps(result),
    },
    ContractCheck {
        id: "CHK-CONVERTER-RESULT-NEG",
        obligation: "OB-CONVERTER-RESULT",
        evidence: Evidence::Refuses(result, Wrong::StepsOf1023),
    },
    ContractCheck {
        id: "CHK-CONVERTER-EXACT-POS",
        obligation: "OB-CONVERTER-EXACT",
        evidence: Evidence::Keeps(exact),
    },
    ContractCheck {
        id: "CHK-CONVERTER-EXACT-NEG",
        obligation: "OB-CONVERTER-EXACT",
        evidence: Evidence::Refuses(exact, Wrong::RoundsToTheNearest),
    },
    ContractCheck {
        id: "CHK-CONVERTER-ABOVE-POS",
        obligation: "OB-CONVERTER-ABOVE",
        evidence: Evidence::Keeps(above),
    },
    ContractCheck {
        id: "CHK-CONVERTER-ABOVE-NEG",
        obligation: "OB-CONVERTER-ABOVE",
        evidence: Evidence::Refuses(above, Wrong::AboveBeginsAgain),
    },
    ContractCheck {
        id: "CHK-CONVERTER-CHANNEL-POS",
        obligation: "OB-CONVERTER-CHANNEL",
        evidence: Evidence::Keeps(channel),
    },
    ContractCheck {
        id: "CHK-CONVERTER-CHANNEL-NEG",
        obligation: "OB-CONVERTER-CHANNEL",
        evidence: Evidence::Refuses(channel, Wrong::LastTwoExchanged),
    },
    ContractCheck {
        id: "CHK-CONVERTER-CHANNEL-RESERVED-POS",
        obligation: "OB-CONVERTER-CHANNEL-RESERVED",
        evidence: Evidence::Keeps(channel_reserved),
    },
    ContractCheck {
        id: "CHK-CONVERTER-CHANNEL-RESERVED-NEG",
        obligation: "OB-CONVERTER-CHANNEL-RESERVED",
        evidence: Evidence::Refuses(channel_reserved, Wrong::ReservedIsTheSensor),
    },
    ContractCheck {
        id: "CHK-CONVERTER-REFERENCE-POS",
        obligation: "OB-CONVERTER-REFERENCE",
        evidence: Evidence::Keeps(reference),
    },
    ContractCheck {
        id: "CHK-CONVERTER-REFERENCE-NEG",
        obligation: "OB-CONVERTER-REFERENCE",
        evidence: Evidence::Refuses(reference, Wrong::SupplyAndPinExchanged),
    },
    ContractCheck {
        id: "CHK-CONVERTER-REFERENCE-RESERVED-POS",
        obligation: "OB-CONVERTER-REFERENCE-RESERVED",
        evidence: Evidence::Keeps(reference_reserved),
    },
    ContractCheck {
        id: "CHK-CONVERTER-REFERENCE-RESERVED-NEG",
        obligation: "OB-CONVERTER-REFERENCE-RESERVED",
        evidence: Evidence::Refuses(reference_reserved, Wrong::ReservedIsTheSupply),
    },
    ContractCheck {
        id: "CHK-CONVERTER-ADJUST-POS",
        obligation: "OB-CONVERTER-ADJUST",
        evidence: Evidence::Keeps(adjust),
    },
    ContractCheck {
        id: "CHK-CONVERTER-ADJUST-NEG",
        obligation: "OB-CONVERTER-ADJUST",
        evidence: Evidence::Refuses(adjust, Wrong::AlwaysToTheRight),
    },
    ContractCheck {
        id: "CHK-CONVERTER-CLOCK-POS",
        obligation: "OB-CONVERTER-CLOCK",
        evidence: Evidence::Keeps(clock),
    },
    ContractCheck {
        id: "CHK-CONVERTER-CLOCK-NEG",
        obligation: "OB-CONVERTER-CLOCK",
        evidence: Evidence::Refuses(clock, Wrong::ClockIsTwiceAsFast),
    },
    ContractCheck {
        id: "CHK-CONVERTER-CLOCK-PHASE-POS",
        obligation: "OB-CONVERTER-CLOCK-PHASE",
        evidence: Evidence::Keeps(clock_phase),
    },
    ContractCheck {
        id: "CHK-CONVERTER-CLOCK-PHASE-NEG",
        obligation: "OB-CONVERTER-CLOCK-PHASE",
        evidence: Evidence::Refuses(clock_phase, Wrong::RisesAPeriodLater),
    },
    ContractCheck {
        id: "CHK-CONVERTER-START-POS",
        obligation: "OB-CONVERTER-START",
        evidence: Evidence::Keeps(start),
    },
    ContractCheck {
        id: "CHK-CONVERTER-START-NEG",
        obligation: "OB-CONVERTER-START",
        evidence: Evidence::Refuses(start, Wrong::StartsAtOnce),
    },
    ContractCheck {
        id: "CHK-CONVERTER-TIME-POS",
        obligation: "OB-CONVERTER-TIME",
        evidence: Evidence::Keeps(time),
    },
    ContractCheck {
        id: "CHK-CONVERTER-TIME-NEG",
        obligation: "OB-CONVERTER-TIME",
        evidence: Evidence::Refuses(time, Wrong::TakesAPeriodLess),
    },
    ContractCheck {
        id: "CHK-CONVERTER-SAMPLE-POS",
        obligation: "OB-CONVERTER-SAMPLE",
        evidence: Evidence::Keeps(sample),
    },
    ContractCheck {
        id: "CHK-CONVERTER-SAMPLE-NEG",
        obligation: "OB-CONVERTER-SAMPLE",
        evidence: Evidence::Refuses(sample, Wrong::TakesTheLastVoltage),
    },
    ContractCheck {
        id: "CHK-CONVERTER-FIRST-POS",
        obligation: "OB-CONVERTER-FIRST",
        evidence: Evidence::Keeps(first),
    },
    ContractCheck {
        id: "CHK-CONVERTER-FIRST-NEG",
        obligation: "OB-CONVERTER-FIRST",
        evidence: Evidence::Refuses(first, Wrong::FirstIsAsTheOthers),
    },
    ContractCheck {
        id: "CHK-CONVERTER-COMPLETE-POS",
        obligation: "OB-CONVERTER-COMPLETE",
        evidence: Evidence::Keeps(complete),
    },
    ContractCheck {
        id: "CHK-CONVERTER-COMPLETE-NEG",
        obligation: "OB-CONVERTER-COMPLETE",
        evidence: Evidence::Refuses(complete, Wrong::NoFlagAtTheEnd),
    },
    ContractCheck {
        id: "CHK-CONVERTER-FLAG-CLEAR-POS",
        obligation: "OB-CONVERTER-FLAG-CLEAR",
        evidence: Evidence::Keeps(flag_clear),
    },
    ContractCheck {
        id: "CHK-CONVERTER-FLAG-CLEAR-NEG",
        obligation: "OB-CONVERTER-FLAG-CLEAR",
        evidence: Evidence::Refuses(flag_clear, Wrong::FlagStaysWithAOne),
    },
    ContractCheck {
        id: "CHK-CONVERTER-FLAG-TOGETHER-POS",
        obligation: "OB-CONVERTER-FLAG-TOGETHER",
        evidence: Evidence::Keeps(flag_together),
    },
    ContractCheck {
        id: "CHK-CONVERTER-FLAG-TOGETHER-NEG",
        obligation: "OB-CONVERTER-FLAG-TOGETHER",
        evidence: Evidence::Refuses(flag_together, Wrong::StoreWinsAgainstTheEnd),
    },
    ContractCheck {
        id: "CHK-CONVERTER-INTERRUPT-POS",
        obligation: "OB-CONVERTER-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-CONVERTER-INTERRUPT-NEG",
        obligation: "OB-CONVERTER-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::AsksWithoutAdie),
    },
    ContractCheck {
        id: "CHK-CONVERTER-LOCK-POS",
        obligation: "OB-CONVERTER-LOCK",
        evidence: Evidence::Keeps(lock),
    },
    ContractCheck {
        id: "CHK-CONVERTER-LOCK-NEG",
        obligation: "OB-CONVERTER-LOCK",
        evidence: Evidence::Refuses(lock, Wrong::ChannelChangesAtOnce),
    },
    ContractCheck {
        id: "CHK-CONVERTER-BLOCK-POS",
        obligation: "OB-CONVERTER-BLOCK",
        evidence: Evidence::Keeps(block),
    },
    ContractCheck {
        id: "CHK-CONVERTER-BLOCK-NEG",
        obligation: "OB-CONVERTER-BLOCK",
        evidence: Evidence::Refuses(block, Wrong::NothingIsBlocked),
    },
    ContractCheck {
        id: "CHK-CONVERTER-OFF-POS",
        obligation: "OB-CONVERTER-OFF",
        evidence: Evidence::Keeps(off),
    },
    ContractCheck {
        id: "CHK-CONVERTER-OFF-NEG",
        obligation: "OB-CONVERTER-OFF",
        evidence: Evidence::Refuses(off, Wrong::GoesOnWhileOff),
    },
    ContractCheck {
        id: "CHK-CONVERTER-START-OFF-POS",
        obligation: "OB-CONVERTER-START-OFF",
        evidence: Evidence::Keeps(start_off),
    },
    ContractCheck {
        id: "CHK-CONVERTER-START-OFF-NEG",
        obligation: "OB-CONVERTER-START-OFF",
        evidence: Evidence::Refuses(start_off, Wrong::StartWaitsForPower),
    },
    ContractCheck {
        id: "CHK-CONVERTER-START-ZERO-POS",
        obligation: "OB-CONVERTER-START-ZERO",
        evidence: Evidence::Keeps(start_zero),
    },
    ContractCheck {
        id: "CHK-CONVERTER-START-ZERO-NEG",
        obligation: "OB-CONVERTER-START-ZERO",
        evidence: Evidence::Refuses(start_zero, Wrong::ZeroEndsTheConversion),
    },
    ContractCheck {
        id: "CHK-CONVERTER-START-AGAIN-POS",
        obligation: "OB-CONVERTER-START-AGAIN",
        evidence: Evidence::Keeps(start_again),
    },
    ContractCheck {
        id: "CHK-CONVERTER-START-AGAIN-NEG",
        obligation: "OB-CONVERTER-START-AGAIN",
        evidence: Evidence::Refuses(start_again, Wrong::SecondStartBeginsAnew),
    },
    ContractCheck {
        id: "CHK-CONVERTER-FREE-POS",
        obligation: "OB-CONVERTER-FREE",
        evidence: Evidence::Keeps(free),
    },
    ContractCheck {
        id: "CHK-CONVERTER-FREE-NEG",
        obligation: "OB-CONVERTER-FREE",
        evidence: Evidence::Refuses(free, Wrong::FreeStopsAfterOne),
    },
    ContractCheck {
        id: "CHK-CONVERTER-TRIGGER-POS",
        obligation: "OB-CONVERTER-TRIGGER",
        evidence: Evidence::Keeps(trigger),
    },
    ContractCheck {
        id: "CHK-CONVERTER-TRIGGER-NEG",
        obligation: "OB-CONVERTER-TRIGGER",
        evidence: Evidence::Refuses(trigger, Wrong::SourcesAreShifted),
    },
    ContractCheck {
        id: "CHK-CONVERTER-TRIGGER-EDGE-POS",
        obligation: "OB-CONVERTER-TRIGGER-EDGE",
        evidence: Evidence::Keeps(trigger_edge),
    },
    ContractCheck {
        id: "CHK-CONVERTER-TRIGGER-EDGE-NEG",
        obligation: "OB-CONVERTER-TRIGGER-EDGE",
        evidence: Evidence::Refuses(trigger_edge, Wrong::TriggersWhileItIsSet),
    },
    ContractCheck {
        id: "CHK-CONVERTER-TRIGGER-SWITCH-POS",
        obligation: "OB-CONVERTER-TRIGGER-SWITCH",
        evidence: Evidence::Keeps(trigger_switch),
    },
    ContractCheck {
        id: "CHK-CONVERTER-TRIGGER-SWITCH-NEG",
        obligation: "OB-CONVERTER-TRIGGER-SWITCH",
        evidence: Evidence::Refuses(trigger_switch, Wrong::AutoSeesALevel),
    },
    ContractCheck {
        id: "CHK-CONVERTER-TRIGGER-TIME-POS",
        obligation: "OB-CONVERTER-TRIGGER-TIME",
        evidence: Evidence::Keeps(trigger_time),
    },
    ContractCheck {
        id: "CHK-CONVERTER-TRIGGER-TIME-NEG",
        obligation: "OB-CONVERTER-TRIGGER-TIME",
        evidence: Evidence::Refuses(trigger_time, Wrong::TriggerKeepsThePrescaler),
    },
    ContractCheck {
        id: "CHK-CONVERTER-TRIGGER-BIT-POS",
        obligation: "OB-CONVERTER-TRIGGER-BIT",
        evidence: Evidence::Keeps(trigger_bit),
    },
    ContractCheck {
        id: "CHK-CONVERTER-TRIGGER-BIT-NEG",
        obligation: "OB-CONVERTER-TRIGGER-BIT",
        evidence: Evidence::Refuses(trigger_bit, Wrong::TriggerShowsLater),
    },
    ContractCheck {
        id: "CHK-CONVERTER-CHANGE-POS",
        obligation: "OB-CONVERTER-CHANGE",
        evidence: Evidence::Keeps(change),
    },
    ContractCheck {
        id: "CHK-CONVERTER-CHANGE-NEG",
        obligation: "OB-CONVERTER-CHANGE",
        evidence: Evidence::Refuses(change, Wrong::RateWaits),
    },
    ContractCheck {
        id: "CHK-CONVERTER-SLEEP-POS",
        obligation: "OB-CONVERTER-SLEEP",
        evidence: Evidence::Keeps(sleep),
    },
    ContractCheck {
        id: "CHK-CONVERTER-SLEEP-NEG",
        obligation: "OB-CONVERTER-SLEEP",
        evidence: Evidence::Refuses(sleep, Wrong::SleepStartsNothing),
    },
    ContractCheck {
        id: "CHK-CONVERTER-COMPARATOR-POS",
        obligation: "OB-CONVERTER-COMPARATOR",
        evidence: Evidence::Keeps(comparator),
    },
    ContractCheck {
        id: "CHK-CONVERTER-COMPARATOR-NEG",
        obligation: "OB-CONVERTER-COMPARATOR",
        evidence: Evidence::Refuses(comparator, Wrong::LendsWhileOn),
    },
    ContractCheck {
        id: "CHK-CONVERTER-CUT-OFF-POS",
        obligation: "OB-CONVERTER-CUT-OFF",
        evidence: Evidence::Keeps(cut_off),
    },
    ContractCheck {
        id: "CHK-CONVERTER-CUT-OFF-NEG",
        obligation: "OB-CONVERTER-CUT-OFF",
        evidence: Evidence::Refuses(cut_off, Wrong::CutsNothing),
    },
    ContractCheck {
        id: "CHK-CONVERTER-RESET-POS",
        obligation: "OB-CONVERTER-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-CONVERTER-RESET-NEG",
        obligation: "OB-CONVERTER-RESET",
        evidence: Evidence::Refuses(reset, Wrong::ControlSurvivesAReset),
    },
];

const STEP: u32 = 5000;
/// ADPS for a period of eight cycles.
const EIGHTH: u8 = 3;

fn same<T: PartialEq + std::fmt::Debug>(found: T, wanted: T, why: &str) -> Result<(), String> {
    held(found == wanted, || {
        format!("{why}: {found:?}, not {wanted:?}")
    })
}

impl Bench {
    fn cycles(&mut self, count: u32) {
        (0..count).for_each(|_| self.block.cycle());
    }

    fn status(&mut self, bit: u8) -> Result<bool, String> {
        Ok(self.load(ADCSRA)? & bit != 0)
    }

    /// The cycles until ADIF is 1.
    fn until_complete(&mut self) -> Result<u32, String> {
        for count in 1..=5000 {
            self.cycles(1);
            if self.status(COMPLETE)? {
                return Ok(count);
            }
        }
        Err("no conversion is complete".into())
    }

    fn result(&mut self) -> Result<u16, String> {
        let low = self.load(ADCL)?;
        Ok(u16::from_le_bytes([low, self.load(ADCH)?]))
    }

    /// The number of one conversion with this `ADMUX`.
    fn convert(&mut self, select: u8) -> Result<u16, String> {
        self.store(ADMUX, select)?;
        self.store(ADCSRA, ENABLE | START | COMPLETE)?;
        self.until_complete()?;
        self.result()
    }

    /// A converter that has just ended its first conversion, which gave 0, and its flag is cleared by the next store.
    fn warm(wrong: Option<Wrong>, rate: u8) -> Result<Self, String> {
        let mut bench = Self::new(wrong);
        bench.store(ADCSRA, ENABLE | START | rate)?;
        bench.until_complete()?;
        Ok(bench)
    }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.block.now.pins[3] = 0x234 * STEP;
    bench.convert(3)?;
    for (at, value) in [(ADCSRB, 0x45), (ADMUX, 0x03), (DIDR0, 0x2A), (ADCSRA, 0x8F)] {
        bench.store(at, value)?;
    }
    for (at, value) in [
        (ADCL, 0x34),
        (ADCH, 2),
        (ADCSRA, 0x9F),
        (ADCSRB, 0x45),
        (ADMUX, 0x03),
        (DIDR0, 0x2A),
    ] {
        bench.reads(at, value, "each at its place")?;
    }
    for at in [ADCL, ADCH] {
        same(
            bench.block.write(at, 0, 0xFF),
            None,
            "a store to the result",
        )?;
    }
    Ok(())
}

fn absent_bits(wrong: Option<Wrong>) -> Result<(), String> {
    Bench::new(wrong).has_no_absent_bits()
}

fn result(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for wanted in [0, 1, 200, 512, 1022, 1023] {
        bench.block.now.pins[0] = u32::from(wanted) * STEP;
        same(bench.convert(0)?, wanted, "so many steps")?;
    }
    Ok(())
}

/// The choice: it has no error, and leaves out what is less than a step.
fn exact(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for (voltage, wanted) in [
        (STEP - 1, 0),
        (300 * STEP - 1, 299),
        (300 * STEP, 300),
        (300 * STEP + STEP / 2, 300),
    ] {
        bench.block.now.pins[0] = voltage;
        same(bench.convert(0)?, wanted, &format!("{voltage} microvolts"))?;
    }
    Ok(())
}

/// The choice: the largest one.
fn above(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for voltage in [1024 * STEP, 1025 * STEP, 5_500_000] {
        bench.block.now.pins[0] = voltage;
        same(bench.convert(0)?, 0x3FF, &format!("{voltage} microvolts"))?;
    }
    Ok(())
}

fn channel(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.block.now.pins = [10, 20, 30, 40, 50, 60, 70, 80].map(|steps| steps * STEP);
    for (channel, wanted) in [
        (0, 10),
        (1, 20),
        (2, 30),
        (3, 40),
        (4, 50),
        (5, 60),
        (6, 70),
        (7, 80),
        (8, 62),
        (14, 220),
        (15, 0),
    ] {
        same(
            bench.convert(channel)?,
            wanted,
            &format!("channel {channel}"),
        )?;
    }
    bench.block.now.external = 1024;
    same(
        bench.convert(15)?,
        0,
        "0 V against a reference of 1024 microvolts",
    )
}

/// The choice: 0 V.
fn channel_reserved(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.block.now.pins = [STEP; 8];
    for channel in 9..=13 {
        same(bench.convert(channel)?, 0, &format!("channel {channel}"))?;
    }
    Ok(())
}

fn reference(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.block.now.pins[0] = 1_000_000;
    for (choice, wanted) in [(0, 200), (1, 204), (3, 930)] {
        same(
            bench.convert(choice << 6)?,
            wanted,
            &format!("1 V with REFS at {choice}"),
        )?;
    }
    Ok(())
}

/// The choice: AREF.
fn reference_reserved(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.block.now.pins[0] = 1_000_000;
    same(bench.convert(2 << 6)?, 200, "1 V with REFS at 2")
}

fn adjust(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.block.now.pins[0] = 0x199 * STEP;
    same(bench.convert(0)?, 0x0199, "to the right")?;
    bench.store(ADMUX, LEFT)?;
    same(bench.result()?, 0x6640, "to the left")?;
    bench.store(ADMUX, 0)?;
    same(bench.result()?, 0x0199, "to the right again")
}

fn clock(wrong: Option<Wrong>) -> Result<(), String> {
    for (rate, period) in [
        (0, 2),
        (1, 2),
        (2, 4),
        (3, 8),
        (4, 16),
        (5, 32),
        (6, 64),
        (7, 128),
    ] {
        let mut bench = Bench::warm(wrong, rate | AUTO)?;
        bench.store(ADCSRA, ENABLE | AUTO | COMPLETE | rate)?;
        same(
            1 + bench.until_complete()?,
            13 * period,
            &format!("13 periods with ADPS at {rate}"),
        )?;
    }
    Ok(())
}

/// The choice: half a period.
fn clock_phase(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(ADCSRA, ENABLE | START | EIGHTH)?;
    same(
        bench.until_complete()?,
        4 + 25 * 8,
        "from the power to the end",
    )
}

fn start(wrong: Option<Wrong>) -> Result<(), String> {
    for wait in [1, 3, 6] {
        let mut bench = Bench::warm(wrong, EIGHTH)?;
        bench.cycles(wait);
        same(bench.status(START)?, false, "before")?;
        bench.store(ADCSRA, ENABLE | START | COMPLETE | EIGHTH)?;
        for _ in wait + 1..8 + 13 * 8 {
            same(bench.status(START)?, true, "on its way")?;
            same(bench.status(COMPLETE)?, false, "on its way")?;
            bench.cycles(1);
        }
        same(
            bench.status(START)?,
            false,
            &format!("a start {wait} cycles after an edge"),
        )?;
        same(bench.status(COMPLETE)?, true, "at the end")?;
    }
    Ok(())
}

fn time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::warm(wrong, EIGHTH)?;
    bench.store(ADCSRA, ENABLE | START | COMPLETE | EIGHTH)?;
    same(
        1 + bench.until_complete()?,
        8 + 13 * 8,
        "from an edge over the next one to the end",
    )
}

/// After `cycles` the voltage is 7 steps for one cycle. Before it has 3, and then 9.
fn takes_the_voltage_after(bench: &mut Bench, cycles: u32) -> Result<(), String> {
    bench.block.now.pins[0] = 3 * STEP;
    bench.cycles(cycles - 1);
    bench.block.now.pins[0] = 7 * STEP;
    bench.cycles(1);
    bench.block.now.pins[0] = 9 * STEP;
    bench.until_complete()?;
    same(bench.result()?, 7, "the voltage of that cycle")
}

fn sample(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::warm(wrong, EIGHTH)?;
    bench.store(ADCSRA, ENABLE | START | COMPLETE | EIGHTH)?;
    takes_the_voltage_after(&mut bench, 7 + 12)
}

fn first(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for _ in 0..2 {
        bench.store(ADCSRA, ENABLE | EIGHTH)?;
        bench.cycles(4);
        bench.store(ADCSRA, ENABLE | START | EIGHTH)?;
        same(bench.until_complete()?, 7 + 25 * 8, "25 periods")?;
        bench.store(ADCSRA, COMPLETE)?;
        bench.store(ADCSRA, ENABLE | START | EIGHTH)?;
        takes_the_voltage_after(&mut bench, 4 + 27 * 4)?;
        bench.store(ADCSRA, COMPLETE)?;
    }
    Ok(())
}

fn complete(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::warm(wrong, 0)?;
    bench.block.now.pins[0] = 0x155 * STEP;
    bench.store(ADCSRA, ENABLE | START | COMPLETE)?;
    for _ in 0..26 {
        same(
            (bench.status(COMPLETE)?, bench.result()?),
            (false, 0),
            "on its way",
        )?;
        bench.cycles(1);
    }
    bench.cycles(1);
    same(
        (bench.status(COMPLETE)?, bench.result()?),
        (true, 0x155),
        "at the end",
    )
}

fn flag_clear(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::warm(wrong, 0)?;
    bench.store(ADCSRA, ENABLE)?;
    same(bench.status(COMPLETE)?, true, "a zero leaves it")?;
    bench.store(ADCSRA, ENABLE | COMPLETE)?;
    same(bench.status(COMPLETE)?, false, "a one clears it")?;
    bench.convert(0)?;
    bench.block.converter.taken();
    same(bench.status(COMPLETE)?, false, "the interrupt clears it")
}

/// The choice: it is.
fn flag_together(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::warm(wrong, 0)?;
    bench.store(ADCSRA, ENABLE | START | COMPLETE)?;
    bench.cycles(26);
    same(bench.status(COMPLETE)?, false, "one cycle before the end")?;
    bench.store(ADCSRA, ENABLE | COMPLETE)?;
    same(bench.status(COMPLETE)?, true, "the store and the end")
}

fn interrupt(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::warm(wrong, 0)?;
    same(bench.block.requests(), false, "ADIE is 0")?;
    bench.store(ADCSRA, ENABLE | INTERRUPTS)?;
    same(bench.block.requests(), true, "ADIE is 1")?;
    bench.store(ADCSRA, ENABLE | INTERRUPTS | COMPLETE)?;
    same(bench.block.requests(), false, "ADIF is 0")
}

fn lock(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::warm(wrong, EIGHTH)?;
    bench.block.now.pins = [11, 22, 33, 44, 55, 66, 77, 88].map(|steps| steps * STEP);
    bench.store(ADCSRA, ENABLE | START | COMPLETE | EIGHTH)?;
    bench.store(ADMUX, 1)?;
    bench.cycles(8);
    bench.store(ADMUX, 0xC2)?;
    bench.until_complete()?;
    same(bench.result()?, 22, "the choice at the start")?;
    bench.store(ADCSRA, ENABLE | START | COMPLETE | EIGHTH)?;
    bench.until_complete()?;
    same(bench.result()?, 153, "33 steps of 5 mV against 1.1 V")
}

fn block(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.block.now.pins[0] = 0x155 * STEP;
    bench.convert(0)?;
    bench.reads(ADCL, 0x55, "the lower part")?;
    bench.block.now.pins[0] = 0x2AA * STEP;
    bench.store(ADCSRA, ENABLE | START | COMPLETE)?;
    bench.until_complete()?;
    same(bench.result()?, 0x155, "the old result")?;
    same(bench.result()?, 0x155, "the new one is lost")?;
    same(bench.convert(0)?, 0x2AA, "one more conversion")
}

fn off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::warm(wrong, 0)?;
    bench.block.now.pins[0] = 9 * STEP;
    bench.store(ADCSRA, ENABLE | START | COMPLETE)?;
    bench.cycles(10);
    bench.store(ADCSRA, 0)?;
    bench.reads(ADCSRA, 0, "off")?;
    bench.cycles(200);
    bench.reads(ADCSRA, 0, "a long time later")?;
    bench.store(ADCSRA, ENABLE)?;
    bench.cycles(200);
    bench.reads(ADCSRA, ENABLE, "on again")?;
    same(bench.result()?, 0, "the old result")
}

/// The choice: nothing.
fn start_off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(ADCSRA, START)?;
    bench.reads(ADCSRA, 0, "off")?;
    bench.store(ADCSRA, ENABLE)?;
    bench.reads(ADCSRA, ENABLE, "on")
}

fn start_zero(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::warm(wrong, 0)?;
    bench.store(ADCSRA, ENABLE | START | COMPLETE)?;
    bench.cycles(5);
    bench.store(ADCSRA, ENABLE)?;
    bench.reads(ADCSRA, ENABLE | START, "a zero in ADSC")?;
    same(6 + bench.until_complete()?, 27, "the end")
}

/// The choice: nothing.
fn start_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::warm(wrong, 0)?;
    bench.store(ADCSRA, ENABLE | START | COMPLETE)?;
    bench.cycles(5);
    bench.store(ADCSRA, ENABLE | START)?;
    same(6 + bench.until_complete()?, 27, "the end")
}

fn free(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::warm(wrong, AUTO)?;
    for steps in [5, 6, 7] {
        bench.block.now.pins[0] = u32::from(steps) * STEP;
        for _ in 0..26 {
            bench.reads(ADCSRA, ENABLE | START | AUTO | COMPLETE, "on its way")?;
            bench.cycles(1);
        }
        same(bench.result()?, steps, "13 periods later")?;
    }
    Ok(())
}

/// Whether a conversion is on its way a little later.
fn starts(bench: &mut Bench) -> Result<bool, String> {
    bench.cycles(4);
    bench.status(START)
}

fn trigger(wrong: Option<Wrong>) -> Result<(), String> {
    for source in 1..8 {
        let mut bench = Bench::warm(wrong, 0)?;
        bench.store(ADCSRB, source)?;
        bench.store(ADCSRA, ENABLE | AUTO)?;
        bench.block.now.flags = !(1 << source);
        same(
            starts(&mut bench)?,
            false,
            &format!("ADTS at {source}, all other flags"),
        )?;
        bench.block.now.flags = 1 << source;
        same(
            starts(&mut bench)?,
            true,
            &format!("ADTS at {source}, its flag"),
        )?;
    }
    let mut bench = Bench::warm(wrong, 0)?;
    bench.store(ADCSRB, 4)?;
    bench.block.now.flags = 1 << 4;
    same(starts(&mut bench)?, false, "ADATE is 0")
}

fn trigger_edge(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::warm(wrong, 0)?;
    bench.store(ADCSRB, 4)?;
    bench.store(ADCSRA, ENABLE | AUTO | COMPLETE)?;
    bench.block.now.flags = 1 << 4;
    bench.until_complete()?;
    same(starts(&mut bench)?, false, "the flag is still 1")?;
    for flags in [0, 1 << 4, 0, 1 << 4] {
        bench.block.now.flags = flags;
        bench.cycles(5);
    }
    bench.store(ADCSRA, ENABLE | AUTO | COMPLETE)?;
    bench.until_complete()?;
    same(starts(&mut bench)?, false, "an edge on the way")
}

fn trigger_switch(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::warm(wrong, 0)?;
    bench.store(ADCSRB, 5)?;
    bench.block.now.flags = 1 << 4;
    bench.store(ADCSRA, ENABLE | AUTO)?;
    same(starts(&mut bench)?, false, "a flag that is 0")?;
    bench.store(ADCSRB, 4)?;
    same(starts(&mut bench)?, true, "one that is 1")?;
    bench.cycles(40);
    bench.store(ADCSRB, 5)?;
    bench.cycles(1);
    bench.store(ADCSRB, 0)?;
    same(
        (starts(&mut bench)?, bench.status(COMPLETE)?),
        (false, true),
        "ADIF is 1",
    )?;
    let mut bench = Bench::warm(wrong, 0)?;
    bench.block.now.flags = 1 << 4;
    bench.store(ADCSRB, 4)?;
    bench.cycles(3);
    bench.store(ADCSRA, ENABLE | AUTO)?;
    same(starts(&mut bench)?, false, "ADATE becomes 1")
}

fn trigger_time(wrong: Option<Wrong>) -> Result<(), String> {
    for wait in 1..=8 {
        let mut bench = Bench::warm(wrong, EIGHTH)?;
        bench.store(ADCSRB, 4)?;
        bench.store(ADCSRA, ENABLE | AUTO | COMPLETE | EIGHTH)?;
        bench.cycles(wait);
        bench.block.now.flags = 1 << 4;
        same(
            bench.until_complete()?,
            3 + 27 * 4,
            "three cycles and 13.5 periods",
        )?;
        bench.block.now.flags = 0;
        bench.store(ADCSRA, ENABLE | AUTO | COMPLETE | EIGHTH)?;
        bench.block.now.flags = 1 << 4;
        takes_the_voltage_after(&mut bench, 3 + 2 * 8)?;
    }
    Ok(())
}

/// The choice: at once.
fn trigger_bit(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::warm(wrong, 0)?;
    bench.store(ADCSRB, 4)?;
    bench.store(ADCSRA, ENABLE | AUTO)?;
    bench.block.now.flags = 1 << 4;
    same(bench.status(START)?, false, "before the cycle")?;
    bench.cycles(1);
    same(bench.status(START)?, true, "after it")
}

/// The choice: it is faster at once.
fn change(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::warm(wrong, EIGHTH)?;
    bench.store(ADCSRA, ENABLE | START | COMPLETE | EIGHTH)?;
    bench.cycles(7 + 40);
    bench.store(ADCSRA, ENABLE)?;
    same(
        bench.until_complete()?,
        26 - 10,
        "the other half periods, one in each cycle",
    )
}

fn sleep(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.block.sleep();
    bench.reads(ADCSRA, 0, "ADEN is 0")?;
    let mut bench = Bench::warm(wrong, 0)?;
    bench.block.sleep();
    same(bench.status(START)?, true, "ADEN is 1")?;
    bench.store(ADCSRA, ENABLE | COMPLETE)?;
    bench.cycles(5);
    bench.block.sleep();
    same(6 + bench.until_complete()?, 28, "one more sleep on the way")
}

fn comparator(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(ADMUX, 0x45)?;
    same(bench.block.lends(), None, "ACME is 0")?;
    bench.store(ADCSRB, LENDS)?;
    same(bench.block.lends(), Some(5), "ACME is 1")?;
    bench.store(ADMUX, 0x0E)?;
    same(bench.block.lends(), Some(6), "three bits of MUX")?;
    bench.store(ADCSRA, ENABLE)?;
    same(bench.block.lends(), None, "ADEN is 1")
}

fn cut_off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for value in [0, 1, 0x20, 0x15, 0x3F] {
        bench.store(DIDR0, value)?;
        same(bench.block.cuts_off(), value, "DIDR0")?;
    }
    Ok(())
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.block.now.pins[0] = 0x155 * STEP;
    bench.convert(0)?;
    for (at, value) in [(ADCSRB, 0x47), (ADMUX, 0xEF), (DIDR0, 0x3F), (ADCSRA, 0xEF)] {
        bench.store(at, value)?;
    }
    bench.block.reset();
    for at in [ADCL, ADCH, ADCSRA, ADCSRB, ADMUX, DIDR0] {
        bench.reads(at, 0, "after a reset")?;
    }
    Ok(())
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/atmega328p-converter-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
