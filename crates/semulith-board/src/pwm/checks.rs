//! The contract checks of the modulator, realized (`MCU-FE310.2`).
//!
//! [`crate::contract`] says what a check is, and [`wrong`] has the blocks that each break one of the
//! contract's 24 obligations.
//!
//! Seven obligations record what the manual leaves open. Their examinations hold the model to its own choice,
//! which is not a fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use AccessWidth::{B, D, H, W};

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-PWM-MAP-POS",
        obligation: "OB-PWM-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-PWM-MAP-NEG",
        obligation: "OB-PWM-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersReversed),
    },
    ContractCheck {
        id: "CHK-PWM-ACCESS-OTHER-POS",
        obligation: "OB-PWM-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-PWM-ACCESS-OTHER-NEG",
        obligation: "OB-PWM-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::AnswersBytes),
    },
    ContractCheck {
        id: "CHK-PWM-RESERVED-POS",
        obligation: "OB-PWM-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-PWM-RESERVED-NEG",
        obligation: "OB-PWM-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::OnesInTheGaps),
    },
    ContractCheck {
        id: "CHK-PWM-RESERVED-BITS-POS",
        obligation: "OB-PWM-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-PWM-RESERVED-BITS-NEG",
        obligation: "OB-PWM-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::KeepsReservedBits),
    },
    ContractCheck {
        id: "CHK-PWM-WIDTH-POS",
        obligation: "OB-PWM-WIDTH",
        evidence: Evidence::Keeps(width),
    },
    ContractCheck {
        id: "CHK-PWM-WIDTH-NEG",
        obligation: "OB-PWM-WIDTH",
        evidence: Evidence::Refuses(width, Wrong::AlwaysSixteenBits),
    },
    ContractCheck {
        id: "CHK-PWM-PWMS-POS",
        obligation: "OB-PWM-PWMS",
        evidence: Evidence::Keeps(pwms),
    },
    ContractCheck {
        id: "CHK-PWM-PWMS-NEG",
        obligation: "OB-PWM-PWMS",
        evidence: Evidence::Refuses(pwms, Wrong::NoScale),
    },
    ContractCheck {
        id: "CHK-PWM-PWMS-WRITE-POS",
        obligation: "OB-PWM-PWMS-WRITE",
        evidence: Evidence::Keeps(pwms_write),
    },
    ContractCheck {
        id: "CHK-PWM-PWMS-WRITE-NEG",
        obligation: "OB-PWM-PWMS-WRITE",
        evidence: Evidence::Refuses(pwms_write, Wrong::PwmsMovesTheCount),
    },
    ContractCheck {
        id: "CHK-PWM-ENABLE-POS",
        obligation: "OB-PWM-ENABLE",
        evidence: Evidence::Keeps(enable),
    },
    ContractCheck {
        id: "CHK-PWM-ENABLE-NEG",
        obligation: "OB-PWM-ENABLE",
        evidence: Evidence::Refuses(enable, Wrong::CountsWithoutLeave),
    },
    ContractCheck {
        id: "CHK-PWM-COMPARE-POS",
        obligation: "OB-PWM-COMPARE",
        evidence: Evidence::Keeps(compare),
    },
    ContractCheck {
        id: "CHK-PWM-COMPARE-NEG",
        obligation: "OB-PWM-COMPARE",
        evidence: Evidence::Refuses(compare, Wrong::MatchesOnlyAbove),
    },
    ContractCheck {
        id: "CHK-PWM-PENDING-POS",
        obligation: "OB-PWM-PENDING",
        evidence: Evidence::Keeps(pending),
    },
    ContractCheck {
        id: "CHK-PWM-PENDING-NEG",
        obligation: "OB-PWM-PENDING",
        evidence: Evidence::Refuses(pending, Wrong::PendingAtOnce),
    },
    ContractCheck {
        id: "CHK-PWM-ZERO-POS",
        obligation: "OB-PWM-ZERO",
        evidence: Evidence::Keeps(zero),
    },
    ContractCheck {
        id: "CHK-PWM-ZERO-NEG",
        obligation: "OB-PWM-ZERO",
        evidence: Evidence::Refuses(zero, Wrong::NeverZero),
    },
    ContractCheck {
        id: "CHK-PWM-WRAP-POS",
        obligation: "OB-PWM-WRAP",
        evidence: Evidence::Keeps(wrap),
    },
    ContractCheck {
        id: "CHK-PWM-WRAP-NEG",
        obligation: "OB-PWM-WRAP",
        evidence: Evidence::Refuses(wrap, Wrong::WrapsAtItsEnd),
    },
    ContractCheck {
        id: "CHK-PWM-CARRY-STOPPED-POS",
        obligation: "OB-PWM-CARRY-STOPPED",
        evidence: Evidence::Keeps(carry_stopped),
    },
    ContractCheck {
        id: "CHK-PWM-CARRY-STOPPED-NEG",
        obligation: "OB-PWM-CARRY-STOPPED",
        evidence: Evidence::Refuses(carry_stopped, Wrong::WrapsWithoutCounting),
    },
    ContractCheck {
        id: "CHK-PWM-ONE-SHOT-POS",
        obligation: "OB-PWM-ONE-SHOT",
        evidence: Evidence::Keeps(one_shot),
    },
    ContractCheck {
        id: "CHK-PWM-ONE-SHOT-NEG",
        obligation: "OB-PWM-ONE-SHOT",
        evidence: Evidence::Refuses(one_shot, Wrong::ShootsForEver),
    },
    ContractCheck {
        id: "CHK-PWM-DEGLITCH-POS",
        obligation: "OB-PWM-DEGLITCH",
        evidence: Evidence::Keeps(deglitch),
    },
    ContractCheck {
        id: "CHK-PWM-DEGLITCH-NEG",
        obligation: "OB-PWM-DEGLITCH",
        evidence: Evidence::Refuses(deglitch, Wrong::DeglitchDoesNothing),
    },
    ContractCheck {
        id: "CHK-PWM-STICKY-POS",
        obligation: "OB-PWM-STICKY",
        evidence: Evidence::Keeps(sticky),
    },
    ContractCheck {
        id: "CHK-PWM-STICKY-NEG",
        obligation: "OB-PWM-STICKY",
        evidence: Evidence::Refuses(sticky, Wrong::StickyDoesNothing),
    },
    ContractCheck {
        id: "CHK-PWM-PENDING-WRITE-POS",
        obligation: "OB-PWM-PENDING-WRITE",
        evidence: Evidence::Keeps(pending_write),
    },
    ContractCheck {
        id: "CHK-PWM-PENDING-WRITE-NEG",
        obligation: "OB-PWM-PENDING-WRITE",
        evidence: Evidence::Refuses(pending_write, Wrong::PendingCannotBeWritten),
    },
    ContractCheck {
        id: "CHK-PWM-CENTER-POS",
        obligation: "OB-PWM-CENTER",
        evidence: Evidence::Keeps(center),
    },
    ContractCheck {
        id: "CHK-PWM-CENTER-NEG",
        obligation: "OB-PWM-CENTER",
        evidence: Evidence::Refuses(center, Wrong::CenterDoesNothing),
    },
    ContractCheck {
        id: "CHK-PWM-CENTER-HOLD-POS",
        obligation: "OB-PWM-CENTER-HOLD",
        evidence: Evidence::Keeps(center_hold),
    },
    ContractCheck {
        id: "CHK-PWM-CENTER-HOLD-NEG",
        obligation: "OB-PWM-CENTER-HOLD",
        evidence: Evidence::Refuses(center_hold, Wrong::HoldsInTheSecondHalf),
    },
    ContractCheck {
        id: "CHK-PWM-GANG-POS",
        obligation: "OB-PWM-GANG",
        evidence: Evidence::Keeps(gang),
    },
    ContractCheck {
        id: "CHK-PWM-GANG-NEG",
        obligation: "OB-PWM-GANG",
        evidence: Evidence::Refuses(gang, Wrong::GangsWithTheOneBefore),
    },
    ContractCheck {
        id: "CHK-PWM-OUTPUT-POS",
        obligation: "OB-PWM-OUTPUT",
        evidence: Evidence::Keeps(output),
    },
    ContractCheck {
        id: "CHK-PWM-OUTPUT-NEG",
        obligation: "OB-PWM-OUTPUT",
        evidence: Evidence::Refuses(output, Wrong::OutputsAreInverted),
    },
    ContractCheck {
        id: "CHK-PWM-INTERRUPT-POS",
        obligation: "OB-PWM-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-PWM-INTERRUPT-NEG",
        obligation: "OB-PWM-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::OnlyTheFirstInterrupts),
    },
    ContractCheck {
        id: "CHK-PWM-RESET-POS",
        obligation: "OB-PWM-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-PWM-RESET-NEG",
        obligation: "OB-PWM-RESET",
        evidence: Evidence::Refuses(reset, Wrong::ResetLeavesItRunning),
    },
    ContractCheck {
        id: "CHK-PWM-RESET-KEPT-POS",
        obligation: "OB-PWM-RESET-KEPT",
        evidence: Evidence::Keeps(reset_kept),
    },
    ContractCheck {
        id: "CHK-PWM-RESET-KEPT-NEG",
        obligation: "OB-PWM-RESET-KEPT",
        evidence: Evidence::Refuses(reset_kept, Wrong::ResetLeavesTheRest),
    },
];

const ALL: u32 = u32::MAX;
const NEVER: u32 = 0xFFFF;

impl Port {
    fn started(compare: [u32; 4], pwmcfg: u32, wrong: Option<Wrong>) -> Result<Self, String> {
        let mut port = Self::new(16, wrong);
        for (which, value) in compare.into_iter().enumerate() {
            port.writes(PWMCMP + 4 * which as u64, value)?;
        }
        port.writes(PWMCFG, pwmcfg)?;
        Ok(port)
    }

    fn cycles(&mut self, count: u32) {
        (0..count).for_each(|_| self.tick());
    }

    fn writes(&mut self, offset: u64, data: u32) -> Result<(), String> {
        self.store(offset, W, data.into())
            .map_err(|failure| format!("a store at {offset:#x} is refused: {failure:?}"))
    }

    /// Hold a load of 32 bits to one answer.
    fn reads(&mut self, offset: u64, wanted: u32, why: &str) -> Result<(), String> {
        let answer = self.load(offset, W);
        held(answer == Ok(wanted.into()), || {
            format!("{why}: {offset:#x} is {answer:x?}, not {wanted:#x}")
        })
    }

    fn is_pending(&self, wanted: u32, why: &str) -> Result<(), String> {
        let pending = self.pending();
        held(pending == wanted, || {
            format!("{why}: {pending:#x} pending, not {wanted:#x}")
        })
    }

    fn drives(&self, wanted: u32, why: &str) -> Result<(), String> {
        let outputs = self.outputs();
        held(outputs == wanted, || {
            format!("{why}: {outputs:#x} driven, not {wanted:#x}")
        })
    }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(16, wrong);
    for (offset, data) in [
        (0x20, 1),
        (0x24, 2),
        (0x28, 3),
        (0x2C, 4),
        (0x08, 0x50),
        (0x00, 3),
    ] {
        port.writes(offset, data)?;
    }
    for (offset, wanted) in [
        (0x20, 1),
        (0x24, 2),
        (0x28, 3),
        (0x2C, 4),
        (0x08, 0x50),
        (0x00, 3),
        (0x10, 0xA),
    ] {
        port.reads(offset, wanted, "each register for itself")?;
    }
    Ok(())
}

/// The choice: refused, by the reason.
fn access_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(16, wrong);
    for (offset, width, failure) in [
        (PWMCMP, B, Failure::AccessFault),
        (PWMCMP, H, Failure::AccessFault),
        (PWMCMP, D, Failure::AccessFault),
        (PWMCMP + 2, W, Failure::Misaligned),
        (PWMCMP + 1, H, Failure::Misaligned),
    ] {
        let (loaded, stored) = (port.load(offset, width), port.store(offset, width, 1));
        held(loaded == Err(failure) && stored == Err(failure), || {
            format!("{width:?} at {offset:#x}: {loaded:x?}, {stored:?}")
        })?;
    }
    port.reads(PWMCMP, 0, "nothing was written")
}

/// The choice: 0, nothing kept, and counted.
fn reserved(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(16, wrong);
    for (round, offset) in [0x04, 0x0C, 0x14, 0x1C, 0x30, 0xFFC]
        .into_iter()
        .enumerate()
    {
        port.writes(offset, ALL)?;
        port.reads(offset, 0, "there is no register")?;
        let count = port.off_map();
        held(count == 2 * round as u64 + 2, || format!("{count} noted"))?;
    }
    Ok(())
}

/// The choice: they read 0 and keep nothing.
fn reserved_bits(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(16, wrong);
    for (offset, there) in [(PWMCFG, 0xFF0F_370F), (PWMCMP, 0xFFFF), (PWMCMP3, 0xFFFF)] {
        port.writes(offset, ALL)?;
        port.reads(offset, there, "the fields alone")?;
    }
    port.writes(PWMCOUNT, ALL)?;
    port.reads(PWMCOUNT, 0x7FFF_FFFF, "the field alone")
}

fn width(wrong: Option<Wrong>) -> Result<(), String> {
    for (width, count, compare) in [(8, 0x7F_FFFF, 0xFF), (16, 0x7FFF_FFFF, 0xFFFF)] {
        let mut port = Port::new(width, wrong);
        for (offset, wanted) in [
            (PWMCOUNT, count),
            (PWMS, compare),
            (PWMCMP, compare),
            (PWMCMP3, compare),
        ] {
            port.writes(offset, ALL)?;
            port.reads(offset, wanted, "as wide as the block")?;
        }
    }
    Ok(())
}

fn pwms(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(16, wrong);
    port.writes(PWMCOUNT, 0x5678_9ABC)?;
    for (scale, wanted) in [(0, 0x9ABC), (4, 0x89AB), (15, 0xACF1)] {
        port.writes(PWMCFG, scale)?;
        port.reads(PWMS, wanted, "from the scale on")?;
    }
    Ok(())
}

/// The choice: nothing happens.
fn pwms_write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(16, wrong);
    port.writes(PWMCOUNT, 0x1234)?;
    port.writes(PWMS, 0x55)?;
    port.reads(PWMCOUNT, 0x1234, "the count")?;
    held(port.off_map() == 0, || "noted as a stray access".into())
}

fn enable(wrong: Option<Wrong>) -> Result<(), String> {
    for (pwmcfg, wanted) in [
        (0, 0),
        (ENALWAYS, 5),
        (ENONESHOT, 5),
        (ENALWAYS | ENONESHOT, 5),
    ] {
        let mut port = Port::started([NEVER; 4], pwmcfg, wrong)?;
        port.cycles(5);
        port.reads(PWMCOUNT, wanted, "after five cycles")?;
    }
    Ok(())
}

fn compare(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started([0, 6, 7, 8], 0, wrong)?;
    port.writes(PWMCOUNT, 7)?;
    port.cycles(1);
    port.is_pending(0b0111, "7 reaches 0, 6 and 7")
}

fn pending(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started([NEVER, 2, NEVER, NEVER], ENALWAYS, wrong)?;
    port.cycles(2);
    port.reads(PWMS, 2, "it is reached")?;
    port.is_pending(0, "not seen yet")?;
    port.cycles(1);
    port.is_pending(0b10, "a cycle later")?;
    port.reads(PWMCFG, 0b10 << 28 | ENALWAYS, "bit 29")
}

fn zero(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started([2, NEVER, NEVER, NEVER], ENALWAYS | ZEROCMP, wrong)?;
    for wanted in [1, 2, 0, 1, 2, 0] {
        port.cycles(1);
        port.reads(PWMCOUNT, wanted, "a cycle of three steps")?;
    }
    port.writes(PWMCOUNT, 100)?;
    port.cycles(1);
    port.reads(PWMCOUNT, 0, "more than the compare value")?;
    port.writes(PWMCFG, ENALWAYS)?;
    port.cycles(5);
    port.reads(PWMCOUNT, 5, "without the bit it counts on")
}

fn wrap(wrong: Option<Wrong>) -> Result<(), String> {
    for (scale, last) in [(0, 0xFFFF), (3, 0x7_FFFF), (15, 0x7FFF_FFFF)] {
        let mut port = Port::started([NEVER; 4], ENALWAYS | scale, wrong)?;
        port.writes(PWMCOUNT, last - 1)?;
        port.cycles(1);
        port.reads(PWMCOUNT, last, "the last value")?;
        port.cycles(1);
        port.reads(PWMCOUNT, 0, "it begins again")?;
    }
    Ok(())
}

/// The choice: it stays there.
fn carry_stopped(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started([NEVER; 4], 0, wrong)?;
    port.writes(PWMCOUNT, 0xFFFF)?;
    port.cycles(3);
    port.reads(PWMCOUNT, 0xFFFF, "it does not count")
}

fn one_shot(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started([2, NEVER, NEVER, NEVER], ENONESHOT | ZEROCMP, wrong)?;
    port.cycles(2);
    port.reads(PWMCFG, ENONESHOT | ZEROCMP, "still on")?;
    port.cycles(1);
    port.reads(PWMCFG, 1 << 28 | ZEROCMP, "off with the end of the cycle")?;
    port.cycles(3);
    port.reads(PWMCOUNT, 0, "no second cycle")?;
    port.writes(PWMCFG, ENONESHOT)?;
    port.writes(PWMCOUNT, 0xFFFF)?;
    port.cycles(1);
    let pwmcfg = port.load(PWMCFG, W).unwrap() as u32;
    held(pwmcfg & ENONESHOT == 0, || "it is on after all ones".into())?;
    port.writes(PWMCFG, ENONESHOT | ENALWAYS)?;
    port.writes(PWMCOUNT, 0xFFFF)?;
    port.cycles(4);
    port.reads(PWMCOUNT, 3, "with the other enable it counts on")
}

/// The second compare value goes up after it was reached.
fn deglitch(wrong: Option<Wrong>) -> Result<(), String> {
    for (zerocmp, first, start) in [(ZEROCMP, 9, 0), (0, NEVER, 0xFFF6)] {
        let settings = ENALWAYS | DEGLITCH | zerocmp;
        let mut port = Port::started([first, start + 3, NEVER, NEVER], settings, wrong)?;
        port.writes(PWMCOUNT, start)?;
        port.cycles(5);
        port.is_pending(0b10, "it was reached")?;
        port.writes(PWMCMP + 4, NEVER)?;
        port.cycles(4);
        port.is_pending(0b10, "no second edge in this cycle")?;
        port.cycles(2);
        let pending = port.pending();
        held(pending & 0b10 == 0, || {
            "still held in the next cycle".into()
        })?;
    }
    let mut port = Port::started([9, 3, NEVER, NEVER], ENALWAYS | ZEROCMP, wrong)?;
    port.cycles(5);
    port.writes(PWMCMP + 4, NEVER)?;
    port.cycles(1);
    port.is_pending(0, "without the bit it falls")
}

fn sticky(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started([2, NEVER, NEVER, NEVER], ENALWAYS | ZEROCMP | STICKY, wrong)?;
    port.cycles(3);
    port.is_pending(1, "it was reached")?;
    port.cycles(2);
    port.is_pending(1, "it stays")?;
    port.writes(PWMCFG, ENALWAYS | ZEROCMP)?;
    port.is_pending(0, "a program clears it")
}

fn pending_write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started([NEVER; 4], 0b1010 << 28 | STICKY, wrong)?;
    port.is_pending(0b1010, "set by a program")?;
    port.writes(PWMCFG, 0b0010 << 28 | STICKY)?;
    port.is_pending(0b0010, "one is cleared")
}

/// Table 99, for the four highest and the four lowest values.
fn center(wrong: Option<Wrong>) -> Result<(), String> {
    for (pwms, seen) in [
        (0, 0),
        (1, 1),
        (0x7FFF, 0x7FFF),
        (0x8000, 0x7FFF),
        (0xFFFE, 1),
        (0xFFFF, 0),
    ] {
        let mut port = Port::started([seen, seen + 1, seen, seen + 1], 0b0011 << 16, wrong)?;
        port.writes(PWMCOUNT, pwms)?;
        port.cycles(1);
        let plain = if pwms > seen { 0b1100 } else { 0b0100 };
        port.is_pending(plain | 0b0001, "two are centred")?;
    }
    Ok(())
}

/// The choice: the comparison itself, whatever would hold the bit.
fn center_hold(wrong: Option<Wrong>) -> Result<(), String> {
    for holds in [DEGLITCH, STICKY] {
        let settings = ENALWAYS | holds | 0b0010 << 16;
        let mut port = Port::started([NEVER, 100, NEVER, NEVER], settings, wrong)?;
        port.writes(PWMCOUNT, 0x8000)?;
        port.cycles(2);
        port.is_pending(0b10, "reached")?;
        port.writes(PWMCMP + 4, 0x7FFF)?;
        port.cycles(1);
        port.is_pending(0, "no longer")?;
    }
    Ok(())
}

fn gang(wrong: Option<Wrong>) -> Result<(), String> {
    let ganged = |gang: u32, pending: u32| {
        let port = Port::started([NEVER; 4], pending << 28 | gang << 24, wrong)?;
        Ok::<u32, String>(port.outputs())
    };
    for (gang, pending, wanted) in [
        (0b0001, 0b0001, 0b0001),
        (0b0001, 0b0011, 0b0010),
        (0b0100, 0b1110, 0b1010),
        (0b1000, 0b1000, 0b1000),
        (0b1000, 0b1001, 0b0001),
        (0b1000, 0b1100, 0b1100),
    ] {
        let outputs = ganged(gang, pending)?;
        held(outputs == wanted, || {
            format!("gang {gang:04b}, {pending:04b}: {outputs:04b}")
        })?;
    }
    Ok(())
}

fn output(wrong: Option<Wrong>) -> Result<(), String> {
    for pending in 0..16 {
        let port = Port::started([NEVER; 4], pending << 28, wrong)?;
        port.drives(pending, "without a gang bit")?;
    }
    Ok(())
}

fn interrupt(wrong: Option<Wrong>) -> Result<(), String> {
    for which in 0..4 {
        let mut compare = [NEVER; 4];
        compare[which] = 0;
        let mut port = Port::started(compare, 0, wrong)?;
        port.cycles(1);
        port.is_pending(1 << which, "one alone")?;
    }
    Ok(())
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started([NEVER; 4], ENALWAYS | ENONESHOT, wrong)?;
    port.reset();
    port.reads(PWMCFG, 0, "both are cleared")?;
    port.cycles(5);
    port.reads(PWMCOUNT, 0, "it stands still")
}

/// The choice: 0.
fn reset_kept(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started([5, 6, 7, 8], 0xF000_0F0F, wrong)?;
    port.writes(PWMCOUNT, 77)?;
    port.reset();
    for offset in [PWMCFG, PWMCOUNT, PWMCMP, PWMCMP + 4, PWMCMP + 8, PWMCMP3] {
        port.reads(offset, 0, "after a reset")?;
    }
    Ok(())
}

#[test]
fn the_registry_realizes_every_declared_check() {
    let contract = include_str!("../../../../profiles/sifive-pwm-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    assert_eq!(CHECKS.len(), 48);
}

#[test]
fn every_check_keeps_the_model_and_refuses_its_wrong_block() {
    run(CHECKS);
}
