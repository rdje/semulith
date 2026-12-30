//! The contract checks of the arbiters of the bus, realized (`MCU-RP2040.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::rp2040_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the arbiters that each break one of the contract's obligations.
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
        id: "CHK-BUSCTRL-MAP-POS",
        obligation: "OB-BUSCTRL-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-MAP-NEG",
        obligation: "OB-BUSCTRL-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-ALIAS-POS",
        obligation: "OB-BUSCTRL-ALIAS",
        evidence: Evidence::Keeps(alias),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-ALIAS-NEG",
        obligation: "OB-BUSCTRL-ALIAS",
        evidence: Evidence::Refuses(alias, Wrong::Bus(Fault::PlacesExchanged)),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-ALIAS-READ-POS",
        obligation: "OB-BUSCTRL-ALIAS-READ",
        evidence: Evidence::Keeps(alias_read),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-ALIAS-READ-NEG",
        obligation: "OB-BUSCTRL-ALIAS-READ",
        evidence: Evidence::Refuses(alias_read, Wrong::Bus(Fault::OtherPlacesReadZero)),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-NARROW-WRITE-POS",
        obligation: "OB-BUSCTRL-NARROW-WRITE",
        evidence: Evidence::Keeps(narrow_write),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-NARROW-WRITE-NEG",
        obligation: "OB-BUSCTRL-NARROW-WRITE",
        evidence: Evidence::Refuses(narrow_write, Wrong::Bus(Fault::NarrowWritesItsBytes)),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-NARROW-READ-POS",
        obligation: "OB-BUSCTRL-NARROW-READ",
        evidence: Evidence::Keeps(narrow_read),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-NARROW-READ-NEG",
        obligation: "OB-BUSCTRL-NARROW-READ",
        evidence: Evidence::Refuses(narrow_read, Wrong::Bus(Fault::NarrowReadsTheLowest)),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-ACCESS-OTHER-POS",
        obligation: "OB-BUSCTRL-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-ACCESS-OTHER-NEG",
        obligation: "OB-BUSCTRL-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-RESERVED-POS",
        obligation: "OB-BUSCTRL-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-RESERVED-NEG",
        obligation: "OB-BUSCTRL-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-RESERVED-BITS-POS",
        obligation: "OB-BUSCTRL-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-RESERVED-BITS-NEG",
        obligation: "OB-BUSCTRL-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-READ-ONLY-POS",
        obligation: "OB-BUSCTRL-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-READ-ONLY-NEG",
        obligation: "OB-BUSCTRL-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-ONE-POS",
        obligation: "OB-BUSCTRL-ONE",
        evidence: Evidence::Keeps(one),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-ONE-NEG",
        obligation: "OB-BUSCTRL-ONE",
        evidence: Evidence::Refuses(one, Wrong::AllAreGranted),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-PRIORITY-POS",
        obligation: "OB-BUSCTRL-PRIORITY",
        evidence: Evidence::Keeps(priority),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-PRIORITY-NEG",
        obligation: "OB-BUSCTRL-PRIORITY",
        evidence: Evidence::Refuses(priority, Wrong::PriorityIsIgnored),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-TURNS-POS",
        obligation: "OB-BUSCTRL-TURNS",
        evidence: Evidence::Keeps(turns),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-TURNS-NEG",
        obligation: "OB-BUSCTRL-TURNS",
        evidence: Evidence::Refuses(turns, Wrong::LowestFirst),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-TURN-FIRST-POS",
        obligation: "OB-BUSCTRL-TURN-FIRST",
        evidence: Evidence::Keeps(turn_first),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-TURN-FIRST-NEG",
        obligation: "OB-BUSCTRL-TURN-FIRST",
        evidence: Evidence::Refuses(turn_first, Wrong::DmaFirst),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-PORTS-POS",
        obligation: "OB-BUSCTRL-PORTS",
        evidence: Evidence::Keeps(ports),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-PORTS-NEG",
        obligation: "OB-BUSCTRL-PORTS",
        evidence: Evidence::Refuses(ports, Wrong::PortsShareTheirTurns),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-ACK-POS",
        obligation: "OB-BUSCTRL-ACK",
        evidence: Evidence::Keeps(ack),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-ACK-NEG",
        obligation: "OB-BUSCTRL-ACK",
        evidence: Evidence::Refuses(ack, Wrong::AckStaysClear),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-ACK-TIME-POS",
        obligation: "OB-BUSCTRL-ACK-TIME",
        evidence: Evidence::Keeps(ack_time),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-ACK-TIME-NEG",
        obligation: "OB-BUSCTRL-ACK-TIME",
        evidence: Evidence::Refuses(ack_time, Wrong::AckIsAlwaysSet),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-COUNT-POS",
        obligation: "OB-BUSCTRL-COUNT",
        evidence: Evidence::Keeps(count),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-COUNT-NEG",
        obligation: "OB-BUSCTRL-COUNT",
        evidence: Evidence::Refuses(count, Wrong::PortsInAnotherOrder),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-CONTESTED-POS",
        obligation: "OB-BUSCTRL-CONTESTED",
        evidence: Evidence::Keeps(contested),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-CONTESTED-NEG",
        obligation: "OB-BUSCTRL-CONTESTED",
        evidence: Evidence::Refuses(contested, Wrong::EveryAccessIsContested),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-SATURATES-POS",
        obligation: "OB-BUSCTRL-SATURATES",
        evidence: Evidence::Keeps(saturates),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-SATURATES-NEG",
        obligation: "OB-BUSCTRL-SATURATES",
        evidence: Evidence::Refuses(saturates, Wrong::CountersWrap),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-CLEAR-POS",
        obligation: "OB-BUSCTRL-CLEAR",
        evidence: Evidence::Keeps(clear),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-CLEAR-NEG",
        obligation: "OB-BUSCTRL-CLEAR",
        evidence: Evidence::Refuses(clear, Wrong::OnlyOnesClear),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-CLEAR-ALIAS-POS",
        obligation: "OB-BUSCTRL-CLEAR-ALIAS",
        evidence: Evidence::Keeps(clear_alias),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-CLEAR-ALIAS-NEG",
        obligation: "OB-BUSCTRL-CLEAR-ALIAS",
        evidence: Evidence::Refuses(clear_alias, Wrong::AliasesDoNotClear),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-NO-EVENT-POS",
        obligation: "OB-BUSCTRL-NO-EVENT",
        evidence: Evidence::Keeps(no_event),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-NO-EVENT-NEG",
        obligation: "OB-BUSCTRL-NO-EVENT",
        evidence: Evidence::Refuses(no_event, Wrong::SpareSelectionsCountAll),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-SELECT-KEEPS-POS",
        obligation: "OB-BUSCTRL-SELECT-KEEPS",
        evidence: Evidence::Keeps(select_keeps),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-SELECT-KEEPS-NEG",
        obligation: "OB-BUSCTRL-SELECT-KEEPS",
        evidence: Evidence::Refuses(select_keeps, Wrong::SelectionClears),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-RESET-POS",
        obligation: "OB-BUSCTRL-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-BUSCTRL-RESET-NEG",
        obligation: "OB-BUSCTRL-RESET",
        evidence: Evidence::Refuses(reset, Wrong::CountsFromTheStart),
    },
];

const ALL: u32 = 0xF;
const BOTH: u32 = PROC0 | PROC1;

impl Port {
    /// Each time the same masters want `port`. These are let through, one after another.
    fn lets(&mut self, port: Target, wants: u32, wanted: &[u32]) -> Result<(), String> {
        let granted: Vec<u32> = wanted
            .iter()
            .map(|_| self.block.grant(port, wants))
            .collect();
        held(granted == wanted, || {
            format!("{wants:#x} want it, and {granted:?} are let through")
        })
    }

    /// Two masters want `port`, and then the one that waited.
    fn meet(&mut self, port: Target) {
        let first = self.block.grant(port, BOTH);
        self.block.grant(port, BOTH & !first);
    }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(0x0, 0x10)?;
    for at in [0xC, 0x14, 0x1C, 0x24] {
        port.writes(at, 0x13)?;
    }
    port.block.grant(Target::Rom, PROC0);
    port.reads(0x0, 0x10, "the priorities")?;
    for at in [0x8, 0x10, 0x18, 0x20] {
        port.reads(at, 1, "a counter")?;
        port.reads(at + 4, 0x13, "its selection")?;
    }
    Ok(())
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

fn one(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for wants in 0..16 {
        let granted = port.block.grant(Target::Sram0, wants);
        let is_one = granted.count_ones() == u32::from(wants != 0) && granted & !wants == 0;
        held(is_one, || {
            format!("{wants:#x} want it, and {granted:#x} are let through")
        })?;
    }
    Ok(())
}

fn priority(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (bit, master) in [(0, PROC0), (4, PROC1), (8, DMA_R), (12, DMA_W)] {
        port.writes(BUS_PRIORITY, 1 << bit)?;
        port.lets(Target::Sram0, ALL, &[master; 3])?;
    }
    Ok(())
}

fn turns(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let mut counts = [0; 4];
    for _ in 0..40 {
        counts[port.block.grant(Target::Sram0, ALL).trailing_zeros() as usize] += 1;
    }
    held(counts == [10; 4], || {
        format!("of 40 accesses the masters have {counts:?}")
    })
}

/// The choice: processor 0, processor 1, reads and then writes of the DMA controller.
fn turn_first(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).lets(Target::Sram0, ALL, &[PROC0, PROC1, DMA_R, DMA_W, PROC0])
}

fn ports(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.lets(Target::Sram0, BOTH, &[PROC0])?;
    port.lets(Target::Sram1, BOTH, &[PROC0])?;
    port.lets(Target::Sram0, BOTH, &[PROC1])
}

fn ack(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(BUS_PRIORITY, 1)?;
    port.block.advance();
    port.reads(BUS_PRIORITY_ACK, 1, "all arbiters know it")
}

/// The choice: after a cycle.
fn ack_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.advance();
    port.writes(BUS_PRIORITY, 1)?;
    port.reads(BUS_PRIORITY_ACK, 0, "in the same cycle")?;
    port.block.advance();
    port.reads(BUS_PRIORITY_ACK, 1, "a cycle later")
}

fn count(wrong: Option<Wrong>) -> Result<(), String> {
    let events = [
        (1, Target::Apb),
        (3, Target::Fastperi),
        (5, Target::Sram5),
        (7, Target::Sram4),
        (15, Target::Sram0),
        (17, Target::XipMain),
        (19, Target::Rom),
    ];
    for (event, wanted) in events {
        let mut port = Port::started(wrong);
        port.writes(PERFSEL0, event)?;
        for (_, other) in events {
            port.block.grant(other, PROC0);
        }
        port.block.grant(wanted, PROC1);
        port.reads(PERFCTR0, 2, "one access to each, and another one")?;
    }
    Ok(())
}

fn contested(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(PERFSEL0, 8)?;
    port.block.grant(Target::Sram3, PROC0);
    port.block.grant(Target::Sram3, PROC0);
    port.reads(PERFCTR0, 0, "nobody was in the way")?;
    port.meet(Target::Sram3);
    port.meet(Target::Sram3);
    port.reads(PERFCTR0, 2, "two had to wait")
}

fn saturates(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(PERFSEL0, 19)?;
    port.block.nearly_full(0);
    for _ in 0..3 {
        port.block.grant(Target::Rom, PROC0);
    }
    port.reads(PERFCTR0, MOST, "it stops")
}

fn clear(wrong: Option<Wrong>) -> Result<(), String> {
    for data in [0, 1, u32::MAX] {
        let mut port = Port::started(wrong);
        port.writes(PERFSEL0, 19)?;
        for _ in 0..5 {
            port.block.grant(Target::Rom, PROC0);
        }
        port.writes(PERFCTR0, data)?;
        port.reads(PERFCTR0, 0, "a value is written")?;
    }
    Ok(())
}

/// The choice: it clears.
fn clear_alias(wrong: Option<Wrong>) -> Result<(), String> {
    for place in 1..4 {
        let mut port = Port::started(wrong);
        port.writes(PERFSEL0, 19)?;
        port.block.grant(Target::Rom, PROC0);
        port.writes(PERFCTR0 + 0x1000 * place, 0)?;
        port.reads(PERFCTR0, 0, "a write at another place")?;
    }
    Ok(())
}

/// The choice: nothing.
fn no_event(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for event in 20..32 {
        port.writes(PERFSEL0, event)?;
        port.meet(Target::Rom);
        port.meet(Target::Apb);
    }
    port.reads(PERFCTR0, 0, "a selection without an event")
}

/// The choice: it stays.
fn select_keeps(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(PERFSEL0, 19)?;
    port.block.grant(Target::Rom, PROC0);
    port.writes(PERFSEL0, 1)?;
    port.reads(PERFCTR0, 1, "after a new selection")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for _ in 0..2 {
        port.reads(BUS_PRIORITY, 0, "after a reset")?;
        for at in [0x8, 0x10, 0x18, 0x20] {
            port.reads(at, 0, "after a reset")?;
            port.reads(at + 4, 0x1F, "after a reset")?;
        }
        for each in [Target::Apb, Target::Rom] {
            port.meet(each);
        }
        port.reads(0x8, 0, "nothing is counted yet")?;
        port.writes(BUS_PRIORITY, 0x1111)?;
        port.writes(0xC, 1)?;
        port.meet(Target::Apb);
        port.block.reset();
    }
    Ok(())
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/rp2040-busctrl-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
