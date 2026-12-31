//! The pin functions' contract checks, realized (`MCU-RP2350.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::rp2040_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the banks that each break one of the contract's obligations.
//!
//! Where the data sheet leaves a point open, the examination holds the model to its own choice, which is not a
//! fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::rp2040_bus::tests::Fault;
use crate::rp2040_bus::PLACE;
use To::{First, Second, Wake};

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-IO2-MAP-POS",
        obligation: "OB-IO2-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-IO2-MAP-NEG",
        obligation: "OB-IO2-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-IO2-ALIAS-POS",
        obligation: "OB-IO2-ALIAS",
        evidence: Evidence::Keeps(alias),
    },
    ContractCheck {
        id: "CHK-IO2-ALIAS-NEG",
        obligation: "OB-IO2-ALIAS",
        evidence: Evidence::Refuses(alias, Wrong::Bus(Fault::PlacesExchanged)),
    },
    ContractCheck {
        id: "CHK-IO2-ALIAS-READ-POS",
        obligation: "OB-IO2-ALIAS-READ",
        evidence: Evidence::Keeps(alias_read),
    },
    ContractCheck {
        id: "CHK-IO2-ALIAS-READ-NEG",
        obligation: "OB-IO2-ALIAS-READ",
        evidence: Evidence::Refuses(alias_read, Wrong::Bus(Fault::OtherPlacesReadZero)),
    },
    ContractCheck {
        id: "CHK-IO2-NARROW-WRITE-POS",
        obligation: "OB-IO2-NARROW-WRITE",
        evidence: Evidence::Keeps(narrow_write),
    },
    ContractCheck {
        id: "CHK-IO2-NARROW-WRITE-NEG",
        obligation: "OB-IO2-NARROW-WRITE",
        evidence: Evidence::Refuses(narrow_write, Wrong::Bus(Fault::NarrowWritesItsBytes)),
    },
    ContractCheck {
        id: "CHK-IO2-NARROW-READ-POS",
        obligation: "OB-IO2-NARROW-READ",
        evidence: Evidence::Keeps(narrow_read),
    },
    ContractCheck {
        id: "CHK-IO2-NARROW-READ-NEG",
        obligation: "OB-IO2-NARROW-READ",
        evidence: Evidence::Refuses(narrow_read, Wrong::Bus(Fault::NarrowReadsTheLowest)),
    },
    ContractCheck {
        id: "CHK-IO2-ACCESS-OTHER-POS",
        obligation: "OB-IO2-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-IO2-ACCESS-OTHER-NEG",
        obligation: "OB-IO2-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-IO2-RESERVED-POS",
        obligation: "OB-IO2-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-IO2-RESERVED-NEG",
        obligation: "OB-IO2-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-IO2-RESERVED-BITS-POS",
        obligation: "OB-IO2-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-IO2-RESERVED-BITS-NEG",
        obligation: "OB-IO2-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-IO2-READ-ONLY-POS",
        obligation: "OB-IO2-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-IO2-READ-ONLY-NEG",
        obligation: "OB-IO2-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-IO2-FUNCTION-POS",
        obligation: "OB-IO2-FUNCTION",
        evidence: Evidence::Keeps(function),
    },
    ContractCheck {
        id: "CHK-IO2-FUNCTION-NEG",
        obligation: "OB-IO2-FUNCTION",
        evidence: Evidence::Refuses(function, Wrong::FunctionsExchanged),
    },
    ContractCheck {
        id: "CHK-IO2-FUNCTION-NULL-POS",
        obligation: "OB-IO2-FUNCTION-NULL",
        evidence: Evidence::Keeps(function_null),
    },
    ContractCheck {
        id: "CHK-IO2-FUNCTION-NULL-NEG",
        obligation: "OB-IO2-FUNCTION-NULL",
        evidence: Evidence::Refuses(function_null, Wrong::NullIsSio),
    },
    ContractCheck {
        id: "CHK-IO2-FUNCTION-OTHER-POS",
        obligation: "OB-IO2-FUNCTION-OTHER",
        evidence: Evidence::Keeps(function_other),
    },
    ContractCheck {
        id: "CHK-IO2-FUNCTION-OTHER-NEG",
        obligation: "OB-IO2-FUNCTION-OTHER",
        evidence: Evidence::Refuses(function_other, Wrong::OthersAreSio),
    },
    ContractCheck {
        id: "CHK-IO2-OUTPUT-POS",
        obligation: "OB-IO2-OUTPUT",
        evidence: Evidence::Keeps(output),
    },
    ContractCheck {
        id: "CHK-IO2-OUTPUT-NEG",
        obligation: "OB-IO2-OUTPUT",
        evidence: Evidence::Refuses(output, Wrong::OutoverIgnored),
    },
    ContractCheck {
        id: "CHK-IO2-ENABLE-POS",
        obligation: "OB-IO2-ENABLE",
        evidence: Evidence::Keeps(enable),
    },
    ContractCheck {
        id: "CHK-IO2-ENABLE-NEG",
        obligation: "OB-IO2-ENABLE",
        evidence: Evidence::Refuses(enable, Wrong::OeoverIgnored),
    },
    ContractCheck {
        id: "CHK-IO2-INPUT-POS",
        obligation: "OB-IO2-INPUT",
        evidence: Evidence::Keeps(input),
    },
    ContractCheck {
        id: "CHK-IO2-INPUT-NEG",
        obligation: "OB-IO2-INPUT",
        evidence: Evidence::Refuses(input, Wrong::InoverIgnored),
    },
    ContractCheck {
        id: "CHK-IO2-STATE-POS",
        obligation: "OB-IO2-STATE",
        evidence: Evidence::Keeps(state),
    },
    ContractCheck {
        id: "CHK-IO2-STATE-NEG",
        obligation: "OB-IO2-STATE",
        evidence: Evidence::Refuses(state, Wrong::StatusIsBefore),
    },
    ContractCheck {
        id: "CHK-IO2-INPUT-ALWAYS-POS",
        obligation: "OB-IO2-INPUT-ALWAYS",
        evidence: Evidence::Keeps(input_always),
    },
    ContractCheck {
        id: "CHK-IO2-INPUT-ALWAYS-NEG",
        obligation: "OB-IO2-INPUT-ALWAYS",
        evidence: Evidence::Refuses(input_always, Wrong::NeedsTheFunction),
    },
    ContractCheck {
        id: "CHK-IO2-INPUT-MANY-POS",
        obligation: "OB-IO2-INPUT-MANY",
        evidence: Evidence::Keeps(input_many),
    },
    ContractCheck {
        id: "CHK-IO2-INPUT-MANY-NEG",
        obligation: "OB-IO2-INPUT-MANY",
        evidence: Evidence::Refuses(input_many, Wrong::LastPinWins),
    },
    ContractCheck {
        id: "CHK-IO2-INPUT-NONE-POS",
        obligation: "OB-IO2-INPUT-NONE",
        evidence: Evidence::Keeps(input_none),
    },
    ContractCheck {
        id: "CHK-IO2-INPUT-NONE-NEG",
        obligation: "OB-IO2-INPUT-NONE",
        evidence: Evidence::Refuses(input_none, Wrong::NoneIsHigh),
    },
    ContractCheck {
        id: "CHK-IO2-LEVEL-POS",
        obligation: "OB-IO2-LEVEL",
        evidence: Evidence::Keeps(level),
    },
    ContractCheck {
        id: "CHK-IO2-LEVEL-NEG",
        obligation: "OB-IO2-LEVEL",
        evidence: Evidence::Refuses(level, Wrong::LevelStays),
    },
    ContractCheck {
        id: "CHK-IO2-EDGE-POS",
        obligation: "OB-IO2-EDGE",
        evidence: Evidence::Keeps(edge),
    },
    ContractCheck {
        id: "CHK-IO2-EDGE-NEG",
        obligation: "OB-IO2-EDGE",
        evidence: Evidence::Refuses(edge, Wrong::EdgePasses),
    },
    ContractCheck {
        id: "CHK-IO2-EDGE-CLEAR-POS",
        obligation: "OB-IO2-EDGE-CLEAR",
        evidence: Evidence::Keeps(edge_clear),
    },
    ContractCheck {
        id: "CHK-IO2-EDGE-CLEAR-NEG",
        obligation: "OB-IO2-EDGE-CLEAR",
        evidence: Evidence::Refuses(edge_clear, Wrong::ZeroClears),
    },
    ContractCheck {
        id: "CHK-IO2-FLAG-PLACE-POS",
        obligation: "OB-IO2-FLAG-PLACE",
        evidence: Evidence::Keeps(flag_place),
    },
    ContractCheck {
        id: "CHK-IO2-FLAG-PLACE-NEG",
        obligation: "OB-IO2-FLAG-PLACE",
        evidence: Evidence::Refuses(flag_place, Wrong::OnePlaceClears),
    },
    ContractCheck {
        id: "CHK-IO2-PULSE-POS",
        obligation: "OB-IO2-PULSE",
        evidence: Evidence::Keeps(pulse),
    },
    ContractCheck {
        id: "CHK-IO2-PULSE-NEG",
        obligation: "OB-IO2-PULSE",
        evidence: Evidence::Refuses(pulse, Wrong::SecondChangeMissed),
    },
    ContractCheck {
        id: "CHK-IO2-IRQ-OVERRIDE-POS",
        obligation: "OB-IO2-IRQ-OVERRIDE",
        evidence: Evidence::Keeps(irq_override),
    },
    ContractCheck {
        id: "CHK-IO2-IRQ-OVERRIDE-NEG",
        obligation: "OB-IO2-IRQ-OVERRIDE",
        evidence: Evidence::Refuses(irq_override, Wrong::IrqoverIgnored),
    },
    ContractCheck {
        id: "CHK-IO2-OVERRIDE-EDGE-POS",
        obligation: "OB-IO2-OVERRIDE-EDGE",
        evidence: Evidence::Keeps(override_edge),
    },
    ContractCheck {
        id: "CHK-IO2-OVERRIDE-EDGE-NEG",
        obligation: "OB-IO2-OVERRIDE-EDGE",
        evidence: Evidence::Refuses(override_edge, Wrong::OverrideMakesNoEdge),
    },
    ContractCheck {
        id: "CHK-IO2-PENDING-POS",
        obligation: "OB-IO2-PENDING",
        evidence: Evidence::Keeps(pending),
    },
    ContractCheck {
        id: "CHK-IO2-PENDING-NEG",
        obligation: "OB-IO2-PENDING",
        evidence: Evidence::Refuses(pending, Wrong::ForceIsMasked),
    },
    ContractCheck {
        id: "CHK-IO2-DESTINATIONS-POS",
        obligation: "OB-IO2-DESTINATIONS",
        evidence: Evidence::Keeps(destinations),
    },
    ContractCheck {
        id: "CHK-IO2-DESTINATIONS-NEG",
        obligation: "OB-IO2-DESTINATIONS",
        evidence: Evidence::Refuses(destinations, Wrong::EnablesShared),
    },
    ContractCheck {
        id: "CHK-IO2-SUMMARY-POS",
        obligation: "OB-IO2-SUMMARY",
        evidence: Evidence::Keeps(summary),
    },
    ContractCheck {
        id: "CHK-IO2-SUMMARY-NEG",
        obligation: "OB-IO2-SUMMARY",
        evidence: Evidence::Refuses(summary, Wrong::SummaryIsRaw),
    },
    ContractCheck {
        id: "CHK-IO2-NONSECURE-POS",
        obligation: "OB-IO2-NONSECURE",
        evidence: Evidence::Keeps(nonsecure),
    },
    ContractCheck {
        id: "CHK-IO2-NONSECURE-NEG",
        obligation: "OB-IO2-NONSECURE",
        evidence: Evidence::Refuses(nonsecure, Wrong::BothSidesShowThem),
    },
    ContractCheck {
        id: "CHK-IO2-LINES-POS",
        obligation: "OB-IO2-LINES",
        evidence: Evidence::Keeps(lines),
    },
    ContractCheck {
        id: "CHK-IO2-LINES-NEG",
        obligation: "OB-IO2-LINES",
        evidence: Evidence::Refuses(lines, Wrong::OnlyTheFirstWord),
    },
    ContractCheck {
        id: "CHK-IO2-RESET-POS",
        obligation: "OB-IO2-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-IO2-RESET-NEG",
        obligation: "OB-IO2-RESET",
        evidence: Evidence::Refuses(reset, Wrong::StartsAsSio),
    },
];

const INTR: u64 = 0x230;
const INTE: u64 = 0x248;
const INTF: u64 = 0x260;
const INTS: u64 = 0x278;
/// From the interrupts of one that is interrupted to those of the next.
const NEXT: u64 = 0x48;
const LOW: Drive = Drive {
    level: false,
    is_enabled: false,
};

impl Port {
    fn control(&mut self, pin: u64, value: u32) -> Result<(), String> {
        self.writes(8 * pin + CTRL, value)
    }

    fn status(&mut self, pin: u64, wanted: u32, why: &str) -> Result<(), String> {
        self.reads(8 * pin + STATUS, wanted, why)
    }

    fn has(&self, pin: usize, wanted: Option<Signal>) -> Result<(), String> {
        let found = self.block.signal(pin);
        held(found == wanted, || {
            format!("the pin {pin} has {found:?}, not {wanted:?}")
        })
    }

    fn pads(&self, pin: usize, level: bool, is_enabled: bool, why: &str) -> Result<(), String> {
        let (found, wanted) = (self.block.output(pin), Drive { level, is_enabled });
        held(found == wanted, || {
            format!("{why}: the pad {pin} gets {found:?}, not {wanted:?}")
        })
    }

    fn sees(&self, signal: Signal, wanted: bool, why: &str) -> Result<(), String> {
        let found = self.block.input(signal);
        held(found == wanted, || format!("{why}: {signal:?} is {found}"))
    }

    fn lines(&self, wanted: [bool; 3], why: &str) -> Result<(), String> {
        let found = [First, Second, Wake].map(|to| self.block.interrupt(to));
        held(found == wanted, || {
            format!("{why}: the lines are {found:?}, not {wanted:?}")
        })
    }
}

fn alias(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).changes_single_bits()
}

/// The choice: an ordinary load.
fn alias_read(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).reads_at_every_place()
}

fn narrow_write(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).takes_a_narrow_store_whole()
}

fn narrow_read(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).gives_a_narrow_load_its_part()
}

/// The choice: refused, by the reason.
fn access_other(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).refuses_the_rest()
}

/// The choice: 0, nothing kept, and counted.
fn reserved(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).has_nothing_in_the_gaps()
}

/// The choice: they read 0 and keep nothing.
fn reserved_bits(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).has_no_reserved_bits()
}

fn read_only(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).ignores_a_store_to_what_is_read_only()
}
fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for pin in 0..48 {
        port.control(pin, 0x3005)?;
        for other in 0..48 {
            let wanted = other == pin;
            port.pads(other as usize, wanted, false, "one pin is forced high")?;
            port.status(
                other,
                if wanted { OUTTOPAD } else { 0 },
                "one pin is forced high",
            )?;
        }
        port.control(pin, NULL)?;
    }
    for pin in 0..48 {
        port.block.set_pad(pin, true);
        let word = 4 * (pin as u64 / 8);
        let bit = 1 << (4 * (pin % 8));
        for to in 0..3 {
            port.writes(INTE + NEXT * to + word, 2 * bit)?;
            port.writes(INTF + NEXT * to + word, 4 * bit)?;
            port.reads(
                INTS + NEXT * to + word,
                6 * bit,
                "one level and one that is forced",
            )?;
            let half = 4 * (pin as u64 / 32);
            port.reads(
                SUMMARY + 0x10 * to + half,
                1 << (pin % 32),
                "the summary has the pin",
            )?;
            port.lines([to == 0, to == 1, to == 2], "one is interrupted")?;
            port.writes(INTE + NEXT * to + word, 0)?;
            port.writes(INTF + NEXT * to + word, 0)?;
        }
        port.writes(INTR + word, u32::MAX)?;
        port.block.set_pad(pin, false);
        port.writes(INTR + word, u32::MAX)?;
    }
    Ok(())
}

fn function(wrong: Option<Wrong>) -> Result<(), String> {
    use Signal::*;
    let mut port = Port::started(wrong);
    for (pin, function, signal) in [
        (0, 1, SpiRx(0)),
        (0, 2, UartTx(0)),
        (5, 2, UartRx(1)),
        (7, 3, I2cClock(1)),
        (15, 4, PwmB(7)),
        (16, 4, PwmA(0)),
        (25, 5, Sio),
        (25, 6, Pio(0)),
        (25, 7, Pio(1)),
        (25, 8, Pio(2)),
        (19, 0, Hstx(7)),
        (21, 9, ClockOut(0)),
        (8, 9, SecondSelect),
        (5, 9, TraceData(3)),
        (29, 10, UsbPowerOn),
        (34, 11, UartTx(0)),
        (39, 4, PwmB(11)),
    ] {
        port.control(pin, function)?;
        port.has(pin as usize, Some(signal))?;
        port.reads(8 * pin + CTRL, function, "it is kept")?;
    }
    let mut port = Port::of(Bank::flash(), wrong);
    for (pin, function, signal) in [
        (0, 2, UartTx(1)),
        (1, 3, I2cClock(0)),
        (2, 0, Flash),
        (3, 5, Sio),
        (6, 11, UartTx(0)),
    ] {
        port.control(pin, function)?;
        port.has(pin as usize, Some(signal))?;
    }
    Ok(())
}

fn function_null(wrong: Option<Wrong>) -> Result<(), String> {
    for bank in [Bank::user(), Bank::flash()] {
        let mut port = Port::of(bank, wrong);
        port.control(3, 5)?;
        port.control(3, NULL)?;
        port.has(3, None)?;
        port.block.drive(|_, _| Drive {
            level: true,
            is_enabled: true,
        });
        port.pads(3, false, false, "nothing drives it")?;
    }
    Ok(())
}

/// The choice: nothing.
fn function_other(wrong: Option<Wrong>) -> Result<(), String> {
    for (bank, named) in [(Bank::user(), 0b0111_1111_1110), (Bank::flash(), 0b10_1101)] {
        let mut port = Port::of(bank, wrong);
        for function in (0..NULL).filter(|function| named >> function & 1 == 0) {
            port.control(4, function)?;
            port.has(4, None)?;
        }
    }
    let mut port = Port::started(wrong);
    port.control(6, 9)?;
    port.has(6, None)
}

/// What a signal becomes, for the four values of its field.
const OVER: [fn(bool) -> bool; 4] = [|is| is, |is| !is, |_| false, |_| true];

fn output(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (value, over) in (0..).zip(OVER) {
        for level in [false, true] {
            port.control(17, value << 12 | 5)?;
            port.block.drive(|_, _| Drive {
                level,
                is_enabled: true,
            });
            port.pads(17, over(level), true, "the level")?;
        }
    }
    Ok(())
}

fn enable(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (value, over) in (0..).zip(OVER) {
        for is_enabled in [false, true] {
            port.control(17, value << 14 | 5)?;
            port.block.drive(|_, _| Drive {
                level: true,
                is_enabled,
            });
            port.pads(17, true, over(is_enabled), "whether it is driven")?;
        }
    }
    Ok(())
}

fn input(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (value, over) in (0..).zip(OVER) {
        for level in [false, true] {
            port.control(17, value << 16 | 2)?;
            port.block.set_pad(17, level);
            port.sees(Signal::UartRx(0), over(level), "what the device sees")?;
            let seen = port.block.inputs() >> 17 & 1 != 0;
            held(seen == over(level), || {
                format!("INOVER {value}: the processors see {seen}")
            })?;
        }
    }
    Ok(())
}

fn state(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let inverted = 1 << IRQOVER | 1 << INOVER | 1 << OEOVER | 1 << OUTOVER | 5;
    port.control(9, inverted)?;
    port.status(
        9,
        IRQTOPROC | OETOPAD | OUTTOPAD,
        "four low signals, and three are inverted",
    )?;
    port.block.set_pad(9, true);
    port.block.drive(|_, _| Drive {
        level: true,
        is_enabled: true,
    });
    port.status(9, INFROMPAD, "four high ones")
}

fn input_always(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for function in [NULL, 1, 5, 6] {
        port.control(11, function)?;
        for level in [true, false] {
            port.block.set_pad(11, level);
            let seen = port.block.inputs();
            held(seen == u64::from(level) << 11, || {
                format!("function {function}: {seen:#x}")
            })?;
        }
    }
    Ok(())
}

fn input_many(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.control(1, 2)?;
    port.control(17, 2)?;
    for (first, second) in [(false, false), (true, false), (false, true), (true, true)] {
        port.block.set_pad(1, first);
        port.block.set_pad(17, second);
        port.sees(Signal::UartRx(0), first | second, "two pins at one input")?;
    }
    Ok(())
}

/// The choice: a low level.
fn input_none(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.set_pad(1, true);
    port.sees(Signal::UartRx(0), false, "no pin has the function")?;
    port.control(1, 2)?;
    port.sees(Signal::UartRx(0), true, "one has it")
}

fn level(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for _ in 0..2 {
        port.block.set_pad(2, true);
        port.writes(INTR, u32::MAX)?;
        port.reads(INTR, 0x1111_1211, "it is high now")?;
        port.block.set_pad(2, false);
        port.writes(INTR, u32::MAX)?;
        port.reads(INTR, 0x1111_1111, "it is low now")?;
    }
    Ok(())
}

fn edge(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.set_pad(28, true);
    port.reads(INTR + 12, 0x111A_1111, "it became high")?;
    port.block.set_pad(28, true);
    port.reads(INTR + 12, 0x111A_1111, "it is high")?;
    port.writes(INTR + 12, 8 << 16)?;
    port.reads(INTR + 12, 0x1112_1111, "the edge is cleared")?;
    port.block.set_pad(28, false);
    port.reads(INTR + 12, 0x1115_1111, "it became low")
}

fn edge_clear(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for pin in [0, 1] {
        port.block.set_pad(pin, true);
        port.block.set_pad(pin, false);
    }
    port.reads(INTR, 0x1111_11DD, "both edges of two pins")?;
    port.writes(INTR, 0)?;
    port.reads(INTR, 0x1111_11DD, "a 0 clears nothing")?;
    port.writes(INTR, 0x4)?;
    port.reads(INTR, 0x1111_11D9, "a 1 clears its own")?;
    port.writes(INTR, 0x80)?;
    port.reads(INTR, 0x1111_1159, "a 1 clears its own")
}

/// The choice: a 1 clears there too.
fn flag_place(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for place in 0..4 {
        port.block.set_pad(0, true);
        port.writes(INTR + place * PLACE, 0)?;
        port.reads(INTR, 0x1111_111A, "a 0 leaves it")?;
        port.writes(INTR + place * PLACE, 0xC)?;
        port.reads(INTR, 0x1111_1112, "a 1 clears it")?;
        port.block.set_pad(0, false);
        port.writes(INTR, 0xC)?;
    }
    Ok(())
}

/// The choice: every change is an edge.
fn pulse(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.set_pad(6, true);
    port.block.set_pad(6, false);
    port.reads(INTR, 0x1D11_1111, "a short pulse has two edges")
}

fn irq_override(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (value, over) in (0..).zip(OVER) {
        for level in [false, true] {
            port.control(3, value << 28 | NULL)?;
            port.block.set_pad(3, level);
            port.writes(INTR, u32::MAX)?;
            let bits = if over(level) {
                0x1111_2111
            } else {
                0x1111_1111
            };
            port.reads(INTR, bits, "what the interrupts see")?;
        }
    }
    Ok(())
}

/// The choice: it makes one if the interrupts see another level.
fn override_edge(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.control(3, 3 << 28 | NULL)?;
    port.reads(INTR, 0x1111_A111, "from low to high")?;
    port.control(3, 1 << 28 | NULL)?;
    port.reads(INTR, 0x1111_A111, "it stays high")?;
    port.control(3, NULL)?;
    port.reads(INTR, 0x1111_D111, "and to low")
}

fn pending(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for to in 0..3 {
        let next = NEXT * to;
        port.reads(INTS + next, 0, "neither enabled nor forced")?;
        port.writes(INTE + next, 0x0000_000F)?;
        port.reads(INTS + next, 0x0000_0001, "a level that is enabled")?;
        port.writes(INTF + next, 0x0000_0120)?;
        port.reads(
            INTS + next,
            0x0000_0121,
            "two that are forced, and one of them would not be there",
        )?;
        port.reads(INTR, 0x1111_1111, "the raw ones do not show it")?;
    }
    Ok(())
}

fn destinations(wrong: Option<Wrong>) -> Result<(), String> {
    for (to, wanted) in (0..).zip([
        [true, false, false],
        [false, true, false],
        [false, false, true],
    ]) {
        for mask in [INTE, INTF] {
            let mut port = Port::started(wrong);
            port.writes(mask + NEXT * to, 1)?;
            port.lines(wanted, "one of three")?;
        }
    }
    Ok(())
}

fn lines(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for word in (0..0x18).step_by(4) {
        port.lines([false; 3], "nothing is enabled")?;
        port.writes(INTE + word, 1 << 20)?;
        port.lines([true, false, false], "any pin of the bank")?;
        port.writes(INTE + word, 0)?;
    }
    Ok(())
}

fn summary(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.set_pad(40, true);
    port.block.set_pad(3, true);
    port.reads(SUMMARY + 0x10, 0, "nothing is enabled")?;
    port.writes(INTE + NEXT + 20, 0x8)?;
    port.writes(INTF + NEXT, 0xF000_0000)?;
    port.reads(
        SUMMARY + 0x10,
        1 << 7,
        "the first 32 pins, for the processor 1",
    )?;
    port.reads(SUMMARY + 0x14, 1 << 8, "and the others")?;
    port.reads(SUMMARY, 0, "the processor 0")?;
    port.writes(INTR + 20, 0x8)?;
    port.reads(SUMMARY + 0x14, 0, "the edge is cleared")
}

/// The choice: they show nothing.
fn nonsecure(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for to in 0..3 {
        for word in 0..6 {
            port.writes(INTF + NEXT * to + 4 * word, u32::MAX)?;
        }
        for (half, wanted) in (0..).zip([u32::MAX, 0xFFFF, 0, 0]) {
            port.reads(
                SUMMARY + 0x10 * to + 4 * half,
                wanted,
                "both sides of a summary",
            )?;
        }
    }
    Ok(())
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    for (bank, pins, words, first) in [(Bank::user(), 48, 6, 0x230), (Bank::flash(), 8, 1, 0x218)] {
        let mut port = Port::of(bank, wrong);
        for why in ["after a power-up", "after a reset"] {
            for pin in 0..pins {
                port.reads(8 * pin + CTRL, 0x1F, why)?;
                port.status(pin, 0, why)?;
                port.pads(pin as usize, false, false, why)?;
            }
            for word in 0..words {
                port.reads(
                    first + 4 * word,
                    0x1111_1111,
                    "no edge, and every pin is low",
                )?;
            }
            for word in words..10 * words {
                port.reads(first + 4 * word, 0, why)?;
            }
            for at in (SUMMARY..first).step_by(4) {
                port.reads(at, 0, why)?;
            }
            for pin in 0..pins {
                port.control(pin, 0x3000_F005)?;
            }
            for word in (0..10 * words).filter(|word| word / words % 3 != 0 || word / words == 0) {
                port.writes(first + 4 * word, u32::MAX)?;
            }
            port.block.drive(|_, _| Drive {
                level: true,
                is_enabled: true,
            });
            port.block.set_pad(5, true);
            port.block.set_pad(5, false);
            port.block.reset();
            held(port.block.output(5) == LOW, || {
                "a pin is driven after a reset".to_owned()
            })?;
        }
    }
    Ok(())
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract = include_str!("../../../../profiles/rp2350-io-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
