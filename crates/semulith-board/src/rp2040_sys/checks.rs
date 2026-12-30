//! The contract checks of the identity and the settings of the chip, realized (`MCU-RP2040.2`).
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
        id: "CHK-SYS-MAP-POS",
        obligation: "OB-SYS-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-SYS-MAP-NEG",
        obligation: "OB-SYS-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-SYS-ALIAS-POS",
        obligation: "OB-SYS-ALIAS",
        evidence: Evidence::Keeps(alias),
    },
    ContractCheck {
        id: "CHK-SYS-ALIAS-NEG",
        obligation: "OB-SYS-ALIAS",
        evidence: Evidence::Refuses(alias, Wrong::Bus(Fault::PlacesExchanged)),
    },
    ContractCheck {
        id: "CHK-SYS-ALIAS-READ-POS",
        obligation: "OB-SYS-ALIAS-READ",
        evidence: Evidence::Keeps(alias_read),
    },
    ContractCheck {
        id: "CHK-SYS-ALIAS-READ-NEG",
        obligation: "OB-SYS-ALIAS-READ",
        evidence: Evidence::Refuses(alias_read, Wrong::Bus(Fault::OtherPlacesReadZero)),
    },
    ContractCheck {
        id: "CHK-SYS-NARROW-WRITE-POS",
        obligation: "OB-SYS-NARROW-WRITE",
        evidence: Evidence::Keeps(narrow_write),
    },
    ContractCheck {
        id: "CHK-SYS-NARROW-WRITE-NEG",
        obligation: "OB-SYS-NARROW-WRITE",
        evidence: Evidence::Refuses(narrow_write, Wrong::Bus(Fault::NarrowWritesItsBytes)),
    },
    ContractCheck {
        id: "CHK-SYS-NARROW-READ-POS",
        obligation: "OB-SYS-NARROW-READ",
        evidence: Evidence::Keeps(narrow_read),
    },
    ContractCheck {
        id: "CHK-SYS-NARROW-READ-NEG",
        obligation: "OB-SYS-NARROW-READ",
        evidence: Evidence::Refuses(narrow_read, Wrong::Bus(Fault::NarrowReadsTheLowest)),
    },
    ContractCheck {
        id: "CHK-SYS-ACCESS-OTHER-POS",
        obligation: "OB-SYS-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-SYS-ACCESS-OTHER-NEG",
        obligation: "OB-SYS-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-SYS-RESERVED-POS",
        obligation: "OB-SYS-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-SYS-RESERVED-NEG",
        obligation: "OB-SYS-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-SYS-RESERVED-BITS-POS",
        obligation: "OB-SYS-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-SYS-RESERVED-BITS-NEG",
        obligation: "OB-SYS-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-SYS-READ-ONLY-POS",
        obligation: "OB-SYS-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-SYS-READ-ONLY-NEG",
        obligation: "OB-SYS-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-SYS-CHIP-POS",
        obligation: "OB-SYS-CHIP",
        evidence: Evidence::Keeps(chip),
    },
    ContractCheck {
        id: "CHK-SYS-CHIP-NEG",
        obligation: "OB-SYS-CHIP",
        evidence: Evidence::Refuses(chip, Wrong::RevisionIsLowest),
    },
    ContractCheck {
        id: "CHK-SYS-CHIP-VALUE-POS",
        obligation: "OB-SYS-CHIP-VALUE",
        evidence: Evidence::Keeps(chip_value),
    },
    ContractCheck {
        id: "CHK-SYS-CHIP-VALUE-NEG",
        obligation: "OB-SYS-CHIP-VALUE",
        evidence: Evidence::Refuses(chip_value, Wrong::FirstRevision),
    },
    ContractCheck {
        id: "CHK-SYS-GIT-VALUE-POS",
        obligation: "OB-SYS-GIT-VALUE",
        evidence: Evidence::Keeps(git_value),
    },
    ContractCheck {
        id: "CHK-SYS-GIT-VALUE-NEG",
        obligation: "OB-SYS-GIT-VALUE",
        evidence: Evidence::Refuses(git_value, Wrong::GitHasAHash),
    },
    ContractCheck {
        id: "CHK-SYS-PLATFORM-VALUE-POS",
        obligation: "OB-SYS-PLATFORM-VALUE",
        evidence: Evidence::Keeps(platform_value),
    },
    ContractCheck {
        id: "CHK-SYS-PLATFORM-VALUE-NEG",
        obligation: "OB-SYS-PLATFORM-VALUE",
        evidence: Evidence::Refuses(platform_value, Wrong::PlatformIsZero),
    },
    ContractCheck {
        id: "CHK-SYS-TBMAN-POS",
        obligation: "OB-SYS-TBMAN",
        evidence: Evidence::Keeps(tbman),
    },
    ContractCheck {
        id: "CHK-SYS-TBMAN-NEG",
        obligation: "OB-SYS-TBMAN",
        evidence: Evidence::Refuses(tbman, Wrong::TbmanIsAnFpga),
    },
    ContractCheck {
        id: "CHK-SYS-MASK-POS",
        obligation: "OB-SYS-MASK",
        evidence: Evidence::Keeps(mask),
    },
    ContractCheck {
        id: "CHK-SYS-MASK-NEG",
        obligation: "OB-SYS-MASK",
        evidence: Evidence::Refuses(mask, Wrong::MasksExchanged),
    },
    ContractCheck {
        id: "CHK-SYS-MASK-SPARE-POS",
        obligation: "OB-SYS-MASK-SPARE",
        evidence: Evidence::Keeps(mask_spare),
    },
    ContractCheck {
        id: "CHK-SYS-MASK-SPARE-NEG",
        obligation: "OB-SYS-MASK-SPARE",
        evidence: Evidence::Refuses(mask_spare, Wrong::SpareBitsAreGone),
    },
    ContractCheck {
        id: "CHK-SYS-BYPASS-POS",
        obligation: "OB-SYS-BYPASS",
        evidence: Evidence::Keeps(bypass),
    },
    ContractCheck {
        id: "CHK-SYS-BYPASS-NEG",
        obligation: "OB-SYS-BYPASS",
        evidence: Evidence::Refuses(bypass, Wrong::FlashPinsComeFirst),
    },
    ContractCheck {
        id: "CHK-SYS-HALTED-POS",
        obligation: "OB-SYS-HALTED",
        evidence: Evidence::Keeps(halted),
    },
    ContractCheck {
        id: "CHK-SYS-HALTED-NEG",
        obligation: "OB-SYS-HALTED",
        evidence: Evidence::Refuses(halted, Wrong::HaltsExchanged),
    },
    ContractCheck {
        id: "CHK-SYS-INSTANCE-POS",
        obligation: "OB-SYS-INSTANCE",
        evidence: Evidence::Keeps(instance),
    },
    ContractCheck {
        id: "CHK-SYS-INSTANCE-NEG",
        obligation: "OB-SYS-INSTANCE",
        evidence: Evidence::Refuses(instance, Wrong::InstancesExchanged),
    },
    ContractCheck {
        id: "CHK-SYS-FORCE-POS",
        obligation: "OB-SYS-FORCE",
        evidence: Evidence::Keeps(force),
    },
    ContractCheck {
        id: "CHK-SYS-FORCE-NEG",
        obligation: "OB-SYS-FORCE",
        evidence: Evidence::Refuses(force, Wrong::AlwaysAttached),
    },
    ContractCheck {
        id: "CHK-SYS-SWDO-POS",
        obligation: "OB-SYS-SWDO",
        evidence: Evidence::Keeps(swdo),
    },
    ContractCheck {
        id: "CHK-SYS-SWDO-NEG",
        obligation: "OB-SYS-SWDO",
        evidence: Evidence::Refuses(swdo, Wrong::OutputsExchanged),
    },
    ContractCheck {
        id: "CHK-SYS-SWDO-FREE-POS",
        obligation: "OB-SYS-SWDO-FREE",
        evidence: Evidence::Keeps(swdo_free),
    },
    ContractCheck {
        id: "CHK-SYS-SWDO-FREE-NEG",
        obligation: "OB-SYS-SWDO-FREE",
        evidence: Evidence::Refuses(swdo_free, Wrong::SwdoNeedsAttach),
    },
    ContractCheck {
        id: "CHK-SYS-POWER-POS",
        obligation: "OB-SYS-POWER",
        evidence: Evidence::Keeps(power),
    },
    ContractCheck {
        id: "CHK-SYS-POWER-NEG",
        obligation: "OB-SYS-POWER",
        evidence: Evidence::Refuses(power, Wrong::MemoriesInAnotherOrder),
    },
    ContractCheck {
        id: "CHK-SYS-ROM-POWER-POS",
        obligation: "OB-SYS-ROM-POWER",
        evidence: Evidence::Keeps(rom_power),
    },
    ContractCheck {
        id: "CHK-SYS-ROM-POWER-NEG",
        obligation: "OB-SYS-ROM-POWER",
        evidence: Evidence::Refuses(rom_power, Wrong::RomStaysOn),
    },
    ContractCheck {
        id: "CHK-SYS-RESET-POS",
        obligation: "OB-SYS-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-SYS-RESET-NEG",
        obligation: "OB-SYS-RESET",
        evidence: Evidence::Refuses(reset, Wrong::StartsWithoutInstances),
    },
];

impl Port {
    /// `SYSINFO` reads `wanted` at `offset`.
    fn knows(&self, offset: u64, wanted: u32) -> Result<(), String> {
        let word = self.block.identity(offset);
        held(word == Some(wanted), || {
            format!("SYSINFO at {offset:#x} reads {word:x?}, not {wanted:#x}")
        })
    }

    fn are_nmi(&self, lines: u32, wanted: [bool; 2]) -> Result<(), String> {
        let are = [0, 1].map(|processor| self.block.is_nmi(processor, lines));
        held(are == wanted, || {
            format!("with the interrupts {lines:#x} the two requests are {are:?}")
        })
    }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (at, data) in [
        (0x0, 0x11),
        (0x4, 0x22),
        (0x8, 0x3300_0000),
        (0xC, 0x44),
        (0x10, 0x15),
        (0x14, 0x66),
        (0x18, 0x77),
    ] {
        port.writes(at, data)?;
    }
    for (at, data) in [
        (0x0, 0x11),
        (0x4, 0x22),
        (0x8, 0x3300_0000),
        (0xC, 0x44),
        (0x10, 0x15),
        (0x14, 0x66),
        (0x18, 0x77),
    ] {
        port.reads(at, data, "what was written there")?;
    }
    held(port.block.bypassed() == 0x5_4000_0044, || {
        format!("the pins are {:#x}", port.block.bypassed())
    })?;
    for at in [0x0, 0x4, 0x40] {
        held(port.block.identity(at).is_some(), || {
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
    let word = port.block.identity(CHIP_ID).unwrap();
    let fields = (word & 0xFFF, word >> 12 & 0xFFFF);
    held(fields == (0x927, 2), || {
        format!("manufacturer and part are {fields:x?}")
    })
}

/// The choice: that of the register description.
fn chip_value(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).knows(CHIP_ID, 0x2000_2927)
}

/// The choice: 0.
fn git_value(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).knows(GITREF_RP2040, 0)
}

/// The choice: 1, as the overview says.
fn platform_value(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).knows(PLATFORM, 1)
}

fn tbman(wrong: Option<Wrong>) -> Result<(), String> {
    let word = Port::started(wrong).block.platform(TBMAN_PLATFORM);
    held(word == Some(1), || format!("TBMAN reads {word:x?}"))
}

fn mask(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.are_nmi(u32::MAX, [false, false])?;
    port.writes(PROC0_NMI_MASK, 1 << 13)?;
    port.are_nmi(1 << 13, [true, false])?;
    port.are_nmi(!(1 << 13), [false, false])?;
    port.writes(PROC1_NMI_MASK, 1 << 13 | 1)?;
    port.are_nmi(1, [false, true])?;
    port.are_nmi(1 << 13, [true, true])?;
    port.are_nmi(0, [false, false])
}

/// The choice: it holds what is written, and does nothing.
fn mask_spare(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(PROC0_NMI_MASK, 0xFC00_0000)?;
    port.reads(PROC0_NMI_MASK, 0xFC00_0000, "bits without an interrupt")?;
    port.are_nmi(0x3FF_FFFF, [false, false])
}

fn bypass(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(PROC_IN_SYNC_BYPASS, 0x2000_0001)?;
    port.writes(PROC_IN_SYNC_BYPASS_HI, 0x20)?;
    let pins = port.block.bypassed();
    held(pins == 1 << 35 | 1 << 29 | 1, || {
        format!("the pins are {pins:#x}")
    })
}

fn halted(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.set_halted(1, true);
    port.reads(PROC_CONFIG, 0x1000_0002, "processor 1 is halted")?;
    port.block.set_halted(0, true);
    port.block.set_halted(1, false);
    port.reads(PROC_CONFIG, 0x1000_0001, "processor 0 is halted")
}

fn instance(wrong: Option<Wrong>) -> Result<(), String> {
    let port = Port::started(wrong);
    let numbers = [0, 1].map(|processor| port.block.instance(processor));
    held(numbers == [0, 1], || format!("the numbers are {numbers:?}"))
}

fn force(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let ports = [0, 1].map(|processor| port.block.forced(processor));
    held(ports == [None, None], || {
        format!("after a reset the ports are {ports:?}")
    })?;
    port.writes(DBGFORCE, 0xC)?;
    let ports = [0, 1].map(|processor| port.block.forced(processor));
    let wanted = Forced {
        clock: true,
        data: false,
    };
    held(ports == [Some(wanted), None], || {
        format!("the ports are {ports:?}")
    })
}

fn swdo(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(DBGFORCE, 0x88)?;
    port.block.set_output(1, true);
    port.reads(DBGFORCE, 0x98, "the output of processor 1")?;
    port.block.set_output(0, true);
    port.block.set_output(1, false);
    port.reads(DBGFORCE, 0x89, "that of processor 0")
}

/// The choice: the output of the port.
fn swdo_free(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.set_output(0, true);
    port.reads(DBGFORCE, 0x67, "the pads have the port")
}

fn power(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for bit in [0, 3, 5, 6] {
        port.writes(MEMPOWERDOWN, 1 << bit)?;
        let down = port.block.powered_down();
        held(down == 1 << bit, || {
            format!("bit {bit} powers down {down:#x}")
        })?;
    }
    Ok(())
}

/// The choice: as the others do.
fn rom_power(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(MEMPOWERDOWN, 0x80)?;
    let down = port.block.powered_down();
    held(down == ROM, || format!("bit 7 powers down {down:#x}"))
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for _ in 0..2 {
        for (at, wanted) in [
            (0, 0),
            (4, 0),
            (8, 0x1000_0000),
            (0xC, 0),
            (0x10, 0),
            (0x14, 0x66),
            (0x18, 0),
        ] {
            port.reads(at, wanted, "after a reset")?;
            port.writes(at, 0xAAAA_AAAA)?;
        }
        port.block.reset();
    }
    Ok(())
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract = include_str!("../../../../profiles/rp2040-sys-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
