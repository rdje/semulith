//! The PLL's contract checks, realized (`MCU-RP2040.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::rp2040_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the PLLs that each break one of the contract's obligations.
//!
//! Where the data sheet leaves a point open, the examination holds the model to its own choice, which is not a
//! fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::rp2040_bus::tests::Fault;

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-PLL-MAP-POS",
        obligation: "OB-PLL-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-PLL-MAP-NEG",
        obligation: "OB-PLL-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-PLL-ALIAS-POS",
        obligation: "OB-PLL-ALIAS",
        evidence: Evidence::Keeps(alias),
    },
    ContractCheck {
        id: "CHK-PLL-ALIAS-NEG",
        obligation: "OB-PLL-ALIAS",
        evidence: Evidence::Refuses(alias, Wrong::Bus(Fault::PlacesExchanged)),
    },
    ContractCheck {
        id: "CHK-PLL-ALIAS-READ-POS",
        obligation: "OB-PLL-ALIAS-READ",
        evidence: Evidence::Keeps(alias_read),
    },
    ContractCheck {
        id: "CHK-PLL-ALIAS-READ-NEG",
        obligation: "OB-PLL-ALIAS-READ",
        evidence: Evidence::Refuses(alias_read, Wrong::Bus(Fault::OtherPlacesReadZero)),
    },
    ContractCheck {
        id: "CHK-PLL-NARROW-WRITE-POS",
        obligation: "OB-PLL-NARROW-WRITE",
        evidence: Evidence::Keeps(narrow_write),
    },
    ContractCheck {
        id: "CHK-PLL-NARROW-WRITE-NEG",
        obligation: "OB-PLL-NARROW-WRITE",
        evidence: Evidence::Refuses(narrow_write, Wrong::Bus(Fault::NarrowWritesItsBytes)),
    },
    ContractCheck {
        id: "CHK-PLL-NARROW-READ-POS",
        obligation: "OB-PLL-NARROW-READ",
        evidence: Evidence::Keeps(narrow_read),
    },
    ContractCheck {
        id: "CHK-PLL-NARROW-READ-NEG",
        obligation: "OB-PLL-NARROW-READ",
        evidence: Evidence::Refuses(narrow_read, Wrong::Bus(Fault::NarrowReadsTheLowest)),
    },
    ContractCheck {
        id: "CHK-PLL-ACCESS-OTHER-POS",
        obligation: "OB-PLL-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-PLL-ACCESS-OTHER-NEG",
        obligation: "OB-PLL-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-PLL-RESERVED-POS",
        obligation: "OB-PLL-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-PLL-RESERVED-NEG",
        obligation: "OB-PLL-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-PLL-RESERVED-BITS-POS",
        obligation: "OB-PLL-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-PLL-RESERVED-BITS-NEG",
        obligation: "OB-PLL-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-PLL-READ-ONLY-POS",
        obligation: "OB-PLL-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-PLL-READ-ONLY-NEG",
        obligation: "OB-PLL-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-PLL-OUTPUT-POS",
        obligation: "OB-PLL-OUTPUT",
        evidence: Evidence::Keeps(output),
    },
    ContractCheck {
        id: "CHK-PLL-OUTPUT-NEG",
        obligation: "OB-PLL-OUTPUT",
        evidence: Evidence::Refuses(output, Wrong::OneLastDivider),
    },
    ContractCheck {
        id: "CHK-PLL-LOCK-POS",
        obligation: "OB-PLL-LOCK",
        evidence: Evidence::Keeps(lock),
    },
    ContractCheck {
        id: "CHK-PLL-LOCK-NEG",
        obligation: "OB-PLL-LOCK",
        evidence: Evidence::Refuses(lock, Wrong::NeverLocked),
    },
    ContractCheck {
        id: "CHK-PLL-LOCK-DELAY-POS",
        obligation: "OB-PLL-LOCK-DELAY",
        evidence: Evidence::Keeps(lock_delay),
    },
    ContractCheck {
        id: "CHK-PLL-LOCK-DELAY-NEG",
        obligation: "OB-PLL-LOCK-DELAY",
        evidence: Evidence::Refuses(lock_delay, Wrong::LocksLater),
    },
    ContractCheck {
        id: "CHK-PLL-RANGE-POS",
        obligation: "OB-PLL-RANGE",
        evidence: Evidence::Keeps(range),
    },
    ContractCheck {
        id: "CHK-PLL-RANGE-NEG",
        obligation: "OB-PLL-RANGE",
        evidence: Evidence::Refuses(range, Wrong::AnySettingLocks),
    },
    ContractCheck {
        id: "CHK-PLL-REFDIV-0-POS",
        obligation: "OB-PLL-REFDIV-0",
        evidence: Evidence::Keeps(refdiv_0),
    },
    ContractCheck {
        id: "CHK-PLL-REFDIV-0-NEG",
        obligation: "OB-PLL-REFDIV-0",
        evidence: Evidence::Refuses(refdiv_0, Wrong::NoDividerIsOne),
    },
    ContractCheck {
        id: "CHK-PLL-POSTDIV-0-POS",
        obligation: "OB-PLL-POSTDIV-0",
        evidence: Evidence::Keeps(postdiv_0),
    },
    ContractCheck {
        id: "CHK-PLL-POSTDIV-0-NEG",
        obligation: "OB-PLL-POSTDIV-0",
        evidence: Evidence::Refuses(postdiv_0, Wrong::NoLastDividerIsOne),
    },
    ContractCheck {
        id: "CHK-PLL-POWER-POS",
        obligation: "OB-PLL-POWER",
        evidence: Evidence::Keeps(power),
    },
    ContractCheck {
        id: "CHK-PLL-POWER-NEG",
        obligation: "OB-PLL-POWER",
        evidence: Evidence::Refuses(power, Wrong::RunsWithoutPower),
    },
    ContractCheck {
        id: "CHK-PLL-POSTDIV-POWER-POS",
        obligation: "OB-PLL-POSTDIV-POWER",
        evidence: Evidence::Keeps(postdiv_power),
    },
    ContractCheck {
        id: "CHK-PLL-POSTDIV-POWER-NEG",
        obligation: "OB-PLL-POSTDIV-POWER",
        evidence: Evidence::Refuses(postdiv_power, Wrong::DividesWithoutPower),
    },
    ContractCheck {
        id: "CHK-PLL-MODULATOR-POS",
        obligation: "OB-PLL-MODULATOR",
        evidence: Evidence::Keeps(modulator),
    },
    ContractCheck {
        id: "CHK-PLL-MODULATOR-NEG",
        obligation: "OB-PLL-MODULATOR",
        evidence: Evidence::Refuses(modulator, Wrong::NeedsTheModulator),
    },
    ContractCheck {
        id: "CHK-PLL-BYPASS-POS",
        obligation: "OB-PLL-BYPASS",
        evidence: Evidence::Keeps(bypass),
    },
    ContractCheck {
        id: "CHK-PLL-BYPASS-NEG",
        obligation: "OB-PLL-BYPASS",
        evidence: Evidence::Refuses(bypass, Wrong::BypassIsDivided),
    },
    ContractCheck {
        id: "CHK-PLL-BYPASS-POWER-POS",
        obligation: "OB-PLL-BYPASS-POWER",
        evidence: Evidence::Keeps(bypass_power),
    },
    ContractCheck {
        id: "CHK-PLL-BYPASS-POWER-NEG",
        obligation: "OB-PLL-BYPASS-POWER",
        evidence: Evidence::Refuses(bypass_power, Wrong::BypassNeedsTheOscillator),
    },
    ContractCheck {
        id: "CHK-PLL-BYPASS-OFF-POS",
        obligation: "OB-PLL-BYPASS-OFF",
        evidence: Evidence::Keeps(bypass_off),
    },
    ContractCheck {
        id: "CHK-PLL-BYPASS-OFF-NEG",
        obligation: "OB-PLL-BYPASS-OFF",
        evidence: Evidence::Refuses(bypass_off, Wrong::BypassNeedsNoPower),
    },
    ContractCheck {
        id: "CHK-PLL-NO-REFERENCE-POS",
        obligation: "OB-PLL-NO-REFERENCE",
        evidence: Evidence::Keeps(no_reference),
    },
    ContractCheck {
        id: "CHK-PLL-NO-REFERENCE-NEG",
        obligation: "OB-PLL-NO-REFERENCE",
        evidence: Evidence::Refuses(no_reference, Wrong::RunsWithoutReference),
    },
    ContractCheck {
        id: "CHK-PLL-RESET-POS",
        obligation: "OB-PLL-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-PLL-RESET-NEG",
        obligation: "OB-PLL-RESET",
        evidence: Evidence::Refuses(reset, Wrong::StartsPowered),
    },
];

impl Port {
    /// A PLL that runs with these settings: the reference in Hz, its divider, the factor, the last two dividers.
    fn set(&mut self, hz: u64, divide: u32, multiply: u32, last: [u32; 2]) -> Result<(), String> {
        self.block.pll.set_reference(Some(hz));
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
    port.reads(0x0, 0x0000_0102, "CS")?;
    port.reads(0x4, 0x0000_0009, "PWR")?;
    port.reads(0x8, 0x0000_0345, "FBDIV_INT")?;
    port.reads(0xC, 0x0002_5000, "PRIM")
}

fn output(wrong: Option<Wrong>) -> Result<(), String> {
    for (hz, divide, multiply, last, wanted) in [
        (12_000_000, 1, 125, [6, 2], 125_000_000),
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
    port.block.pll.set_reference(None);
    port.lock(false, "no reference")?;
    port.gives(None, "no reference")?;
    port.writes(CS, BYPASS | 1)?;
    port.gives(None, "no reference to pass on")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for why in ["after a power-up", "after a reset"] {
        port.reads(CS, 0x0000_0001, why)?;
        port.reads(PWR, 0x0000_002D, why)?;
        port.reads(FBDIV_INT, 0, why)?;
        port.reads(PRIM, 0x0007_7000, why)?;
        port.gives(None, why)?;
        port.set(12 * MHZ, 1, 125, [6, 2])?;
        port.block.reset();
    }
    Ok(())
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract = include_str!("../../../../profiles/rp2040-pll-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
