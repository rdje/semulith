//! The clock generator's contract checks, realized (`MCU-FE310.2`).
//!
//! [`crate::contract`] says what a check is, and [`wrong`] has the blocks that each break one of the
//! contract's 25 obligations.
//!
//! Thirteen obligations record what the manual leaves open. Their examinations hold the model to its own
//! choice, which is not a fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use AccessWidth::{B, D, H, W};

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-PRCI-MAP-POS",
        obligation: "OB-PRCI-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-PRCI-MAP-NEG",
        obligation: "OB-PRCI-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersReversed),
    },
    ContractCheck {
        id: "CHK-PRCI-ACCESS-OTHER-POS",
        obligation: "OB-PRCI-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-PRCI-ACCESS-OTHER-NEG",
        obligation: "OB-PRCI-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::AnswersBytes),
    },
    ContractCheck {
        id: "CHK-PRCI-RESERVED-POS",
        obligation: "OB-PRCI-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-PRCI-RESERVED-NEG",
        obligation: "OB-PRCI-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::OnesInTheGaps),
    },
    ContractCheck {
        id: "CHK-PRCI-RESERVED-BITS-POS",
        obligation: "OB-PRCI-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-PRCI-RESERVED-BITS-NEG",
        obligation: "OB-PRCI-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::KeepsReservedBits),
    },
    ContractCheck {
        id: "CHK-PRCI-PROCMON-POS",
        obligation: "OB-PRCI-PROCMON",
        evidence: Evidence::Keeps(procmon),
    },
    ContractCheck {
        id: "CHK-PRCI-PROCMON-NEG",
        obligation: "OB-PRCI-PROCMON",
        evidence: Evidence::Refuses(procmon, Wrong::ProcmonKeeps),
    },
    ContractCheck {
        id: "CHK-PRCI-ENABLE-POS",
        obligation: "OB-PRCI-ENABLE",
        evidence: Evidence::Keeps(enable),
    },
    ContractCheck {
        id: "CHK-PRCI-ENABLE-NEG",
        obligation: "OB-PRCI-ENABLE",
        evidence: Evidence::Refuses(enable, Wrong::NeverOff),
    },
    ContractCheck {
        id: "CHK-PRCI-READY-POS",
        obligation: "OB-PRCI-READY",
        evidence: Evidence::Keeps(ready),
    },
    ContractCheck {
        id: "CHK-PRCI-READY-NEG",
        obligation: "OB-PRCI-READY",
        evidence: Evidence::Refuses(ready, Wrong::WritableReady),
    },
    ContractCheck {
        id: "CHK-PRCI-READY-DELAY-POS",
        obligation: "OB-PRCI-READY-DELAY",
        evidence: Evidence::Keeps(ready_delay),
    },
    ContractCheck {
        id: "CHK-PRCI-READY-DELAY-NEG",
        obligation: "OB-PRCI-READY-DELAY",
        evidence: Evidence::Refuses(ready_delay, Wrong::ReadyLater),
    },
    ContractCheck {
        id: "CHK-PRCI-HFROSC-DIV-POS",
        obligation: "OB-PRCI-HFROSC-DIV",
        evidence: Evidence::Keeps(hfrosc_div),
    },
    ContractCheck {
        id: "CHK-PRCI-HFROSC-DIV-NEG",
        obligation: "OB-PRCI-HFROSC-DIV",
        evidence: Evidence::Refuses(hfrosc_div, Wrong::DividesByTheValue),
    },
    ContractCheck {
        id: "CHK-PRCI-HFROSC-TRIM-POS",
        obligation: "OB-PRCI-HFROSC-TRIM",
        evidence: Evidence::Keeps(hfrosc_trim),
    },
    ContractCheck {
        id: "CHK-PRCI-HFROSC-TRIM-NEG",
        obligation: "OB-PRCI-HFROSC-TRIM",
        evidence: Evidence::Refuses(hfrosc_trim, Wrong::NoTrim),
    },
    ContractCheck {
        id: "CHK-PRCI-HFROSC-CURVE-POS",
        obligation: "OB-PRCI-HFROSC-CURVE",
        evidence: Evidence::Keeps(hfrosc_curve),
    },
    ContractCheck {
        id: "CHK-PRCI-HFROSC-CURVE-NEG",
        obligation: "OB-PRCI-HFROSC-CURVE",
        evidence: Evidence::Refuses(hfrosc_curve, Wrong::OwnCurve),
    },
    ContractCheck {
        id: "CHK-PRCI-HFXOSC-RATE-POS",
        obligation: "OB-PRCI-HFXOSC-RATE",
        evidence: Evidence::Keeps(hfxosc_rate),
    },
    ContractCheck {
        id: "CHK-PRCI-HFXOSC-RATE-NEG",
        obligation: "OB-PRCI-HFXOSC-RATE",
        evidence: Evidence::Refuses(hfxosc_rate, Wrong::SixteenAlways),
    },
    ContractCheck {
        id: "CHK-PRCI-PLL-REFERENCE-POS",
        obligation: "OB-PRCI-PLL-REFERENCE",
        evidence: Evidence::Keeps(pll_reference),
    },
    ContractCheck {
        id: "CHK-PRCI-PLL-REFERENCE-NEG",
        obligation: "OB-PRCI-PLL-REFERENCE",
        evidence: Evidence::Refuses(pll_reference, Wrong::ReferenceReversed),
    },
    ContractCheck {
        id: "CHK-PRCI-PLL-RATIO-POS",
        obligation: "OB-PRCI-PLL-RATIO",
        evidence: Evidence::Keeps(pll_ratio),
    },
    ContractCheck {
        id: "CHK-PRCI-PLL-RATIO-NEG",
        obligation: "OB-PRCI-PLL-RATIO",
        evidence: Evidence::Refuses(pll_ratio, Wrong::FactorNotDoubled),
    },
    ContractCheck {
        id: "CHK-PRCI-PLL-R-BITS-POS",
        obligation: "OB-PRCI-PLL-R-BITS",
        evidence: Evidence::Keeps(pll_r_bits),
    },
    ContractCheck {
        id: "CHK-PRCI-PLL-R-BITS-NEG",
        obligation: "OB-PRCI-PLL-R-BITS",
        evidence: Evidence::Refuses(pll_r_bits, Wrong::DividesByMoreThanFour),
    },
    ContractCheck {
        id: "CHK-PRCI-PLL-Q-0-POS",
        obligation: "OB-PRCI-PLL-Q-0",
        evidence: Evidence::Keeps(pll_q_0),
    },
    ContractCheck {
        id: "CHK-PRCI-PLL-Q-0-NEG",
        obligation: "OB-PRCI-PLL-Q-0",
        evidence: Evidence::Refuses(pll_q_0, Wrong::QuotientOne),
    },
    ContractCheck {
        id: "CHK-PRCI-PLL-RANGE-POS",
        obligation: "OB-PRCI-PLL-RANGE",
        evidence: Evidence::Keeps(pll_range),
    },
    ContractCheck {
        id: "CHK-PRCI-PLL-RANGE-NEG",
        obligation: "OB-PRCI-PLL-RANGE",
        evidence: Evidence::Refuses(pll_range, Wrong::AnyRange),
    },
    ContractCheck {
        id: "CHK-PRCI-PLL-BYPASS-POS",
        obligation: "OB-PRCI-PLL-BYPASS",
        evidence: Evidence::Keeps(pll_bypass),
    },
    ContractCheck {
        id: "CHK-PRCI-PLL-BYPASS-NEG",
        obligation: "OB-PRCI-PLL-BYPASS",
        evidence: Evidence::Refuses(pll_bypass, Wrong::BypassGivesNothing),
    },
    ContractCheck {
        id: "CHK-PRCI-PLL-LOCK-POS",
        obligation: "OB-PRCI-PLL-LOCK",
        evidence: Evidence::Keeps(pll_lock),
    },
    ContractCheck {
        id: "CHK-PRCI-PLL-LOCK-NEG",
        obligation: "OB-PRCI-PLL-LOCK",
        evidence: Evidence::Refuses(pll_lock, Wrong::LockedInBypass),
    },
    ContractCheck {
        id: "CHK-PRCI-LOCK-DELAY-POS",
        obligation: "OB-PRCI-LOCK-DELAY",
        evidence: Evidence::Keeps(lock_delay),
    },
    ContractCheck {
        id: "CHK-PRCI-LOCK-DELAY-NEG",
        obligation: "OB-PRCI-LOCK-DELAY",
        evidence: Evidence::Refuses(lock_delay, Wrong::LocksAtTheSecondLook),
    },
    ContractCheck {
        id: "CHK-PRCI-PLL-SELECT-POS",
        obligation: "OB-PRCI-PLL-SELECT",
        evidence: Evidence::Keeps(pll_select),
    },
    ContractCheck {
        id: "CHK-PRCI-PLL-SELECT-NEG",
        obligation: "OB-PRCI-PLL-SELECT",
        evidence: Evidence::Refuses(pll_select, Wrong::AlwaysThePll),
    },
    ContractCheck {
        id: "CHK-PRCI-OUTDIV-POS",
        obligation: "OB-PRCI-OUTDIV",
        evidence: Evidence::Keeps(outdiv),
    },
    ContractCheck {
        id: "CHK-PRCI-OUTDIV-NEG",
        obligation: "OB-PRCI-OUTDIV",
        evidence: Evidence::Refuses(outdiv, Wrong::OutputHalved),
    },
    ContractCheck {
        id: "CHK-PRCI-OUTDIV-BY1-BITS-POS",
        obligation: "OB-PRCI-OUTDIV-BY1-BITS",
        evidence: Evidence::Keeps(outdiv_by1_bits),
    },
    ContractCheck {
        id: "CHK-PRCI-OUTDIV-BY1-BITS-NEG",
        obligation: "OB-PRCI-OUTDIV-BY1-BITS",
        evidence: Evidence::Refuses(outdiv_by1_bits, Wrong::OnlyBitEight),
    },
    ContractCheck {
        id: "CHK-PRCI-STOPPED-POS",
        obligation: "OB-PRCI-STOPPED",
        evidence: Evidence::Keeps(stopped),
    },
    ContractCheck {
        id: "CHK-PRCI-STOPPED-NEG",
        obligation: "OB-PRCI-STOPPED",
        evidence: Evidence::Refuses(stopped, Wrong::RingComesBack),
    },
    ContractCheck {
        id: "CHK-PRCI-RESET-POS",
        obligation: "OB-PRCI-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-PRCI-RESET-NEG",
        obligation: "OB-PRCI-RESET",
        evidence: Evidence::Refuses(reset, Wrong::ResetKeepsThePll),
    },
];

/// A PLL that the manual allows: 16 MHz divided by 2, times 80, divided by 2.
const FAST: u32 = FROM_CRYSTAL | 1 << 10 | 39 << 4 | 1;
const RING_ON: u32 = ENABLE | 16 << 16 | 4;

/// 1 MHz for each step of the trim, 69 MHz at 16.
pub(super) fn sources() -> Sources {
    let ring = std::array::from_fn(|trim| 53_000_000 + 1_000_000 * trim as u32);
    let crystal = 16_000_000;
    Sources { ring, crystal }
}

impl Port {
    fn started(wrong: Option<Wrong>) -> Self {
        Self::new(sources(), wrong)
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

    /// Hold the clock of the core to one frequency.
    fn runs(&self, wanted: Option<u64>, why: &str) -> Result<(), String> {
        let clock = self.hfclk();
        held(clock == wanted, || {
            format!("{why}: {clock:?}, not {wanted:?}")
        })
    }

    /// Set the PLL and let it drive the core.
    fn selects(&mut self, pllcfg: u32) -> Result<(), String> {
        self.writes(PLLCFG, SELECT | pllcfg)
    }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(0x00, RING_ON | 1)?;
    port.writes(0x04, 0)?;
    port.writes(0x08, BYPASS | 0x20)?;
    port.writes(0x0C, 0x0102)?;
    port.reads(0x00, READY | RING_ON | 1, "hfrosccfg")?;
    port.reads(0x04, 0, "hfxosccfg")?;
    port.reads(0x08, BYPASS | 0x20, "pllcfg")?;
    port.reads(0x0C, 0x0102, "plloutdiv")
}

/// The choice: refused, by the reason.
fn access_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (offset, width, failure) in [
        (PLLCFG, B, Failure::AccessFault),
        (PLLCFG, H, Failure::AccessFault),
        (PLLCFG, D, Failure::AccessFault),
        (PLLCFG + 2, W, Failure::Misaligned),
        (PLLCFG + 1, H, Failure::Misaligned),
    ] {
        let (loaded, stored) = (port.load(offset, width), port.store(offset, width, 0));
        held(loaded == Err(failure) && stored == Err(failure), || {
            format!("{width:?} at {offset:#x}: {loaded:x?}, {stored:?}")
        })?;
    }
    port.reads(PLLCFG, 0x0006_0DF1, "nothing was written")
}

/// The choice: 0, nothing kept, and counted.
fn reserved(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (round, offset) in [0x10, 0xEC, 0xF4, 0xFFC].into_iter().enumerate() {
        port.writes(offset, u32::MAX)?;
        port.reads(offset, 0, "there is no register")?;
        let count = port.off_map();
        held(count == 2 * round as u64 + 2, || format!("{count} noted"))?;
    }
    Ok(())
}

/// The choice: they read 0 and keep nothing.
fn reserved_bits(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (offset, there) in [
        (HFROSCCFG, 0xC01F_003F),
        (HFXOSCCFG, 0xC000_0000),
        (PLLCFG, 0x0007_0FF7),
        (PLLOUTDIV, 0x3F3F),
    ] {
        port.writes(offset, u32::MAX)?;
        port.reads(offset, there, "the fields alone")?;
    }
    Ok(())
}

/// The choice: it reads 0 and keeps nothing. It is a register, so this is no stray access.
fn procmon(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(PROCMONCFG, u32::MAX)?;
    port.reads(PROCMONCFG, 0, "procmoncfg")?;
    held(port.off_map() == 0, || "noted as a stray access".into())
}

fn enable(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(HFXOSCCFG, 0)?;
    port.reads(HFXOSCCFG, 0, "the crystal oscillator is off")?;
    port.selects(BYPASS | FROM_CRYSTAL)?;
    port.runs(None, "the crystal is off")?;
    port.writes(HFXOSCCFG, ENABLE)?;
    port.runs(Some(16_000_000), "the crystal is on")?;
    port.writes(HFROSCCFG, RING_ON & !ENABLE)?;
    port.selects(BYPASS)?;
    port.runs(None, "the ring is off")
}

fn ready(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(HFROSCCFG, READY | 4)?;
    port.reads(HFROSCCFG, 4, "an oscillator that is off is not ready")?;
    port.writes(HFXOSCCFG, ENABLE)?;
    port.load(HFXOSCCFG, W).unwrap();
    port.reads(HFXOSCCFG, ENABLE | READY, "one that is on is ready")?;
    let ring = sources().ring;
    let mut port = Port::new(Sources { ring, crystal: 0 }, wrong);
    port.writes(HFXOSCCFG, READY | ENABLE)?;
    port.reads(HFXOSCCFG, ENABLE, "without a crystal it never is")
}

/// The choice: at once.
fn ready_delay(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for offset in [HFROSCCFG, HFXOSCCFG] {
        port.writes(offset, 0)?;
        port.reads(offset, 0, "off")?;
        port.writes(offset, ENABLE)?;
        port.reads(offset, ENABLE | READY, "on and ready")?;
    }
    Ok(())
}

fn hfrosc_div(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (value, hz) in [(0, 69_000_000), (1, 34_500_000), (63, 1_078_125)] {
        port.writes(HFROSCCFG, ENABLE | 16 << 16 | value)?;
        port.runs(Some(hz), "the ring behind its divider")?;
    }
    Ok(())
}

fn hfrosc_trim(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let mut last = 0;
    for trim in 0..32 {
        port.writes(HFROSCCFG, ENABLE | trim << 16)?;
        let clock = port.hfclk().unwrap_or(0);
        held(clock > last, || {
            format!("trim {trim} gives {clock} Hz after {last}")
        })?;
        last = clock;
    }
    Ok(())
}

/// The choice: what the board says.
fn hfrosc_curve(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (trim, hz) in [(0, 53_000_000), (16, 69_000_000), (31, 84_000_000)] {
        port.writes(HFROSCCFG, ENABLE | trim << 16)?;
        port.runs(Some(hz), "the board's frequency")?;
    }
    Ok(())
}

/// The choice: what the board says, and 0 is no crystal.
fn hfxosc_rate(wrong: Option<Wrong>) -> Result<(), String> {
    for (crystal, hz) in [(20_000_000, Some(20_000_000)), (0, None)] {
        let ring = sources().ring;
        let mut port = Port::new(Sources { ring, crystal }, wrong);
        port.selects(BYPASS | FROM_CRYSTAL)?;
        port.runs(hz, "the board's crystal")?;
    }
    Ok(())
}

fn pll_reference(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.selects(BYPASS | FROM_CRYSTAL)?;
    port.runs(Some(16_000_000), "from the crystal")?;
    port.selects(BYPASS)?;
    port.runs(Some(13_800_000), "from the ring, behind its divider")
}

fn pll_ratio(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (r, f, q, hz) in [
        (1, 39, 1, 320_000_000),
        (1, 23, 1, 192_000_000),
        (1, 47, 3, 96_000_000),
        (1, 31, 2, 128_000_000),
    ] {
        port.selects(FROM_CRYSTAL | q << 10 | f << 4 | r)?;
        port.runs(Some(hz), "16 MHz / (r + 1) × 2 (f + 1) / 2^q")?;
    }
    // The ring at 72 MHz, divided by 2 and then by 4.
    port.writes(HFROSCCFG, ENABLE | 19 << 16 | 1)?;
    port.selects(1 << 10 | 31 << 4 | 3)?;
    port.runs(Some(288_000_000), "9 MHz × 64 / 2")
}

/// The choice: a ratio that the text does not have does not lock.
fn pll_r_bits(wrong: Option<Wrong>) -> Result<(), String> {
    let ring = sources().ring;
    let crystal = 40_000_000;
    let mut port = Port::new(Sources { ring, crystal }, wrong);
    let pllcfg = SELECT | FROM_CRYSTAL | 1 << 10 | 39 << 4 | 4;
    port.writes(PLLCFG, pllcfg)?;
    port.reads(PLLCFG, pllcfg, "the third bit is there, and nothing locks")?;
    port.runs(None, "40 MHz / 5 would be allowed")
}

/// The choice: no lock and no clock.
fn pll_q_0(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.selects(FAST & !(3 << 10))?;
    port.reads(PLLCFG, SELECT | FAST & !(3 << 10), "it does not lock")?;
    port.runs(None, "a quotient that is not supported")
}

/// The choice: no lock and no clock.
fn pll_range(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (r, f, is_allowed) in [
        (0, 23, false), // 16 MHz
        (1, 23, true),  // 8 MHz, 384 MHz
        (1, 22, false), // 368 MHz
        (1, 47, true),  // 768 MHz
        (1, 48, false), // 784 MHz
        (2, 63, false), // 5.3 MHz
    ] {
        port.selects(FROM_CRYSTAL | 1 << 10 | f << 4 | r)?;
        let is_running = port.hfclk().is_some();
        held(is_running == is_allowed, || {
            format!("r {r}, f {f}: {is_running}")
        })?;
    }
    Ok(())
}

fn pll_bypass(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    // The other fields are none that a PLL could lock with.
    port.selects(BYPASS | FROM_CRYSTAL)?;
    port.runs(Some(16_000_000), "the reference itself")
}

fn pll_lock(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(PLLCFG, FAST)?;
    port.load(PLLCFG, W).unwrap();
    port.reads(PLLCFG, READY | FAST, "it has locked")?;
    port.writes(PLLCFG, READY | BYPASS | FAST)?;
    port.reads(PLLCFG, BYPASS | FAST, "a PLL that is off has not")
}

/// The choice: at once.
fn lock_delay(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(PLLCFG, FAST)?;
    port.reads(PLLCFG, READY | FAST, "the first look")
}

fn pll_select(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(PLLCFG, FAST)?;
    port.runs(Some(13_800_000), "the ring, although the PLL runs")?;
    port.selects(FAST)?;
    port.runs(Some(320_000_000), "the PLL")
}

fn outdiv(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.selects(FAST)?;
    for (plloutdiv, ratio) in [(0x100, 1), (0x000, 2), (0x001, 4), (0x03F, 128), (0x13F, 1)] {
        port.writes(PLLOUTDIV, plloutdiv)?;
        port.runs(Some(320_000_000 / ratio), "behind the last divider")?;
    }
    Ok(())
}

/// The choice: all six bits are kept, and any of them means undivided.
fn outdiv_by1_bits(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.selects(FAST)?;
    port.writes(PLLOUTDIV, 0x2000)?;
    port.reads(PLLOUTDIV, 0x2000, "bit 13")?;
    port.runs(Some(320_000_000), "undivided")
}

/// The choice: the clock stands still, and starts again if a reset switches its source on.
fn stopped(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(HFROSCCFG, 0)?;
    port.runs(None, "the core ran from the ring")?;
    port.reset();
    port.runs(Some(13_800_000), "after a reset")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for _ in 0..2 {
        port.reads(HFROSCCFG, READY | RING_ON, "divided by 5, trim 16")?;
        port.reads(HFXOSCCFG, READY | ENABLE, "on")?;
        port.reads(PLLCFG, 0x0006_0DF1, "off, from the crystal, not selected")?;
        port.reads(PLLOUTDIV, 0x100, "undivided")?;
        for offset in [HFROSCCFG, HFXOSCCFG, PLLCFG, PLLOUTDIV] {
            port.writes(offset, 0)?;
        }
        port.reset();
    }
    Ok(())
}

#[test]
fn the_registry_realizes_every_declared_check() {
    let contract =
        include_str!("../../../../profiles/sifive-prci-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    assert_eq!(CHECKS.len(), 50);
}

#[test]
fn every_check_keeps_the_model_and_refuses_its_wrong_block() {
    run(CHECKS);
}
