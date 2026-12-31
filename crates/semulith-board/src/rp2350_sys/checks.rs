//! The contract checks of the identity and the settings of the chip, realized (`MCU-RP2350.2`).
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
        id: "CHK-SYS2-MAP-POS",
        obligation: "OB-SYS2-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-SYS2-MAP-NEG",
        obligation: "OB-SYS2-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-SYS2-ALIAS-POS",
        obligation: "OB-SYS2-ALIAS",
        evidence: Evidence::Keeps(alias),
    },
    ContractCheck {
        id: "CHK-SYS2-ALIAS-NEG",
        obligation: "OB-SYS2-ALIAS",
        evidence: Evidence::Refuses(alias, Wrong::Bus(Fault::PlacesExchanged)),
    },
    ContractCheck {
        id: "CHK-SYS2-ALIAS-READ-POS",
        obligation: "OB-SYS2-ALIAS-READ",
        evidence: Evidence::Keeps(alias_read),
    },
    ContractCheck {
        id: "CHK-SYS2-ALIAS-READ-NEG",
        obligation: "OB-SYS2-ALIAS-READ",
        evidence: Evidence::Refuses(alias_read, Wrong::Bus(Fault::OtherPlacesReadZero)),
    },
    ContractCheck {
        id: "CHK-SYS2-NARROW-WRITE-POS",
        obligation: "OB-SYS2-NARROW-WRITE",
        evidence: Evidence::Keeps(narrow_write),
    },
    ContractCheck {
        id: "CHK-SYS2-NARROW-WRITE-NEG",
        obligation: "OB-SYS2-NARROW-WRITE",
        evidence: Evidence::Refuses(narrow_write, Wrong::Bus(Fault::NarrowWritesItsBytes)),
    },
    ContractCheck {
        id: "CHK-SYS2-NARROW-READ-POS",
        obligation: "OB-SYS2-NARROW-READ",
        evidence: Evidence::Keeps(narrow_read),
    },
    ContractCheck {
        id: "CHK-SYS2-NARROW-READ-NEG",
        obligation: "OB-SYS2-NARROW-READ",
        evidence: Evidence::Refuses(narrow_read, Wrong::Bus(Fault::NarrowReadsTheLowest)),
    },
    ContractCheck {
        id: "CHK-SYS2-ACCESS-OTHER-POS",
        obligation: "OB-SYS2-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-SYS2-ACCESS-OTHER-NEG",
        obligation: "OB-SYS2-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-SYS2-RESERVED-POS",
        obligation: "OB-SYS2-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-SYS2-RESERVED-NEG",
        obligation: "OB-SYS2-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-SYS2-RESERVED-BITS-POS",
        obligation: "OB-SYS2-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-SYS2-RESERVED-BITS-NEG",
        obligation: "OB-SYS2-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-SYS2-READ-ONLY-POS",
        obligation: "OB-SYS2-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-SYS2-READ-ONLY-NEG",
        obligation: "OB-SYS2-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-SYS2-CHIP-POS",
        obligation: "OB-SYS2-CHIP",
        evidence: Evidence::Keeps(chip),
    },
    ContractCheck {
        id: "CHK-SYS2-CHIP-NEG",
        obligation: "OB-SYS2-CHIP",
        evidence: Evidence::Refuses(chip, Wrong::RevisionIsLowest),
    },
    ContractCheck {
        id: "CHK-SYS2-CHIP-VALUE-POS",
        obligation: "OB-SYS2-CHIP-VALUE",
        evidence: Evidence::Keeps(chip_value),
    },
    ContractCheck {
        id: "CHK-SYS2-CHIP-VALUE-NEG",
        obligation: "OB-SYS2-CHIP-VALUE",
        evidence: Evidence::Refuses(chip_value, Wrong::SecondRevision),
    },
    ContractCheck {
        id: "CHK-SYS2-PACKAGE-POS",
        obligation: "OB-SYS2-PACKAGE",
        evidence: Evidence::Keeps(package),
    },
    ContractCheck {
        id: "CHK-SYS2-PACKAGE-NEG",
        obligation: "OB-SYS2-PACKAGE",
        evidence: Evidence::Refuses(package, Wrong::PackagesExchanged),
    },
    ContractCheck {
        id: "CHK-SYS2-GIT-VALUE-POS",
        obligation: "OB-SYS2-GIT-VALUE",
        evidence: Evidence::Keeps(git_value),
    },
    ContractCheck {
        id: "CHK-SYS2-GIT-VALUE-NEG",
        obligation: "OB-SYS2-GIT-VALUE",
        evidence: Evidence::Refuses(git_value, Wrong::GitHasAHash),
    },
    ContractCheck {
        id: "CHK-SYS2-PLATFORM-VALUE-POS",
        obligation: "OB-SYS2-PLATFORM-VALUE",
        evidence: Evidence::Keeps(platform_value),
    },
    ContractCheck {
        id: "CHK-SYS2-PLATFORM-VALUE-NEG",
        obligation: "OB-SYS2-PLATFORM-VALUE",
        evidence: Evidence::Refuses(platform_value, Wrong::PlatformIsAsic),
    },
    ContractCheck {
        id: "CHK-SYS2-TBMAN-POS",
        obligation: "OB-SYS2-TBMAN",
        evidence: Evidence::Keeps(tbman),
    },
    ContractCheck {
        id: "CHK-SYS2-TBMAN-NEG",
        obligation: "OB-SYS2-TBMAN",
        evidence: Evidence::Refuses(tbman, Wrong::TbmanIsAnFpga),
    },
    ContractCheck {
        id: "CHK-SYS2-BYPASS-POS",
        obligation: "OB-SYS2-BYPASS",
        evidence: Evidence::Keeps(bypass),
    },
    ContractCheck {
        id: "CHK-SYS2-BYPASS-NEG",
        obligation: "OB-SYS2-BYPASS",
        evidence: Evidence::Refuses(bypass, Wrong::HighPinsComeFirst),
    },
    ContractCheck {
        id: "CHK-SYS2-HALTED-POS",
        obligation: "OB-SYS2-HALTED",
        evidence: Evidence::Keeps(halted),
    },
    ContractCheck {
        id: "CHK-SYS2-HALTED-NEG",
        obligation: "OB-SYS2-HALTED",
        evidence: Evidence::Refuses(halted, Wrong::HaltsExchanged),
    },
    ContractCheck {
        id: "CHK-SYS2-FORCE-POS",
        obligation: "OB-SYS2-FORCE",
        evidence: Evidence::Keeps(force),
    },
    ContractCheck {
        id: "CHK-SYS2-FORCE-NEG",
        obligation: "OB-SYS2-FORCE",
        evidence: Evidence::Refuses(force, Wrong::AlwaysAttached),
    },
    ContractCheck {
        id: "CHK-SYS2-SWDO-POS",
        obligation: "OB-SYS2-SWDO",
        evidence: Evidence::Keeps(swdo),
    },
    ContractCheck {
        id: "CHK-SYS2-SWDO-NEG",
        obligation: "OB-SYS2-SWDO",
        evidence: Evidence::Refuses(swdo, Wrong::OutputIsTurned),
    },
    ContractCheck {
        id: "CHK-SYS2-SWDO-FREE-POS",
        obligation: "OB-SYS2-SWDO-FREE",
        evidence: Evidence::Keeps(swdo_free),
    },
    ContractCheck {
        id: "CHK-SYS2-SWDO-FREE-NEG",
        obligation: "OB-SYS2-SWDO-FREE",
        evidence: Evidence::Refuses(swdo_free, Wrong::SwdoNeedsAttach),
    },
    ContractCheck {
        id: "CHK-SYS2-POWER-POS",
        obligation: "OB-SYS2-POWER",
        evidence: Evidence::Keeps(power),
    },
    ContractCheck {
        id: "CHK-SYS2-POWER-NEG",
        obligation: "OB-SYS2-POWER",
        evidence: Evidence::Refuses(power, Wrong::MemoriesInAnotherOrder),
    },
    ContractCheck {
        id: "CHK-SYS2-POWER-REST-POS",
        obligation: "OB-SYS2-POWER-REST",
        evidence: Evidence::Keeps(power_rest),
    },
    ContractCheck {
        id: "CHK-SYS2-POWER-REST-NEG",
        obligation: "OB-SYS2-POWER-REST",
        evidence: Evidence::Refuses(power_rest, Wrong::RestStaysOn),
    },
    ContractCheck {
        id: "CHK-SYS2-AUX-POWMAN-POS",
        obligation: "OB-SYS2-AUX-POWMAN",
        evidence: Evidence::Keeps(aux_powman),
    },
    ContractCheck {
        id: "CHK-SYS2-AUX-POWMAN-NEG",
        obligation: "OB-SYS2-AUX-POWMAN",
        evidence: Evidence::Refuses(aux_powman, Wrong::PowmanKeepsItsClock),
    },
    ContractCheck {
        id: "CHK-SYS2-AUX-RANDOM-POS",
        obligation: "OB-SYS2-AUX-RANDOM",
        evidence: Evidence::Keeps(aux_random),
    },
    ContractCheck {
        id: "CHK-SYS2-AUX-RANDOM-NEG",
        obligation: "OB-SYS2-AUX-RANDOM",
        evidence: Evidence::Refuses(aux_random, Wrong::MixedWhenSet),
    },
    ContractCheck {
        id: "CHK-SYS2-AUX-OTP-POS",
        obligation: "OB-SYS2-AUX-OTP",
        evidence: Evidence::Keeps(aux_otp),
    },
    ContractCheck {
        id: "CHK-SYS2-AUX-OTP-NEG",
        obligation: "OB-SYS2-AUX-OTP",
        evidence: Evidence::Refuses(aux_otp, Wrong::SupplyAlwaysCounts),
    },
    ContractCheck {
        id: "CHK-SYS2-AUX-SPARE-POS",
        obligation: "OB-SYS2-AUX-SPARE",
        evidence: Evidence::Keeps(aux_spare),
    },
    ContractCheck {
        id: "CHK-SYS2-AUX-SPARE-NEG",
        obligation: "OB-SYS2-AUX-SPARE",
        evidence: Evidence::Refuses(aux_spare, Wrong::SpareBitsAreGone),
    },
    ContractCheck {
        id: "CHK-SYS2-RESET-POS",
        obligation: "OB-SYS2-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-SYS2-RESET-NEG",
        obligation: "OB-SYS2-RESET",
        evidence: Evidence::Refuses(reset, Wrong::StartsAttached),
    },
];

impl Port {
    /// `SYSINFO` of the chip with 60 pins reads `wanted` at `offset`.
    fn knows(&self, offset: u64, wanted: u32) -> Result<(), String> {
        let word = self.block.identity(Package::Qfn60, offset);
        held(word == Some(wanted), || {
            format!("SYSINFO at {offset:#x} reads {word:x?}, not {wanted:#x}")
        })
    }

    /// With `data` in `AUXCTRL` the three switches do this.
    fn does(&mut self, data: u32, wanted: [bool; 3]) -> Result<(), String> {
        self.writes(AUXCTRL, data)?;
        let does = self.block.auxiliary();
        held(does == wanted, || {
            format!("with {data:#x} in AUXCTRL the switches are {does:?}")
        })
    }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let words = [
        (0x4, 0x44),
        (0x8, 0x5500_1234),
        (0xC, 0x6),
        (0x10, 0x77),
        (0x14, 0x5),
    ];
    for (at, data) in words {
        port.writes(at, data)?;
    }
    for (at, data) in words {
        port.reads(at, data, "what was written there")?;
    }
    held(port.block.bypassed() == 0x5500_1234_0000_0044, || {
        format!("the pins are {:#x}", port.block.bypassed())
    })?;
    port.reads(0x0, 0, "no processor is halted")?;
    for at in [0x0, 0x4, 0x8, 0x14] {
        let word = port.block.identity(Package::Qfn60, at);
        held(word.is_some(), || {
            format!("SYSINFO has no register at {at:#x}")
        })?;
    }
    held(port.block.platform(0x0).is_some(), || {
        "TBMAN has no register at 0x0".into()
    })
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

fn chip(wrong: Option<Wrong>) -> Result<(), String> {
    let port = Port::started(wrong);
    let word = port.block.identity(Package::Qfn80, CHIP_ID).unwrap();
    let fields = (word & 1, word >> 1 & 0x7FF, word >> 12 & 0xFFFF);
    held(fields == (1, 0x493, 4), || {
        format!("the lowest bit, manufacturer and part are {fields:x?}")
    })
}

/// The choice: that of the register description.
fn chip_value(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).knows(CHIP_ID, 0x3000_4927)
}

fn package(wrong: Option<Wrong>) -> Result<(), String> {
    let port = Port::started(wrong);
    let words =
        [Package::Qfn80, Package::Qfn60].map(|package| port.block.identity(package, PACKAGE_SEL));
    held(words == [Some(0), Some(1)], || {
        format!("the packages read {words:?}")
    })
}

/// The choice: 0.
fn git_value(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).knows(GITREF_RP2350, 0)
}

/// The choice: 1, as the overview says.
fn platform_value(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).knows(PLATFORM, 1)
}

fn tbman(wrong: Option<Wrong>) -> Result<(), String> {
    let word = Port::started(wrong).block.platform(TBMAN_PLATFORM);
    held(word == Some(1), || format!("TBMAN reads {word:x?}"))
}

fn bypass(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(PROC_IN_SYNC_BYPASS, 0x8000_0001)?;
    port.writes(PROC_IN_SYNC_BYPASS_HI, 0x8100_8001)?;
    let pins = port.block.bypassed();
    let wanted = [0, 31, 32, 47, 56, 63]
        .iter()
        .fold(0, |pins, pin| pins | 1_u64 << pin);
    held(pins == wanted, || format!("the pins are {pins:#x}"))
}

fn halted(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.set_halted(1, true);
    port.reads(PROC_CONFIG, 2, "processor 1 is halted")?;
    port.block.set_halted(0, true);
    port.block.set_halted(1, false);
    port.reads(PROC_CONFIG, 1, "processor 0 is halted")
}

fn force(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (data, wanted) in [
        (0x4, None),
        (0xC, Some((true, false))),
        (0xA, Some((false, true))),
        (0x6, None),
    ] {
        port.writes(DBGFORCE, data)?;
        let lines = port.block.forced().map(|lines| (lines.clock, lines.data));
        held(lines == wanted, || {
            format!("with {data:#x} the lines are {lines:?}")
        })?;
    }
    Ok(())
}

fn swdo(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(DBGFORCE, 8)?;
    port.block.set_output(true);
    port.reads(DBGFORCE, 9, "the output is high")?;
    port.block.set_output(false);
    port.reads(DBGFORCE, 8, "the output is low")
}

/// The choice: the output of the port.
fn swdo_free(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(DBGFORCE, 6)?;
    port.block.set_output(true);
    port.reads(DBGFORCE, 7, "the pads have the port")
}

fn power(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for bit in 0..11 {
        port.writes(MEMPOWERDOWN, 1 << bit)?;
        let down = port.block.powered_down();
        held(down == 1 << bit, || {
            format!("bit {bit} powers down {down:#x}")
        })?;
    }
    Ok(())
}

/// The choice: as the others do.
fn power_rest(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(MEMPOWERDOWN, 0x1800)?;
    let down = port.block.powered_down();
    held(down == ROM | BOOTRAM, || {
        format!("bits 11 and 12 power down {down:#x}")
    })
}

fn aux_powman(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.does(2, [false; 3])?;
    port.does(3, [true, false, false])
}

fn aux_random(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.does(0, [false, true, false])?;
    port.does(2, [false; 3])
}

fn aux_otp(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.does(2, [false; 3])?;
    port.does(6, [false, false, true])
}

/// The choice: they hold what is written, and do nothing.
fn aux_spare(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.does(0xFA, [false; 3])?;
    port.reads(AUXCTRL, 0xFA, "bits without a meaning")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for _ in 0..2 {
        for (at, wanted) in [(0, 0), (4, 0), (8, 0), (0xC, 6), (0x10, 0), (0x14, 0)] {
            port.reads(at, wanted, "after a reset")?;
            port.writes(at, 0xAAAA_AAAA)?;
        }
        port.block.reset();
    }
    Ok(())
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract = include_str!("../../../../profiles/rp2350-sys-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
