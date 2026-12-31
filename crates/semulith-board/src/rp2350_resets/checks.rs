//! The reset controller's contract checks, realized (`MCU-RP2350.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::rp2040_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the blocks that each break one of the contract's obligations.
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
        id: "CHK-RST2-MAP-POS",
        obligation: "OB-RST2-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-RST2-MAP-NEG",
        obligation: "OB-RST2-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-RST2-ALIAS-POS",
        obligation: "OB-RST2-ALIAS",
        evidence: Evidence::Keeps(alias),
    },
    ContractCheck {
        id: "CHK-RST2-ALIAS-NEG",
        obligation: "OB-RST2-ALIAS",
        evidence: Evidence::Refuses(alias, Wrong::Bus(Fault::PlacesExchanged)),
    },
    ContractCheck {
        id: "CHK-RST2-ALIAS-READ-POS",
        obligation: "OB-RST2-ALIAS-READ",
        evidence: Evidence::Keeps(alias_read),
    },
    ContractCheck {
        id: "CHK-RST2-ALIAS-READ-NEG",
        obligation: "OB-RST2-ALIAS-READ",
        evidence: Evidence::Refuses(alias_read, Wrong::Bus(Fault::OtherPlacesReadZero)),
    },
    ContractCheck {
        id: "CHK-RST2-NARROW-WRITE-POS",
        obligation: "OB-RST2-NARROW-WRITE",
        evidence: Evidence::Keeps(narrow_write),
    },
    ContractCheck {
        id: "CHK-RST2-NARROW-WRITE-NEG",
        obligation: "OB-RST2-NARROW-WRITE",
        evidence: Evidence::Refuses(narrow_write, Wrong::Bus(Fault::NarrowWritesItsBytes)),
    },
    ContractCheck {
        id: "CHK-RST2-NARROW-READ-POS",
        obligation: "OB-RST2-NARROW-READ",
        evidence: Evidence::Keeps(narrow_read),
    },
    ContractCheck {
        id: "CHK-RST2-NARROW-READ-NEG",
        obligation: "OB-RST2-NARROW-READ",
        evidence: Evidence::Refuses(narrow_read, Wrong::Bus(Fault::NarrowReadsTheLowest)),
    },
    ContractCheck {
        id: "CHK-RST2-ACCESS-OTHER-POS",
        obligation: "OB-RST2-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-RST2-ACCESS-OTHER-NEG",
        obligation: "OB-RST2-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-RST2-RESERVED-POS",
        obligation: "OB-RST2-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-RST2-RESERVED-NEG",
        obligation: "OB-RST2-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-RST2-RESERVED-BITS-POS",
        obligation: "OB-RST2-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-RST2-RESERVED-BITS-NEG",
        obligation: "OB-RST2-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-RST2-READ-ONLY-POS",
        obligation: "OB-RST2-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-RST2-READ-ONLY-NEG",
        obligation: "OB-RST2-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-RST2-PARTS-POS",
        obligation: "OB-RST2-PARTS",
        evidence: Evidence::Keeps(parts),
    },
    ContractCheck {
        id: "CHK-RST2-PARTS-NEG",
        obligation: "OB-RST2-PARTS",
        evidence: Evidence::Refuses(parts, Wrong::PartsReversed),
    },
    ContractCheck {
        id: "CHK-RST2-HOLD-POS",
        obligation: "OB-RST2-HOLD",
        evidence: Evidence::Keeps(hold),
    },
    ContractCheck {
        id: "CHK-RST2-HOLD-NEG",
        obligation: "OB-RST2-HOLD",
        evidence: Evidence::Refuses(hold, Wrong::HeldWhileClear),
    },
    ContractCheck {
        id: "CHK-RST2-DONE-POS",
        obligation: "OB-RST2-DONE",
        evidence: Evidence::Keeps(done),
    },
    ContractCheck {
        id: "CHK-RST2-DONE-NEG",
        obligation: "OB-RST2-DONE",
        evidence: Evidence::Refuses(done, Wrong::DoneMeansHeld),
    },
    ContractCheck {
        id: "CHK-RST2-DONE-DELAY-POS",
        obligation: "OB-RST2-DONE-DELAY",
        evidence: Evidence::Keeps(done_delay),
    },
    ContractCheck {
        id: "CHK-RST2-DONE-DELAY-NEG",
        obligation: "OB-RST2-DONE-DELAY",
        evidence: Evidence::Refuses(done_delay, Wrong::DoneLater),
    },
    ContractCheck {
        id: "CHK-RST2-WATCHDOG-POS",
        obligation: "OB-RST2-WATCHDOG",
        evidence: Evidence::Keeps(watchdog),
    },
    ContractCheck {
        id: "CHK-RST2-WATCHDOG-NEG",
        obligation: "OB-RST2-WATCHDOG",
        evidence: Evidence::Refuses(watchdog, Wrong::WatchdogResetsAll),
    },
    ContractCheck {
        id: "CHK-RST2-WATCHDOG-HELD-POS",
        obligation: "OB-RST2-WATCHDOG-HELD",
        evidence: Evidence::Keeps(watchdog_held),
    },
    ContractCheck {
        id: "CHK-RST2-WATCHDOG-HELD-NEG",
        obligation: "OB-RST2-WATCHDOG-HELD",
        evidence: Evidence::Refuses(watchdog_held, Wrong::WatchdogLetsGo),
    },
    ContractCheck {
        id: "CHK-RST2-WATCHDOG-SELECT-POS",
        obligation: "OB-RST2-WATCHDOG-SELECT",
        evidence: Evidence::Keeps(watchdog_select),
    },
    ContractCheck {
        id: "CHK-RST2-WATCHDOG-SELECT-NEG",
        obligation: "OB-RST2-WATCHDOG-SELECT",
        evidence: Evidence::Refuses(watchdog_select, Wrong::WatchdogForgets),
    },
    ContractCheck {
        id: "CHK-RST2-RESET-POS",
        obligation: "OB-RST2-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-RST2-RESET-NEG",
        obligation: "OB-RST2-RESET",
        evidence: Evidence::Refuses(reset, Wrong::StartsFree),
    },
];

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

/// Every part, in the order of the bits of Table 535.
pub(super) const EVERY: [Part; 29] = [
    Part::Adc,
    Part::Busctrl,
    Part::Dma,
    Part::Hstx,
    Part::I2c0,
    Part::I2c1,
    Part::IoBank0,
    Part::IoQspi,
    Part::Jtag,
    Part::PadsBank0,
    Part::PadsQspi,
    Part::Pio0,
    Part::Pio1,
    Part::Pio2,
    Part::PllSys,
    Part::PllUsb,
    Part::Pwm,
    Part::Sha256,
    Part::Spi0,
    Part::Spi1,
    Part::Syscfg,
    Part::Sysinfo,
    Part::Tbman,
    Part::Timer0,
    Part::Timer1,
    Part::Trng,
    Part::Uart0,
    Part::Uart1,
    Part::Usbctrl,
];

impl Port {
    /// Hold the parts that are in reset to `wanted`, one bit for each.
    fn holds(&self, wanted: u32, why: &str) -> Result<(), String> {
        for (bit, part) in EVERY.into_iter().enumerate() {
            held(self.is_held(part) == (wanted >> bit & 1 != 0), || {
                format!(
                    "{why}: {part:?} is {}",
                    if self.is_held(part) { "held" } else { "free" }
                )
            })?;
        }
        Ok(())
    }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(0x0, 0x0123_4567)?;
    port.writes(0x4, 0x0055_AA33)?;
    port.reads(0x0, 0x0123_4567, "RESET")?;
    port.reads(0x4, 0x0055_AA33, "WDSEL")?;
    port.reads(0x8, 0x1EDC_BA98, "RESET_DONE")
}

fn parts(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for bit in 0..29 {
        port.writes(RESET, 1 << bit)?;
        port.holds(1 << bit, "one bit is set")?;
    }
    Ok(())
}

fn hold(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(RESET, 0x1BFF_FDBF)?;
    port.holds(0x1BFF_FDBF, "a part is held while its bit is set")?;
    port.writes(RESET, 0)?;
    port.holds(0, "all are let go")
}

fn done(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(RESET_DONE, 0, "all are held")?;
    port.writes(RESET, 0x1BFF_FFBF)?;
    port.reads(RESET_DONE, 0x0400_0040, "two are out of reset")
}

/// The choice: at the first look.
fn done_delay(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(RESET, 0)?;
    port.reads(RESET_DONE, PARTS, "at once")
}

fn watchdog(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(RESET, 0)?;
    port.writes(WDSEL, 0x0060_0400)?;
    port.holds(0, "the choice alone does nothing")?;
    let put_back = port.watchdog_fires();
    held(put_back == 0x0060_0400, || {
        format!("the watchdog resets {put_back:#x}")
    })
}

/// The choice: until a program lets them go.
fn watchdog_held(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(RESET, 0x0000_0001)?;
    port.writes(WDSEL, 0x0060_0400)?;
    port.watchdog_fires();
    port.reads(RESET, 0x0060_0401, "held after the watchdog")?;
    port.reads(RESET_DONE, 0x1F9F_FBFE, "and not out of reset")
}

/// The choice: it stays.
fn watchdog_select(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(WDSEL, 0x0060_0400)?;
    port.watchdog_fires();
    port.reads(WDSEL, 0x0060_0400, "after the watchdog")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(RESET, PARTS, "after a power-up")?;
    port.writes(RESET, 0)?;
    port.writes(WDSEL, PARTS)?;
    port.reset();
    port.reads(RESET, PARTS, "every part is held")?;
    port.reads(WDSEL, 0, "the watchdog resets none")?;
    port.reads(RESET_DONE, 0, "none is out of reset")
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/rp2350-resets-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
