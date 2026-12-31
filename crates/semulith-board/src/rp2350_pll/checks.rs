//! The PLL's contract checks, realized (`MCU-RP2350.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::rp2040_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the PLLs that each break one of the contract's obligations.
//!
//! Where the data sheet leaves a point open, the examination holds the model to its own choice, which is not a
//! fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::rp2040_bus::tests::Fault;
use crate::rp2040_bus::PLACE;

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-PLL2-MAP-POS",
        obligation: "OB-PLL2-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-PLL2-MAP-NEG",
        obligation: "OB-PLL2-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-PLL2-ALIAS-POS",
        obligation: "OB-PLL2-ALIAS",
        evidence: Evidence::Keeps(alias),
    },
    ContractCheck {
        id: "CHK-PLL2-ALIAS-NEG",
        obligation: "OB-PLL2-ALIAS",
        evidence: Evidence::Refuses(alias, Wrong::Bus(Fault::PlacesExchanged)),
    },
    ContractCheck {
        id: "CHK-PLL2-ALIAS-READ-POS",
        obligation: "OB-PLL2-ALIAS-READ",
        evidence: Evidence::Keeps(alias_read),
    },
    ContractCheck {
        id: "CHK-PLL2-ALIAS-READ-NEG",
        obligation: "OB-PLL2-ALIAS-READ",
        evidence: Evidence::Refuses(alias_read, Wrong::Bus(Fault::OtherPlacesReadZero)),
    },
    ContractCheck {
        id: "CHK-PLL2-NARROW-WRITE-POS",
        obligation: "OB-PLL2-NARROW-WRITE",
        evidence: Evidence::Keeps(narrow_write),
    },
    ContractCheck {
        id: "CHK-PLL2-NARROW-WRITE-NEG",
        obligation: "OB-PLL2-NARROW-WRITE",
        evidence: Evidence::Refuses(narrow_write, Wrong::Bus(Fault::NarrowWritesItsBytes)),
    },
    ContractCheck {
        id: "CHK-PLL2-NARROW-READ-POS",
        obligation: "OB-PLL2-NARROW-READ",
        evidence: Evidence::Keeps(narrow_read),
    },
    ContractCheck {
        id: "CHK-PLL2-NARROW-READ-NEG",
        obligation: "OB-PLL2-NARROW-READ",
        evidence: Evidence::Refuses(narrow_read, Wrong::Bus(Fault::NarrowReadsTheLowest)),
    },
    ContractCheck {
        id: "CHK-PLL2-ACCESS-OTHER-POS",
        obligation: "OB-PLL2-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-PLL2-ACCESS-OTHER-NEG",
        obligation: "OB-PLL2-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-PLL2-RESERVED-POS",
        obligation: "OB-PLL2-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-PLL2-RESERVED-NEG",
        obligation: "OB-PLL2-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-PLL2-RESERVED-BITS-POS",
        obligation: "OB-PLL2-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-PLL2-RESERVED-BITS-NEG",
        obligation: "OB-PLL2-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-PLL2-READ-ONLY-POS",
        obligation: "OB-PLL2-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-PLL2-READ-ONLY-NEG",
        obligation: "OB-PLL2-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-PLL2-OUTPUT-POS",
        obligation: "OB-PLL2-OUTPUT",
        evidence: Evidence::Keeps(output),
    },
    ContractCheck {
        id: "CHK-PLL2-OUTPUT-NEG",
        obligation: "OB-PLL2-OUTPUT",
        evidence: Evidence::Refuses(output, Wrong::OneLastDivider),
    },
    ContractCheck {
        id: "CHK-PLL2-LOCK-POS",
        obligation: "OB-PLL2-LOCK",
        evidence: Evidence::Keeps(lock),
    },
    ContractCheck {
        id: "CHK-PLL2-LOCK-NEG",
        obligation: "OB-PLL2-LOCK",
        evidence: Evidence::Refuses(lock, Wrong::NeverLocked),
    },
    ContractCheck {
        id: "CHK-PLL2-LOCK-DELAY-POS",
        obligation: "OB-PLL2-LOCK-DELAY",
        evidence: Evidence::Keeps(lock_delay),
    },
    ContractCheck {
        id: "CHK-PLL2-LOCK-DELAY-NEG",
        obligation: "OB-PLL2-LOCK-DELAY",
        evidence: Evidence::Refuses(lock_delay, Wrong::LocksLater),
    },
    ContractCheck {
        id: "CHK-PLL2-RANGE-POS",
        obligation: "OB-PLL2-RANGE",
        evidence: Evidence::Keeps(range),
    },
    ContractCheck {
        id: "CHK-PLL2-RANGE-NEG",
        obligation: "OB-PLL2-RANGE",
        evidence: Evidence::Refuses(range, Wrong::AnySettingLocks),
    },
    ContractCheck {
        id: "CHK-PLL2-REFDIV-0-POS",
        obligation: "OB-PLL2-REFDIV-0",
        evidence: Evidence::Keeps(refdiv_0),
    },
    ContractCheck {
        id: "CHK-PLL2-REFDIV-0-NEG",
        obligation: "OB-PLL2-REFDIV-0",
        evidence: Evidence::Refuses(refdiv_0, Wrong::NoDividerIsOne),
    },
    ContractCheck {
        id: "CHK-PLL2-POSTDIV-0-POS",
        obligation: "OB-PLL2-POSTDIV-0",
        evidence: Evidence::Keeps(postdiv_0),
    },
    ContractCheck {
        id: "CHK-PLL2-POSTDIV-0-NEG",
        obligation: "OB-PLL2-POSTDIV-0",
        evidence: Evidence::Refuses(postdiv_0, Wrong::NoLastDividerIsOne),
    },
    ContractCheck {
        id: "CHK-PLL2-POWER-POS",
        obligation: "OB-PLL2-POWER",
        evidence: Evidence::Keeps(power),
    },
    ContractCheck {
        id: "CHK-PLL2-POWER-NEG",
        obligation: "OB-PLL2-POWER",
        evidence: Evidence::Refuses(power, Wrong::RunsWithoutPower),
    },
    ContractCheck {
        id: "CHK-PLL2-POSTDIV-POWER-POS",
        obligation: "OB-PLL2-POSTDIV-POWER",
        evidence: Evidence::Keeps(postdiv_power),
    },
    ContractCheck {
        id: "CHK-PLL2-POSTDIV-POWER-NEG",
        obligation: "OB-PLL2-POSTDIV-POWER",
        evidence: Evidence::Refuses(postdiv_power, Wrong::DividesWithoutPower),
    },
    ContractCheck {
        id: "CHK-PLL2-MODULATOR-POS",
        obligation: "OB-PLL2-MODULATOR",
        evidence: Evidence::Keeps(modulator),
    },
    ContractCheck {
        id: "CHK-PLL2-MODULATOR-NEG",
        obligation: "OB-PLL2-MODULATOR",
        evidence: Evidence::Refuses(modulator, Wrong::NeedsTheModulator),
    },
    ContractCheck {
        id: "CHK-PLL2-BYPASS-POS",
        obligation: "OB-PLL2-BYPASS",
        evidence: Evidence::Keeps(bypass),
    },
    ContractCheck {
        id: "CHK-PLL2-BYPASS-NEG",
        obligation: "OB-PLL2-BYPASS",
        evidence: Evidence::Refuses(bypass, Wrong::BypassIsDivided),
    },
    ContractCheck {
        id: "CHK-PLL2-BYPASS-POWER-POS",
        obligation: "OB-PLL2-BYPASS-POWER",
        evidence: Evidence::Keeps(bypass_power),
    },
    ContractCheck {
        id: "CHK-PLL2-BYPASS-POWER-NEG",
        obligation: "OB-PLL2-BYPASS-POWER",
        evidence: Evidence::Refuses(bypass_power, Wrong::BypassNeedsTheOscillator),
    },
    ContractCheck {
        id: "CHK-PLL2-BYPASS-OFF-POS",
        obligation: "OB-PLL2-BYPASS-OFF",
        evidence: Evidence::Keeps(bypass_off),
    },
    ContractCheck {
        id: "CHK-PLL2-BYPASS-OFF-NEG",
        obligation: "OB-PLL2-BYPASS-OFF",
        evidence: Evidence::Refuses(bypass_off, Wrong::BypassNeedsNoPower),
    },
    ContractCheck {
        id: "CHK-PLL2-NO-REFERENCE-POS",
        obligation: "OB-PLL2-NO-REFERENCE",
        evidence: Evidence::Keeps(no_reference),
    },
    ContractCheck {
        id: "CHK-PLL2-NO-REFERENCE-NEG",
        obligation: "OB-PLL2-NO-REFERENCE",
        evidence: Evidence::Refuses(no_reference, Wrong::RunsWithoutReference),
    },
    ContractCheck {
        id: "CHK-PLL2-LOSS-POS",
        obligation: "OB-PLL2-LOSS",
        evidence: Evidence::Keeps(loss),
    },
    ContractCheck {
        id: "CHK-PLL2-LOSS-NEG",
        obligation: "OB-PLL2-LOSS",
        evidence: Evidence::Refuses(loss, Wrong::LossUnnoticed),
    },
    ContractCheck {
        id: "CHK-PLL2-LOSS-LEVEL-POS",
        obligation: "OB-PLL2-LOSS-LEVEL",
        evidence: Evidence::Keeps(loss_level),
    },
    ContractCheck {
        id: "CHK-PLL2-LOSS-LEVEL-NEG",
        obligation: "OB-PLL2-LOSS-LEVEL",
        evidence: Evidence::Refuses(loss_level, Wrong::SetWithoutALock),
    },
    ContractCheck {
        id: "CHK-PLL2-LOSS-WANTED-POS",
        obligation: "OB-PLL2-LOSS-WANTED",
        evidence: Evidence::Keeps(loss_wanted),
    },
    ContractCheck {
        id: "CHK-PLL2-LOSS-WANTED-NEG",
        obligation: "OB-PLL2-LOSS-WANTED",
        evidence: Evidence::Refuses(loss_wanted, Wrong::PowerDownIsNoLoss),
    },
    ContractCheck {
        id: "CHK-PLL2-LOSS-CLEAR-POS",
        obligation: "OB-PLL2-LOSS-CLEAR",
        evidence: Evidence::Keeps(loss_clear),
    },
    ContractCheck {
        id: "CHK-PLL2-LOSS-CLEAR-NEG",
        obligation: "OB-PLL2-LOSS-CLEAR",
        evidence: Evidence::Refuses(loss_clear, Wrong::AnyWriteClears),
    },
    ContractCheck {
        id: "CHK-PLL2-LOSS-ONE-FLAG-POS",
        obligation: "OB-PLL2-LOSS-ONE-FLAG",
        evidence: Evidence::Keeps(loss_one_flag),
    },
    ContractCheck {
        id: "CHK-PLL2-LOSS-ONE-FLAG-NEG",
        obligation: "OB-PLL2-LOSS-ONE-FLAG",
        evidence: Evidence::Refuses(loss_one_flag, Wrong::TwoFlags),
    },
    ContractCheck {
        id: "CHK-PLL2-FLAG-PLACE-POS",
        obligation: "OB-PLL2-FLAG-PLACE",
        evidence: Evidence::Keeps(flag_place),
    },
    ContractCheck {
        id: "CHK-PLL2-FLAG-PLACE-NEG",
        obligation: "OB-PLL2-FLAG-PLACE",
        evidence: Evidence::Refuses(flag_place, Wrong::OnePlaceClears),
    },
    ContractCheck {
        id: "CHK-PLL2-INTERRUPT-POS",
        obligation: "OB-PLL2-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-PLL2-INTERRUPT-NEG",
        obligation: "OB-PLL2-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::ForceIsMasked),
    },
    ContractCheck {
        id: "CHK-PLL2-RESET-POS",
        obligation: "OB-PLL2-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-PLL2-RESET-NEG",
        obligation: "OB-PLL2-RESET",
        evidence: Evidence::Refuses(reset, Wrong::StartsPowered),
    },
];

impl Port {
    /// A PLL that runs with these settings: the reference in Hz, its divider, the factor, the last two dividers.
    fn set(&mut self, hz: u64, divide: u32, multiply: u32, last: [u32; 2]) -> Result<(), String> {
        self.block.set_reference(Some(hz));
        self.writes(CS, divide)?;
        self.writes(FBDIV_INT, multiply)?;
        self.writes(PRIM, last[0] << 16 | last[1] << 12)?;
        self.writes(PWR, 0)
    }

    fn gives(&self, wanted: Option<u64>, why: &str) -> Result<(), String> {
        let found = self.block.output();
        held(found == wanted, || {
            format!("{why}: {found:?}, not {wanted:?}")
        })
    }

    /// `CS` and `INTR` show whether a lock was lost.
    fn lost(&mut self, wanted: bool, why: &str) -> Result<(), String> {
        let word = semulith_core::env::AccessWidth::W;
        let (cs, intr) = (self.load(CS, word), self.load(INTR, word));
        let found = (cs.map(|cs| cs >> 30 & 1), intr);
        held(found == (Ok(wanted.into()), Ok(wanted.into())), || {
            format!("{why}: CS is {cs:x?}, INTR is {intr:x?}")
        })
    }

    /// The register and the wire say whether the PLL interrupts.
    fn asks(&mut self, wanted: bool, why: &str) -> Result<(), String> {
        self.reads(INTS, wanted.into(), why)?;
        held(self.block.interrupt() == wanted, || {
            format!("{why}: the wire is not {wanted}")
        })
    }

    fn lock(&mut self, wanted: bool, why: &str) -> Result<(), String> {
        let cs = self.load(CS, semulith_core::env::AccessWidth::W);
        held(cs.map(|cs| cs >> 31 == 1) == Ok(wanted), || {
            format!("{why}: CS is {cs:x?}")
        })
    }
}

/// 12 MHz, times 125, by 6 and by 2: 125 MHz, the setting of the maker's library.
fn system(wrong: Option<Wrong>) -> Result<Port, String> {
    let mut port = Port::started(wrong);
    port.set(12 * MHZ, 1, 125, [6, 2])?;
    Ok(port)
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
    port.writes(0x0, 0x0000_0102)?;
    port.writes(0x4, 0x0000_0009)?;
    port.writes(0x8, 0x0000_0345)?;
    port.writes(0xC, 0x0002_5000)?;
    port.writes(0x14, 1)?;
    port.reads(0x0, 0x0000_0102, "CS")?;
    port.reads(0x4, 0x0000_0009, "PWR")?;
    port.reads(0x8, 0x0000_0345, "FBDIV_INT")?;
    port.reads(0xC, 0x0002_5000, "PRIM")?;
    port.reads(0x14, 1, "INTE")?;
    port.reads(0x18, 0, "INTF")?;
    port.reads(0x1C, 0, "INTS")
}

fn output(wrong: Option<Wrong>) -> Result<(), String> {
    for (hz, divide, multiply, last, wanted) in [
        (12_000_000, 1, 125, [5, 2], 150_000_000),
        (12_000_000, 1, 125, [6, 2], 125_000_000),
        (32_000_000, 2, 75, [4, 2], 150_000_000),
        (12_000_000, 1, 100, [5, 5], 48_000_000),
        (12_000_000, 1, 100, [6, 2], 100_000_000),
        (12_000_000, 1, 133, [7, 7], 32_571_428),
        (50_000_000, 5, 150, [4, 3], 125_000_000),
        (48_000_000, 7, 128, [1, 1], 877_714_285),
    ] {
        let mut port = Port::started(wrong);
        port.set(hz, divide, multiply, last)?;
        port.gives(
            Some(wanted),
            &format!("{hz} / {divide} x {multiply} / {last:?}"),
        )?;
    }
    Ok(())
}

fn lock(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.lock(false, "powered down")?;
    port.set(12 * MHZ, 1, 125, [6, 2])?;
    port.lock(true, "running")?;
    held(port.block.is_locked(), || {
        "CS has the lock, and the model has not".into()
    })
}

/// The choice: at once.
fn lock_delay(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = system(wrong)?;
    port.lock(true, "at the first look")?;
    port.writes(FBDIV_INT, 100)?;
    port.lock(true, "and after another factor")
}

/// The choice: no lock and no clock.
fn range(wrong: Option<Wrong>) -> Result<(), String> {
    for (hz, divide, multiply, locks) in [
        (5_000_000, 1, 150, true),
        (4_999_999, 1, 151, false),
        (10_000_000, 2, 150, true),
        (12_000_000, 3, 200, false),
        (12_000_000, 1, 62, false),
        (12_000_000, 1, 63, true),
        (12_000_000, 1, 133, true),
        (12_000_000, 1, 134, false),
        (50_000_000, 1, 15, false),
        (50_000_000, 1, 16, true),
        (5_000_000, 1, 320, true),
        (5_000_000, 1, 321, false),
    ] {
        let mut port = Port::started(wrong);
        port.set(hz, divide, multiply, [1, 1])?;
        let why = format!("{hz} / {divide} x {multiply}");
        port.lock(locks, &why)?;
        let clock = hz * u64::from(multiply) / u64::from(divide);
        port.gives(locks.then_some(clock), &why)?;
    }
    Ok(())
}

/// The choice: as with any setting that is not allowed.
fn refdiv_0(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = system(wrong)?;
    port.writes(CS, 0)?;
    port.lock(false, "a divider of 0")?;
    port.gives(None, "a divider of 0")
}

/// The choice: no clock.
fn postdiv_0(wrong: Option<Wrong>) -> Result<(), String> {
    for prim in [0x0006_0000, 0x0000_2000, 0] {
        let mut port = system(wrong)?;
        port.writes(PRIM, prim)?;
        port.gives(None, "a last divider of 0")?;
    }
    Ok(())
}

fn power(wrong: Option<Wrong>) -> Result<(), String> {
    for bit in [PD, VCOPD] {
        let mut port = system(wrong)?;
        port.writes(PWR, bit)?;
        port.lock(false, "powered down")?;
        port.gives(None, "powered down")?;
        port.writes(PWR, 0)?;
        port.gives(Some(125 * MHZ), "powered up")?;
    }
    Ok(())
}

fn postdiv_power(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = system(wrong)?;
    port.writes(PWR, POSTDIVPD)?;
    port.lock(true, "the oscillator runs")?;
    port.gives(None, "without the last dividers")
}

fn modulator(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = system(wrong)?;
    for pwr in [DSMPD, 0] {
        port.writes(PWR, pwr)?;
        port.lock(true, "the modulator makes no difference")?;
        port.gives(Some(125 * MHZ), "the modulator makes no difference")?;
    }
    Ok(())
}

fn bypass(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.set(24 * MHZ, 2, 125, [6, 2])?;
    port.writes(CS, BYPASS | 2)?;
    port.gives(Some(24 * MHZ), "the reference itself")?;
    port.lock(true, "and the oscillator runs on")
}

fn bypass_power(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = system(wrong)?;
    port.writes(CS, BYPASS | 1)?;
    port.writes(PWR, VCOPD | POSTDIVPD | DSMPD)?;
    port.gives(
        Some(12 * MHZ),
        "it needs neither the oscillator nor the dividers",
    )
}

/// The choice: no clock.
fn bypass_off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = system(wrong)?;
    port.writes(CS, BYPASS | 1)?;
    port.writes(PWR, PD)?;
    port.gives(None, "the whole PLL is powered down")
}

/// The choice: no lock and no clock, with the bypass either.
fn no_reference(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = system(wrong)?;
    port.block.set_reference(None);
    port.lock(false, "no reference")?;
    port.gives(None, "no reference")?;
    port.writes(CS, BYPASS | 1)?;
    port.gives(None, "no reference to pass on")
}

fn loss(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = system(wrong)?;
    port.lost(false, "while it runs")?;
    port.block.set_reference(None);
    port.lost(true, "the crystal has stopped")?;
    port.block.set_reference(Some(12 * MHZ));
    port.lock(true, "it runs again")?;
    port.lost(true, "and the flag stays")
}

/// The choice: only the moment counts in which a lock is lost.
fn loss_level(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.lost(false, "it was never locked")?;
    port.set(12 * MHZ, 1, 125, [6, 2])?;
    port.block.set_reference(None);
    port.writes(INTR, 1)?;
    port.lock(false, "no reference")?;
    port.lost(false, "cleared, though there is no lock yet")
}

/// The choice: it is a loss too.
fn loss_wanted(wrong: Option<Wrong>) -> Result<(), String> {
    for bit in [PD, VCOPD] {
        let mut port = system(wrong)?;
        port.writes(PWR, bit)?;
        port.lost(true, "powered down")?;
    }
    Ok(())
}

fn loss_clear(wrong: Option<Wrong>) -> Result<(), String> {
    for (offset, one) in [(CS, LOCK_N), (INTR, 1)] {
        let mut port = system(wrong)?;
        port.block.set_reference(None);
        for zero in [0, !one] {
            port.writes(offset, zero)?;
            port.lost(true, "a 0 leaves it")?;
        }
        port.writes(offset, one)?;
        port.lost(false, "a 1 clears it")?;
    }
    Ok(())
}

/// The choice: it is one.
fn loss_one_flag(wrong: Option<Wrong>) -> Result<(), String> {
    for (offset, one) in [(CS, LOCK_N | 1), (INTR, 1)] {
        let mut port = system(wrong)?;
        port.block.set_reference(None);
        port.lost(true, "both show it")?;
        port.writes(offset, one)?;
        port.lost(false, "a 1 at either clears both")?;
    }
    Ok(())
}

/// The choice: a 1 clears it at each of the four places.
fn flag_place(wrong: Option<Wrong>) -> Result<(), String> {
    for (offset, one) in [(CS, LOCK_N), (INTR, 1)] {
        for place in 0..4 {
            let mut port = system(wrong)?;
            port.block.set_reference(None);
            port.writes(offset + place * PLACE, 0)?;
            port.lost(true, "a 0 leaves it")?;
            port.writes(offset + place * PLACE, one)?;
            port.lost(false, "a 1 clears it")?;
        }
    }
    Ok(())
}

fn interrupt(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = system(wrong)?;
    port.writes(INTE, 1)?;
    port.asks(false, "enabled, and nothing was lost")?;
    port.block.set_reference(None);
    port.asks(true, "lost and enabled")?;
    port.writes(INTE, 0)?;
    port.asks(false, "lost and not enabled")?;
    port.writes(INTR, 1)?;
    port.writes(INTF, 1)?;
    port.asks(true, "forced, and not enabled")?;
    port.writes(INTF, 0)?;
    port.asks(false, "no longer forced")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for why in ["after a power-up", "after a reset"] {
        port.reads(CS, 0x0000_0001, why)?;
        port.reads(PWR, 0x0000_002D, why)?;
        port.reads(FBDIV_INT, 0, why)?;
        port.reads(PRIM, 0x0007_7000, why)?;
        port.lost(false, why)?;
        port.reads(INTE, 0, why)?;
        port.reads(INTF, 0, why)?;
        port.asks(false, why)?;
        port.gives(None, why)?;
        port.set(12 * MHZ, 1, 125, [6, 2])?;
        port.block.set_reference(None);
        port.writes(INTE, 1)?;
        port.writes(INTF, 1)?;
        port.block.reset();
    }
    Ok(())
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract = include_str!("../../../../profiles/rp2350-pll-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
