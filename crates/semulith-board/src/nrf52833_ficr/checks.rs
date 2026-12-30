//! The contract checks of the factory registers, realized (`MCU-NRF52833.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::nrf52_bus`] has the rules that all devices of the chip share, and
//! [`wrong`] has the registers that each break one of the contract's obligations.
//!
//! Where the product specification leaves a point open, the examination holds the model to its own choice, which is
//! not a fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::nrf52833_temp::Thermometer;
use crate::nrf52_bus::tests::Fault;
use semulith_core::env::AccessWidth::W;
use tests::sample;

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-FICR-MAP-POS",
        obligation: "OB-FICR-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-FICR-MAP-NEG",
        obligation: "OB-FICR-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-FICR-ACCESS-OTHER-POS",
        obligation: "OB-FICR-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-FICR-ACCESS-OTHER-NEG",
        obligation: "OB-FICR-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-FICR-RESERVED-POS",
        obligation: "OB-FICR-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-FICR-RESERVED-NEG",
        obligation: "OB-FICR-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-FICR-READ-ONLY-POS",
        obligation: "OB-FICR-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-FICR-READ-ONLY-NEG",
        obligation: "OB-FICR-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-FICR-VALUES-POS",
        obligation: "OB-FICR-VALUES",
        evidence: Evidence::Keeps(values),
    },
    ContractCheck {
        id: "CHK-FICR-VALUES-NEG",
        obligation: "OB-FICR-VALUES",
        evidence: Evidence::Refuses(values, Wrong::NothingIsProgrammed),
    },
    ContractCheck {
        id: "CHK-FICR-PAGE-POS",
        obligation: "OB-FICR-PAGE",
        evidence: Evidence::Keeps(page),
    },
    ContractCheck {
        id: "CHK-FICR-PAGE-NEG",
        obligation: "OB-FICR-PAGE",
        evidence: Evidence::Refuses(page, Wrong::PageInKilobytes),
    },
    ContractCheck {
        id: "CHK-FICR-SIZE-POS",
        obligation: "OB-FICR-SIZE",
        evidence: Evidence::Keeps(size),
    },
    ContractCheck {
        id: "CHK-FICR-SIZE-NEG",
        obligation: "OB-FICR-SIZE",
        evidence: Evidence::Refuses(size, Wrong::SizeInKilobytes),
    },
    ContractCheck {
        id: "CHK-FICR-IDENTIFIER-POS",
        obligation: "OB-FICR-IDENTIFIER",
        evidence: Evidence::Keeps(identifier),
    },
    ContractCheck {
        id: "CHK-FICR-IDENTIFIER-NEG",
        obligation: "OB-FICR-IDENTIFIER",
        evidence: Evidence::Refuses(identifier, Wrong::UpperHalfFirst),
    },
    ContractCheck {
        id: "CHK-FICR-ROOTS-POS",
        obligation: "OB-FICR-ROOTS",
        evidence: Evidence::Keeps(roots),
    },
    ContractCheck {
        id: "CHK-FICR-ROOTS-NEG",
        obligation: "OB-FICR-ROOTS",
        evidence: Evidence::Refuses(roots, Wrong::RootsExchanged),
    },
    ContractCheck {
        id: "CHK-FICR-ADDRESS-TYPE-POS",
        obligation: "OB-FICR-ADDRESS-TYPE",
        evidence: Evidence::Keeps(address_type),
    },
    ContractCheck {
        id: "CHK-FICR-ADDRESS-TYPE-NEG",
        obligation: "OB-FICR-ADDRESS-TYPE",
        evidence: Evidence::Refuses(address_type, Wrong::TypeIsInverted),
    },
    ContractCheck {
        id: "CHK-FICR-ADDRESS-TYPE-REST-POS",
        obligation: "OB-FICR-ADDRESS-TYPE-REST",
        evidence: Evidence::Keeps(address_type_rest),
    },
    ContractCheck {
        id: "CHK-FICR-ADDRESS-TYPE-REST-NEG",
        obligation: "OB-FICR-ADDRESS-TYPE-REST",
        evidence: Evidence::Refuses(address_type_rest, Wrong::RestOfTheTypeIsZero),
    },
    ContractCheck {
        id: "CHK-FICR-ADDRESS-POS",
        obligation: "OB-FICR-ADDRESS",
        evidence: Evidence::Keeps(address),
    },
    ContractCheck {
        id: "CHK-FICR-ADDRESS-NEG",
        obligation: "OB-FICR-ADDRESS",
        evidence: Evidence::Refuses(address, Wrong::AddressWordsExchanged),
    },
    ContractCheck {
        id: "CHK-FICR-ADDRESS-REST-POS",
        obligation: "OB-FICR-ADDRESS-REST",
        evidence: Evidence::Keeps(address_rest),
    },
    ContractCheck {
        id: "CHK-FICR-ADDRESS-REST-NEG",
        obligation: "OB-FICR-ADDRESS-REST",
        evidence: Evidence::Refuses(address_rest, Wrong::RestOfTheAddressIsZero),
    },
    ContractCheck {
        id: "CHK-FICR-PART-POS",
        obligation: "OB-FICR-PART",
        evidence: Evidence::Keeps(part),
    },
    ContractCheck {
        id: "CHK-FICR-PART-NEG",
        obligation: "OB-FICR-PART",
        evidence: Evidence::Refuses(part, Wrong::PartOfAnotherChip),
    },
    ContractCheck {
        id: "CHK-FICR-VARIANT-POS",
        obligation: "OB-FICR-VARIANT",
        evidence: Evidence::Keeps(variant),
    },
    ContractCheck {
        id: "CHK-FICR-VARIANT-NEG",
        obligation: "OB-FICR-VARIANT",
        evidence: Evidence::Refuses(variant, Wrong::LettersAreReversed),
    },
    ContractCheck {
        id: "CHK-FICR-PACKAGE-POS",
        obligation: "OB-FICR-PACKAGE",
        evidence: Evidence::Keeps(package),
    },
    ContractCheck {
        id: "CHK-FICR-PACKAGE-NEG",
        obligation: "OB-FICR-PACKAGE",
        evidence: Evidence::Refuses(package, Wrong::EveryPackageIsQd),
    },
    ContractCheck {
        id: "CHK-FICR-MEMORIES-POS",
        obligation: "OB-FICR-MEMORIES",
        evidence: Evidence::Keeps(memories),
    },
    ContractCheck {
        id: "CHK-FICR-MEMORIES-NEG",
        obligation: "OB-FICR-MEMORIES",
        evidence: Evidence::Refuses(memories, Wrong::MemoriesInBytes),
    },
    ContractCheck {
        id: "CHK-FICR-TESTED-POS",
        obligation: "OB-FICR-TESTED",
        evidence: Evidence::Keeps(tested),
    },
    ContractCheck {
        id: "CHK-FICR-TESTED-NEG",
        obligation: "OB-FICR-TESTED",
        evidence: Evidence::Refuses(tested, Wrong::TestsAreMissing),
    },
    ContractCheck {
        id: "CHK-FICR-CORRECTION-POS",
        obligation: "OB-FICR-CORRECTION",
        evidence: Evidence::Keeps(correction),
    },
    ContractCheck {
        id: "CHK-FICR-CORRECTION-NEG",
        obligation: "OB-FICR-CORRECTION",
        evidence: Evidence::Refuses(correction, Wrong::SlopesAndInterceptsExchanged),
    },
    ContractCheck {
        id: "CHK-FICR-CORRECTION-USE-POS",
        obligation: "OB-FICR-CORRECTION-USE",
        evidence: Evidence::Keeps(correction_use),
    },
    ContractCheck {
        id: "CHK-FICR-CORRECTION-USE-NEG",
        obligation: "OB-FICR-CORRECTION-USE",
        evidence: Evidence::Refuses(correction_use, Wrong::BringsThemToTheSensor),
    },
    ContractCheck {
        id: "CHK-FICR-TAG-POS",
        obligation: "OB-FICR-TAG",
        evidence: Evidence::Keeps(tag),
    },
    ContractCheck {
        id: "CHK-FICR-TAG-NEG",
        obligation: "OB-FICR-TAG",
        evidence: Evidence::Refuses(tag, Wrong::TagWithoutAMaker),
    },
];

impl Port {
    /// The words from `offset` on.
    fn has(&mut self, offset: u64, words: &[u32], why: &str) -> Result<(), String> {
        for (at, wanted) in (offset..).step_by(4).zip(words) {
            self.reads(at, *wanted, why)?;
        }
        Ok(())
    }
}

/// The choice: refused, by the reason.
fn access_other(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).refuses_the_rest()
}

/// The choice: 0, nothing kept, and counted.
fn reserved(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).has_nothing_in_the_gaps()
}

fn read_only(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).ignores_a_store_to_what_is_read_only()
}
fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(0x010, 4096, "CODEPAGESIZE")?;
    port.reads(0x014, 128, "CODESIZE")?;
    port.reads(0x100, 0x52833, "INFO.PART")?;
    port.reads(0x350, 0xBB42_319F, "PRODTEST")?;
    port.reads(0x434, 0xE2, "TEMP.T0")
}

/// The choice: the one who builds the chip gives them.
fn values(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(0x060, 0x89AB_CDEF, "the identifier")?;
    port.reads(0x080, 0x10, "the encryption root")?;
    port.reads(0x0A4, 0x2233_4455, "the address")?;
    port.reads(0x404, 0x326, "a slope")?;
    port.reads(0x454, 0x0706_0504, "the tag")
}

fn page(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).reads(0x010, 4096, "the bytes of a page")
}

fn size(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(0x014, 128, "the number of pages")
}

fn identifier(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.has(0x060, &[0x89AB_CDEF, 0x0123_4567], "the lower half first")
}

fn roots(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.has(0x080, &[0x10, 0x11, 0x12, 0x13], "the encryption root")?;
    port.has(0x090, &[0x20, 0x21, 0x22, 0x23], "the identity root")
}

fn address_type(wrong: Option<Wrong>) -> Result<(), String> {
    for is_random in [false, true] {
        let mut port = Port::of(
            wrong,
            Made {
                is_random,
                ..sample()
            },
        );
        let found = port.load(0x0A0, W).map_err(|why| format!("{why:?}"))?;
        held(found & 1 == u64::from(is_random), || {
            format!("a random address {is_random}: {found:#x}")
        })?;
    }
    Ok(())
}

/// The choice: 1.
fn address_type_rest(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let found = port.load(0x0A0, W).map_err(|why| format!("{why:?}"))?;
    held(found | 1 == 0xFFFF_FFFF, || format!("{found:#x}"))
}

fn address(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(0x0A4, 0x2233_4455, "the lower 32 bits")?;
    let found = port.load(0x0A8, W).map_err(|why| format!("{why:?}"))?;
    held(found & 0xFFFF == 0xC010, || {
        format!("the others: {found:#x}")
    })
}

/// The choice: 1 in every bit.
fn address_rest(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let found = port.load(0x0A8, W).map_err(|why| format!("{why:?}"))?;
    held(found >> 16 == 0xFFFF, || format!("{found:#x}"))
}

fn part(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).reads(0x100, 0x52833, "the name of the chip")
}

fn variant(wrong: Option<Wrong>) -> Result<(), String> {
    // "AAB0", as the table has it.
    Port::started(wrong).reads(0x104, 0x4141_4230, "the version")
}

fn package(wrong: Option<Wrong>) -> Result<(), String> {
    for (package, wanted) in [
        (Package::Qi, 0x2004),
        (Package::Qd, 0x2007),
        (Package::Cj, 0x2008),
    ] {
        let mut port = Port::of(
            wrong,
            Made {
                package,
                ..sample()
            },
        );
        port.reads(0x108, wanted, "the package")?;
    }
    Ok(())
}

fn memories(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.has(0x10C, &[0x80, 0x200], "the kilobytes")
}

fn tested(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.has(0x350, &[0xBB42_319F; 3], "the tests are done")
}

fn correction(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let slopes = [0x326, 0x348, 0x3AA, 0x40E, 0x4BD, 0x5A3];
    let intercepts = [0x3FEF, 0x3FBE, 0x3FBE, 0x12, 0x124, 0x27C];
    port.has(0x404, &slopes, "the slopes")?;
    port.has(0x41C, &intercepts, "the intercepts")?;
    port.has(0x434, &[0xE2, 0, 0x19, 0x3C, 0x50], "the ends")
}

/// The choice: a program has to bring them there.
fn correction_use(wrong: Option<Wrong>) -> Result<(), String> {
    let made = Made {
        slopes: [7; 6],
        ..sample()
    };
    let mut sensor = Thermometer::new(80);
    Port::of(wrong, made).block.meets(&mut sensor);
    let found = sensor.load(0x520, W);
    held(found == Ok(0x326), || format!("the sensor has {found:x?}"))
}

fn tag(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let words = [0x0302_015F, 0x0706_0504, 0x0B0A_0908, 0x0F0E_0D0C];
    port.has(0x450, &words, "the name of a tag")
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/nrf52833-ficr-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
