//! The contract checks of the access control lists, realized (`MCU-NRF52833.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::nrf52_bus`] has the rules that all devices of the chip share, and
//! [`wrong`] has the lists that each break one of the contract's obligations.
//!
//! Where the product specification leaves a point open, the examination holds the model to its own choice, which is
//! not a fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::nrf52_bus::tests::Fault;
use Access::{Erase, Fetch, Read, Write};
use Answer::{Allowed, BusFault, Ignored, ReadsZero};
use Asker::{Debugger, Processor};

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-ACL-MAP-POS",
        obligation: "OB-ACL-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-ACL-MAP-NEG",
        obligation: "OB-ACL-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-ACL-ACCESS-OTHER-POS",
        obligation: "OB-ACL-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-ACL-ACCESS-OTHER-NEG",
        obligation: "OB-ACL-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-ACL-RESERVED-POS",
        obligation: "OB-ACL-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-ACL-RESERVED-NEG",
        obligation: "OB-ACL-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-ACL-RESERVED-BITS-POS",
        obligation: "OB-ACL-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-ACL-RESERVED-BITS-NEG",
        obligation: "OB-ACL-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-ACL-REGION-POS",
        obligation: "OB-ACL-REGION",
        evidence: Evidence::Keeps(region),
    },
    ContractCheck {
        id: "CHK-ACL-REGION-NEG",
        obligation: "OB-ACL-REGION",
        evidence: Evidence::Refuses(region, Wrong::ProtectsThePageBehind),
    },
    ContractCheck {
        id: "CHK-ACL-WRITE-PROTECT-POS",
        obligation: "OB-ACL-WRITE-PROTECT",
        evidence: Evidence::Keeps(write_protect),
    },
    ContractCheck {
        id: "CHK-ACL-WRITE-PROTECT-NEG",
        obligation: "OB-ACL-WRITE-PROTECT",
        evidence: Evidence::Refuses(write_protect, Wrong::WritesPass),
    },
    ContractCheck {
        id: "CHK-ACL-READ-PROTECT-POS",
        obligation: "OB-ACL-READ-PROTECT",
        evidence: Evidence::Keeps(read_protect),
    },
    ContractCheck {
        id: "CHK-ACL-READ-PROTECT-NEG",
        obligation: "OB-ACL-READ-PROTECT",
        evidence: Evidence::Refuses(read_protect, Wrong::ReadsPass),
    },
    ContractCheck {
        id: "CHK-ACL-EXECUTE-POS",
        obligation: "OB-ACL-EXECUTE",
        evidence: Evidence::Keeps(execute),
    },
    ContractCheck {
        id: "CHK-ACL-EXECUTE-NEG",
        obligation: "OB-ACL-EXECUTE",
        evidence: Evidence::Refuses(execute, Wrong::FetchesPass),
    },
    ContractCheck {
        id: "CHK-ACL-LOCK-POS",
        obligation: "OB-ACL-LOCK",
        evidence: Evidence::Keeps(lock),
    },
    ContractCheck {
        id: "CHK-ACL-LOCK-NEG",
        obligation: "OB-ACL-LOCK",
        evidence: Evidence::Refuses(lock, Wrong::LockedCanBeWritten),
    },
    ContractCheck {
        id: "CHK-ACL-ERASE-POS",
        obligation: "OB-ACL-ERASE",
        evidence: Evidence::Keeps(erase),
    },
    ContractCheck {
        id: "CHK-ACL-ERASE-NEG",
        obligation: "OB-ACL-ERASE",
        evidence: Evidence::Refuses(erase, Wrong::ErasesPass),
    },
    ContractCheck {
        id: "CHK-ACL-ERASE-ANSWER-POS",
        obligation: "OB-ACL-ERASE-ANSWER",
        evidence: Evidence::Keeps(erase_answer),
    },
    ContractCheck {
        id: "CHK-ACL-ERASE-ANSWER-NEG",
        obligation: "OB-ACL-ERASE-ANSWER",
        evidence: Evidence::Refuses(erase_answer, Wrong::ErasesAreIgnored),
    },
    ContractCheck {
        id: "CHK-ACL-ERASE-ALL-POS",
        obligation: "OB-ACL-ERASE-ALL",
        evidence: Evidence::Keeps(erase_all),
    },
    ContractCheck {
        id: "CHK-ACL-ERASE-ALL-NEG",
        obligation: "OB-ACL-ERASE-ALL",
        evidence: Evidence::Refuses(erase_all, Wrong::EraseAllPasses),
    },
    ContractCheck {
        id: "CHK-ACL-FAULT-POS",
        obligation: "OB-ACL-FAULT",
        evidence: Evidence::Keeps(fault),
    },
    ContractCheck {
        id: "CHK-ACL-FAULT-NEG",
        obligation: "OB-ACL-FAULT",
        evidence: Evidence::Refuses(fault, Wrong::RefusalIsSilent),
    },
    ContractCheck {
        id: "CHK-ACL-WHEN-POS",
        obligation: "OB-ACL-WHEN",
        evidence: Evidence::Keeps(when),
    },
    ContractCheck {
        id: "CHK-ACL-WHEN-NEG",
        obligation: "OB-ACL-WHEN",
        evidence: Evidence::Refuses(when, Wrong::ProtectsAtOnce),
    },
    ContractCheck {
        id: "CHK-ACL-START-POS",
        obligation: "OB-ACL-START",
        evidence: Evidence::Keeps(start),
    },
    ContractCheck {
        id: "CHK-ACL-START-NEG",
        obligation: "OB-ACL-START",
        evidence: Evidence::Refuses(start, Wrong::InsideProtectsItsPage),
    },
    ContractCheck {
        id: "CHK-ACL-START-ZERO-POS",
        obligation: "OB-ACL-START-ZERO",
        evidence: Evidence::Keeps(start_zero),
    },
    ContractCheck {
        id: "CHK-ACL-START-ZERO-NEG",
        obligation: "OB-ACL-START-ZERO",
        evidence: Evidence::Refuses(start_zero, Wrong::FirstPageNeedsNoAddress),
    },
    ContractCheck {
        id: "CHK-ACL-NOTHING-POS",
        obligation: "OB-ACL-NOTHING",
        evidence: Evidence::Keeps(nothing),
    },
    ContractCheck {
        id: "CHK-ACL-NOTHING-NEG",
        obligation: "OB-ACL-NOTHING",
        evidence: Evidence::Refuses(nothing, Wrong::ZeroIsAPage),
    },
    ContractCheck {
        id: "CHK-ACL-ZERO-POS",
        obligation: "OB-ACL-ZERO",
        evidence: Evidence::Keeps(zero),
    },
    ContractCheck {
        id: "CHK-ACL-ZERO-NEG",
        obligation: "OB-ACL-ZERO",
        evidence: Evidence::Refuses(zero, Wrong::ZeroIsTheOneWrite),
    },
    ContractCheck {
        id: "CHK-ACL-ONCE-POS",
        obligation: "OB-ACL-ONCE",
        evidence: Evidence::Keeps(once),
    },
    ContractCheck {
        id: "CHK-ACL-ONCE-NEG",
        obligation: "OB-ACL-ONCE",
        evidence: Evidence::Refuses(once, Wrong::LastWriteCounts),
    },
    ContractCheck {
        id: "CHK-ACL-PERM-ONCE-POS",
        obligation: "OB-ACL-PERM-ONCE",
        evidence: Evidence::Keeps(perm_once),
    },
    ContractCheck {
        id: "CHK-ACL-PERM-ONCE-NEG",
        obligation: "OB-ACL-PERM-ONCE",
        evidence: Evidence::Refuses(perm_once, Wrong::PermissionsAddUp),
    },
    ContractCheck {
        id: "CHK-ACL-READ-BACK-POS",
        obligation: "OB-ACL-READ-BACK",
        evidence: Evidence::Keeps(read_back),
    },
    ContractCheck {
        id: "CHK-ACL-READ-BACK-NEG",
        obligation: "OB-ACL-READ-BACK",
        evidence: Evidence::Refuses(read_back, Wrong::RegistersReadZero),
    },
    ContractCheck {
        id: "CHK-ACL-SIZE-ODD-POS",
        obligation: "OB-ACL-SIZE-ODD",
        evidence: Evidence::Keeps(size_odd),
    },
    ContractCheck {
        id: "CHK-ACL-SIZE-ODD-NEG",
        obligation: "OB-ACL-SIZE-ODD",
        evidence: Evidence::Refuses(size_odd, Wrong::OddSizeRoundsUp),
    },
    ContractCheck {
        id: "CHK-ACL-SIZE-GREAT-POS",
        obligation: "OB-ACL-SIZE-GREAT",
        evidence: Evidence::Keeps(size_great),
    },
    ContractCheck {
        id: "CHK-ACL-SIZE-GREAT-NEG",
        obligation: "OB-ACL-SIZE-GREAT",
        evidence: Evidence::Refuses(size_great, Wrong::GreatSizeProtects),
    },
    ContractCheck {
        id: "CHK-ACL-BEHIND-POS",
        obligation: "OB-ACL-BEHIND",
        evidence: Evidence::Keeps(behind),
    },
    ContractCheck {
        id: "CHK-ACL-BEHIND-NEG",
        obligation: "OB-ACL-BEHIND",
        evidence: Evidence::Refuses(behind, Wrong::BehindProtectsNothing),
    },
    ContractCheck {
        id: "CHK-ACL-OVERLAP-POS",
        obligation: "OB-ACL-OVERLAP",
        evidence: Evidence::Keeps(overlap),
    },
    ContractCheck {
        id: "CHK-ACL-OVERLAP-NEG",
        obligation: "OB-ACL-OVERLAP",
        evidence: Evidence::Refuses(overlap, Wrong::FirstRegionDecides),
    },
    ContractCheck {
        id: "CHK-ACL-DEBUG-READ-POS",
        obligation: "OB-ACL-DEBUG-READ",
        evidence: Evidence::Keeps(debug_read),
    },
    ContractCheck {
        id: "CHK-ACL-DEBUG-READ-NEG",
        obligation: "OB-ACL-DEBUG-READ",
        evidence: Evidence::Refuses(debug_read, Wrong::DebuggerReadsAll),
    },
    ContractCheck {
        id: "CHK-ACL-DEBUG-WRITE-POS",
        obligation: "OB-ACL-DEBUG-WRITE",
        evidence: Evidence::Keeps(debug_write),
    },
    ContractCheck {
        id: "CHK-ACL-DEBUG-WRITE-NEG",
        obligation: "OB-ACL-DEBUG-WRITE",
        evidence: Evidence::Refuses(debug_write, Wrong::DebuggerWritesAll),
    },
    ContractCheck {
        id: "CHK-ACL-DEBUG-ERASE-POS",
        obligation: "OB-ACL-DEBUG-ERASE",
        evidence: Evidence::Keeps(debug_erase),
    },
    ContractCheck {
        id: "CHK-ACL-DEBUG-ERASE-NEG",
        obligation: "OB-ACL-DEBUG-ERASE",
        evidence: Evidence::Refuses(debug_erase, Wrong::DebuggerErases),
    },
    ContractCheck {
        id: "CHK-ACL-RESET-POS",
        obligation: "OB-ACL-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-ACL-RESET-NEG",
        obligation: "OB-ACL-RESET",
        evidence: Evidence::Refuses(reset, Wrong::RegionsSurvive),
    },
];

/// The page that most examinations protect.
const PLACE: u32 = 0x2_3000;
const EVERY: [Access; 4] = [Read, Fetch, Write, Erase];
/// What becomes of [`EVERY`] access that is allowed, and of one that is not.
const FREE: [Answer; 4] = [Allowed; 4];
const NOT_WRITTEN: [Answer; 4] = [Allowed, Allowed, BusFault, BusFault];
const NOT_READ: [Answer; 4] = [BusFault, BusFault, Allowed, Allowed];
const LOCKED: [Answer; 4] = [BusFault; 4];

fn at(register: u64, region: u64) -> u64 {
    register + APART * region
}

impl Port {
    /// The three registers of a region, and then the two cycles.
    fn protects(&mut self, region: u64, start: u32, size: u32, forbids: u32) -> Result<(), String> {
        self.writes(at(ADDR, region), start)?;
        self.writes(at(SIZE, region), size)?;
        self.writes(at(PERM, region), forbids)?;
        self.block.advance(2);
        Ok(())
    }

    /// What becomes of [`EVERY`] access of the processor to an address.
    fn answers(&self, address: u32, wanted: [Answer; 4], why: &str) -> Result<(), String> {
        let found = EVERY.map(|access| self.block.ask(Processor, access, address));
        held(found == wanted, || {
            format!("{why}: {address:#x} answers {found:?}, not {wanted:?}")
        })
    }

    fn gives(&self, asker: Asker, access: Access, wanted: Answer) -> Result<(), String> {
        let found = self.block.ask(asker, access, PLACE);
        held(found == wanted, || {
            format!("{asker:?} {access:?}: {found:?}, not {wanted:?}")
        })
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

/// The choice: they read 0 and keep nothing.
fn reserved_bits(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).has_no_reserved_bits()
}
fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for region in 0..8 {
        let data = region as u32 + 1;
        port.writes(at(ADDR, region), data << 12)?;
        port.writes(at(SIZE, region), data << 16)?;
        port.writes(at(PERM, region), 2 * (data % 3 + 1))?;
    }
    for region in 0..8 {
        let data = region as u32 + 1;
        port.reads(at(ADDR, region), data << 12, "its address")?;
        port.reads(at(SIZE, region), data << 16, "its size")?;
        port.reads(at(PERM, region), 2 * (data % 3 + 1), "what it forbids")?;
    }
    Ok(())
}

fn region(wrong: Option<Wrong>) -> Result<(), String> {
    for number in 0..8 {
        let mut port = Port::started(wrong);
        port.protects(number, PLACE, 0x3000, 6)?;
        port.answers(PLACE - 4, FREE, "before it")?;
        port.answers(PLACE, LOCKED, "its first word")?;
        port.answers(PLACE + 0x2FFC, LOCKED, "its last word")?;
        port.answers(PLACE + 0x3000, FREE, "behind it")?;
    }
    Ok(())
}

fn write_protect(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.protects(0, PLACE, 0x1000, 2)?;
    port.gives(Processor, Write, BusFault)?;
    port.gives(Processor, Read, Allowed)?;
    port.gives(Processor, Fetch, Allowed)
}

fn read_protect(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.protects(0, PLACE, 0x1000, 4)?;
    port.gives(Processor, Read, BusFault)?;
    port.gives(Processor, Write, Allowed)?;
    port.gives(Processor, Erase, Allowed)
}

fn execute(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.protects(0, PLACE, 0x1000, 4)?;
    port.gives(Processor, Fetch, BusFault)
}

fn lock(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.protects(0, PLACE, 0x1000, 6)?;
    port.block.advance(1_000_000);
    port.answers(PLACE, LOCKED, "both bits")
}

fn erase(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.protects(0, PLACE, 0x1000, 2)?;
    let found = port.block.ask(Processor, Erase, PLACE + 0x800);
    held(found != Allowed, || "its page can be erased".to_owned())
}

/// The choice: the store ends in a bus fault.
fn erase_answer(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.protects(0, PLACE, 0x1000, 2)?;
    port.gives(Processor, Erase, BusFault)
}

/// The choice: it is forbidden while one region forbids writing.
fn erase_all(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let all = |port: &mut Port, wanted: [Answer; 2], why: &str| {
        let found = [Processor, Debugger].map(|asker| port.block.ask_for_all(asker));
        held(found == wanted, || {
            format!("{why}: {found:?}, not {wanted:?}")
        })
    };
    all(&mut port, [Allowed; 2], "nothing is protected")?;
    port.protects(2, PLACE, 0x1000, 4)?;
    all(&mut port, [Allowed; 2], "a page that cannot be read")?;
    port.protects(4, FLASH, 0x1000, 2)?;
    all(&mut port, [Allowed; 2], "a region behind the flash")?;
    port.protects(3, FLASH - 0x1000, 0x1000, 2)?;
    all(
        &mut port,
        [BusFault, Ignored],
        "a page that cannot be written",
    )
}

fn fault(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.protects(0, PLACE, 0x1000, 6)?;
    port.gives(Processor, Read, BusFault)?;
    port.gives(Processor, Fetch, BusFault)?;
    port.gives(Processor, Write, BusFault)
}

fn when(wrong: Option<Wrong>) -> Result<(), String> {
    let values = [(ADDR, PLACE), (SIZE, 0x1000), (PERM, 6)];
    for [a, b, c] in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let mut port = Port::started(wrong);
        for n in [a, b, c] {
            port.block.advance(5);
            port.answers(PLACE, FREE, "a register is missing")?;
            port.writes(values[n].0, values[n].1)?;
        }
        port.answers(PLACE, FREE, "at once")?;
        port.block.advance(1);
        // A write that is ignored does not make it longer.
        port.writes(ADDR, PLACE)?;
        port.answers(PLACE, FREE, "after one cycle")?;
        port.block.advance(1);
        port.answers(PLACE, LOCKED, "after two cycles")?;
    }
    Ok(())
}

fn start(wrong: Option<Wrong>) -> Result<(), String> {
    for inside in [4, 0x800, 0xFFC] {
        let mut port = Port::started(wrong);
        port.protects(0, PLACE + inside, 0x1000, 6)?;
        port.answers(PLACE, FREE, "the page of the address")?;
        port.answers(PLACE + 0xFFC, FREE, "its last word")?;
        port.answers(PLACE + 0x1000, FREE, "the page behind it")?;
    }
    Ok(())
}

fn start_zero(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(SIZE, 0x1000)?;
    port.writes(PERM, 6)?;
    port.block.advance(100);
    port.answers(0, FREE, "no address has been written")?;
    port.writes(ADDR, 0)?;
    port.block.advance(2);
    port.answers(0, LOCKED, "0 has been written")?;
    port.writes(ADDR, PLACE)?;
    port.block.advance(2);
    port.reads(ADDR, 0, "0 was the one write")?;
    port.answers(0, LOCKED, "the region stays there")
}

fn nothing(wrong: Option<Wrong>) -> Result<(), String> {
    for (size, forbids) in [(0, 6), (0x1000, 0), (0, 0)] {
        let mut port = Port::started(wrong);
        port.protects(0, PLACE, size, forbids)?;
        port.block.advance(100);
        port.answers(PLACE, FREE, "a register is 0")?;
    }
    Ok(())
}

fn zero(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.protects(0, PLACE, 0, 0)?;
    port.writes(SIZE, 0x1000)?;
    port.writes(PERM, 2)?;
    port.block.advance(2);
    port.answers(PLACE, NOT_WRITTEN, "the first number counts")?;
    port.writes(SIZE, 0)?;
    port.writes(PERM, 0)?;
    port.reads(SIZE, 0x1000, "a 0 takes nothing back")?;
    port.reads(PERM, 2, "a 0 takes nothing back")
}

fn once(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.protects(0, PLACE, 0x1000, 2)?;
    port.protects(0, 0x5000, 0x2000, 4)?;
    port.reads(ADDR, PLACE, "the first address")?;
    port.reads(SIZE, 0x1000, "the first size")?;
    port.answers(PLACE, NOT_WRITTEN, "the first region")?;
    port.answers(0x5000, FREE, "the second one")
}

/// The choice: it is ignored as a whole.
fn perm_once(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(PERM, 2)?;
    port.writes(PERM, 6)?;
    port.reads(PERM, 2, "the first write")?;
    port.writes(at(PERM, 1), 4)?;
    port.writes(at(PERM, 1), 2)?;
    port.reads(at(PERM, 1), 4, "the first write")
}

fn read_back(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for register in [ADDR, SIZE, PERM] {
        port.reads(at(register, 5), 0, "nothing is written")?;
    }
    port.protects(5, PLACE, 0x4000, 4)?;
    for _ in 0..2 {
        port.reads(at(ADDR, 5), PLACE, "as often as one likes")?;
        port.reads(at(SIZE, 5), 0x4000, "as often as one likes")?;
        port.reads(at(PERM, 5), 4, "as often as one likes")?;
    }
    Ok(())
}

/// The choice: it protects nothing.
fn size_odd(wrong: Option<Wrong>) -> Result<(), String> {
    for size in [4, 0xFFC, 0x1004] {
        let mut port = Port::started(wrong);
        port.protects(0, PLACE, size, 6)?;
        port.answers(PLACE, FREE, "no whole pages")?;
    }
    Ok(())
}

/// The choice: it protects nothing. The half itself is allowed.
fn size_great(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.protects(0, 0, 0x4_1000, 6)?;
    port.answers(0, FREE, "more than half of the flash")?;
    port.protects(1, 0, 0x4_0000, 6)?;
    port.answers(0, LOCKED, "half of the flash")?;
    port.answers(0x3_FFFC, LOCKED, "its last word")
}

/// The choice: its pages in the flash are protected.
fn behind(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.protects(0, FLASH - 0x1000, 0x2000, 6)?;
    port.answers(FLASH - 0x1000, LOCKED, "the last page")?;
    port.protects(1, 0xFFFF_F000, 0x2000, 6)?;
    port.answers(0, FREE, "nothing begins anew at 0")
}

/// The choice: what one of them forbids is forbidden.
fn overlap(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.protects(2, PLACE, 0x2000, 2)?;
    port.protects(6, PLACE + 0x1000, 0x2000, 4)?;
    port.answers(PLACE, NOT_WRITTEN, "the first one alone")?;
    port.answers(PLACE + 0x1000, LOCKED, "both")?;
    port.answers(PLACE + 0x2000, NOT_READ, "the second one alone")
}

fn debug_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.gives(Debugger, Read, Allowed)?;
    port.protects(0, PLACE, 0x1000, 4)?;
    port.gives(Debugger, Read, ReadsZero)?;
    port.gives(Debugger, Write, Allowed)
}

fn debug_write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.protects(0, PLACE, 0x1000, 2)?;
    port.gives(Debugger, Write, Ignored)?;
    port.gives(Debugger, Read, Allowed)
}

/// The choice: nothing happens.
fn debug_erase(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.protects(0, PLACE, 0x1000, 2)?;
    port.gives(Debugger, Erase, Ignored)
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.protects(0, PLACE, 0x1000, 6)?;
    port.protects(7, 0, 0x1000, 6)?;
    port.block.reset();
    for region in [0, 7] {
        for register in [ADDR, SIZE, PERM] {
            port.reads(at(register, region), 0, "after a reset")?;
        }
    }
    port.answers(PLACE, FREE, "after a reset")?;
    port.protects(0, 0x4000, 0x1000, 2)?;
    port.answers(0x4000, NOT_WRITTEN, "it can be written again")?;
    port.answers(PLACE, FREE, "the old region is gone")
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/nrf52833-acl-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
