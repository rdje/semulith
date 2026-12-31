//! The contract checks of the tick generators, realized (`MCU-RP2350.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::rp2040_bus`] has the rules that all devices of the RP2040
//! and the RP2350 share, and [`wrong`] has the blocks that each break one of the contract's obligations.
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
        id: "CHK-TICKS-MAP-POS",
        obligation: "OB-TICKS-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-TICKS-MAP-NEG",
        obligation: "OB-TICKS-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-TICKS-ALIAS-POS",
        obligation: "OB-TICKS-ALIAS",
        evidence: Evidence::Keeps(alias),
    },
    ContractCheck {
        id: "CHK-TICKS-ALIAS-NEG",
        obligation: "OB-TICKS-ALIAS",
        evidence: Evidence::Refuses(alias, Wrong::Bus(Fault::PlacesExchanged)),
    },
    ContractCheck {
        id: "CHK-TICKS-ALIAS-READ-POS",
        obligation: "OB-TICKS-ALIAS-READ",
        evidence: Evidence::Keeps(alias_read),
    },
    ContractCheck {
        id: "CHK-TICKS-ALIAS-READ-NEG",
        obligation: "OB-TICKS-ALIAS-READ",
        evidence: Evidence::Refuses(alias_read, Wrong::Bus(Fault::OtherPlacesReadZero)),
    },
    ContractCheck {
        id: "CHK-TICKS-NARROW-WRITE-POS",
        obligation: "OB-TICKS-NARROW-WRITE",
        evidence: Evidence::Keeps(narrow_write),
    },
    ContractCheck {
        id: "CHK-TICKS-NARROW-WRITE-NEG",
        obligation: "OB-TICKS-NARROW-WRITE",
        evidence: Evidence::Refuses(narrow_write, Wrong::Bus(Fault::NarrowWritesItsBytes)),
    },
    ContractCheck {
        id: "CHK-TICKS-NARROW-READ-POS",
        obligation: "OB-TICKS-NARROW-READ",
        evidence: Evidence::Keeps(narrow_read),
    },
    ContractCheck {
        id: "CHK-TICKS-NARROW-READ-NEG",
        obligation: "OB-TICKS-NARROW-READ",
        evidence: Evidence::Refuses(narrow_read, Wrong::Bus(Fault::NarrowReadsTheLowest)),
    },
    ContractCheck {
        id: "CHK-TICKS-ACCESS-OTHER-POS",
        obligation: "OB-TICKS-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-TICKS-ACCESS-OTHER-NEG",
        obligation: "OB-TICKS-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-TICKS-RESERVED-POS",
        obligation: "OB-TICKS-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-TICKS-RESERVED-NEG",
        obligation: "OB-TICKS-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-TICKS-RESERVED-BITS-POS",
        obligation: "OB-TICKS-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-TICKS-RESERVED-BITS-NEG",
        obligation: "OB-TICKS-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-TICKS-READ-ONLY-POS",
        obligation: "OB-TICKS-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-TICKS-READ-ONLY-NEG",
        obligation: "OB-TICKS-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-TICKS-DESTINATIONS-POS",
        obligation: "OB-TICKS-DESTINATIONS",
        evidence: Evidence::Keeps(destinations),
    },
    ContractCheck {
        id: "CHK-TICKS-DESTINATIONS-NEG",
        obligation: "OB-TICKS-DESTINATIONS",
        evidence: Evidence::Refuses(destinations, Wrong::TimersExchanged),
    },
    ContractCheck {
        id: "CHK-TICKS-TICK-POS",
        obligation: "OB-TICKS-TICK",
        evidence: Evidence::Keeps(tick),
    },
    ContractCheck {
        id: "CHK-TICKS-TICK-NEG",
        obligation: "OB-TICKS-TICK",
        evidence: Evidence::Refuses(tick, Wrong::TickIsOneLonger),
    },
    ContractCheck {
        id: "CHK-TICKS-INDEPENDENT-POS",
        obligation: "OB-TICKS-INDEPENDENT",
        evidence: Evidence::Keeps(independent),
    },
    ContractCheck {
        id: "CHK-TICKS-INDEPENDENT-NEG",
        obligation: "OB-TICKS-INDEPENDENT",
        evidence: Evidence::Refuses(independent, Wrong::OneLengthForAll),
    },
    ContractCheck {
        id: "CHK-TICKS-START-POS",
        obligation: "OB-TICKS-START",
        evidence: Evidence::Keeps(start),
    },
    ContractCheck {
        id: "CHK-TICKS-START-NEG",
        obligation: "OB-TICKS-START",
        evidence: Evidence::Refuses(start, Wrong::FirstTickAtOnce),
    },
    ContractCheck {
        id: "CHK-TICKS-COUNT-POS",
        obligation: "OB-TICKS-COUNT",
        evidence: Evidence::Keeps(count),
    },
    ContractCheck {
        id: "CHK-TICKS-COUNT-NEG",
        obligation: "OB-TICKS-COUNT",
        evidence: Evidence::Refuses(count, Wrong::CountsUp),
    },
    ContractCheck {
        id: "CHK-TICKS-COUNT-STOPPED-POS",
        obligation: "OB-TICKS-COUNT-STOPPED",
        evidence: Evidence::Keeps(count_stopped),
    },
    ContractCheck {
        id: "CHK-TICKS-COUNT-STOPPED-NEG",
        obligation: "OB-TICKS-COUNT-STOPPED",
        evidence: Evidence::Refuses(count_stopped, Wrong::CountStays),
    },
    ContractCheck {
        id: "CHK-TICKS-ZERO-POS",
        obligation: "OB-TICKS-ZERO",
        evidence: Evidence::Keeps(zero),
    },
    ContractCheck {
        id: "CHK-TICKS-ZERO-NEG",
        obligation: "OB-TICKS-ZERO",
        evidence: Evidence::Refuses(zero, Wrong::ZeroIsOne),
    },
    ContractCheck {
        id: "CHK-TICKS-CHANGE-POS",
        obligation: "OB-TICKS-CHANGE",
        evidence: Evidence::Keeps(change),
    },
    ContractCheck {
        id: "CHK-TICKS-CHANGE-NEG",
        obligation: "OB-TICKS-CHANGE",
        evidence: Evidence::Refuses(change, Wrong::IntervalGoesOn),
    },
    ContractCheck {
        id: "CHK-TICKS-AGAIN-POS",
        obligation: "OB-TICKS-AGAIN",
        evidence: Evidence::Keeps(again),
    },
    ContractCheck {
        id: "CHK-TICKS-AGAIN-NEG",
        obligation: "OB-TICKS-AGAIN",
        evidence: Evidence::Refuses(again, Wrong::WriteBeginsAnew),
    },
    ContractCheck {
        id: "CHK-TICKS-RUNNING-POS",
        obligation: "OB-TICKS-RUNNING",
        evidence: Evidence::Keeps(running),
    },
    ContractCheck {
        id: "CHK-TICKS-RUNNING-NEG",
        obligation: "OB-TICKS-RUNNING",
        evidence: Evidence::Refuses(running, Wrong::RunningIsEnable),
    },
    ContractCheck {
        id: "CHK-TICKS-RESET-POS",
        obligation: "OB-TICKS-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-TICKS-RESET-NEG",
        obligation: "OB-TICKS-RESET",
        evidence: Evidence::Refuses(reset, Wrong::StartsEnabled),
    },
];

/// The place of `register` in the group of `whose`.
const fn of(whose: Destination, register: u64) -> u64 {
    EACH * whose as u64 + register
}

impl Port {
    /// Let `count` cycles pass, and count the ticks for `whose`.
    fn cycles(&mut self, whose: Destination, count: u32) -> u32 {
        (0..count)
            .map(|_| u32::from(self.block.cycle().has(whose)))
            .sum()
    }

    /// A tick for `whose` each `length` cycles from now on.
    fn starts(&mut self, whose: Destination, length: u32) -> Result<(), String> {
        self.writes(of(whose, CYCLES), length)?;
        self.writes(of(whose, CTRL), ENABLE)
    }

    /// Hold the next tick for `whose` to the cycle `wanted`.
    fn ticks_after(&mut self, whose: Destination, wanted: u32, why: &str) -> Result<(), String> {
        let (early, last) = (self.cycles(whose, wanted - 1), self.cycles(whose, 1));
        held((early, last) == (0, 1), || {
            format!("{why}: {early} ticks before cycle {wanted}, {last} with it")
        })
    }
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
    for group in 0..6 {
        port.writes(EACH * group + 4, 0x100 + group as u32)?;
        port.writes(EACH * group, (group % 2) as u32)?;
    }
    for group in 0..6 {
        let is_started = group % 2 == 1;
        port.reads(EACH * group, if is_started { 3 } else { 0 }, "CTRL")?;
        port.reads(EACH * group + 4, 0x100 + group as u32, "CYCLES")?;
        port.reads(
            EACH * group + 8,
            if is_started { 0x100 + group as u32 } else { 0 },
            "COUNT",
        )?;
    }
    Ok(())
}

fn destinations(wrong: Option<Wrong>) -> Result<(), String> {
    use Destination::{Proc0, Proc1, Riscv, Timer0, Timer1, Watchdog};
    let every = [Proc0, Proc1, Timer0, Timer1, Watchdog, Riscv];
    for (group, whose) in every.into_iter().enumerate() {
        let mut port = Port::started(wrong);
        port.writes(EACH * group as u64 + CYCLES, 3)?;
        port.writes(EACH * group as u64 + CTRL, ENABLE)?;
        for other in every {
            let count = port.cycles(other, 3);
            held(count == u32::from(other == whose), || {
                format!("group {group} is started: {other:?} gets {count} ticks")
            })?;
        }
    }
    Ok(())
}

fn tick(wrong: Option<Wrong>) -> Result<(), String> {
    for (length, count) in [(1, 7), (12, 5), (511, 3)] {
        let mut port = Port::started(wrong);
        port.starts(Destination::Timer0, length)?;
        for _ in 0..count {
            port.ticks_after(Destination::Timer0, length, "each interval")?;
        }
    }
    let mut port = Port::started(wrong);
    port.writes(of(Destination::Timer0, CYCLES), 12)?;
    held(port.cycles(Destination::Timer0, 100) == 0, || {
        "a tick without ENABLE".to_owned()
    })
}

fn independent(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.starts(Destination::Watchdog, 40)?;
    port.starts(Destination::Riscv, 7)?;
    port.reads(of(Destination::Watchdog, CYCLES), 40, "its own length")?;
    let count = port.cycles(Destination::Watchdog, 80);
    held(count == 2, || {
        format!("{count} ticks in 80 cycles, with a length of 40")
    })?;
    port.writes(of(Destination::Watchdog, CTRL), 0)?;
    let count = port.cycles(Destination::Riscv, 70);
    held(count == 10, || {
        format!("the other group is stopped: {count} ticks in 70 cycles, with a length of 7")
    })
}

/// The choice: a whole interval.
fn start(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.starts(Destination::Timer1, 9)?;
    port.ticks_after(Destination::Timer1, 9, "the first tick")?;
    port.cycles(Destination::Timer1, 4);
    port.writes(of(Destination::Timer1, CTRL), 0)?;
    port.writes(of(Destination::Timer1, CTRL), ENABLE)?;
    port.ticks_after(Destination::Timer1, 9, "started once more")
}

fn count(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.starts(Destination::Proc1, 5)?;
    for left in [5, 4, 3, 2, 1, 5, 4] {
        port.reads(of(Destination::Proc1, COUNT), left, "what remains")?;
        port.block.cycle();
    }
    Ok(())
}

/// The choice: 0.
fn count_stopped(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.starts(Destination::Proc0, 10)?;
    port.cycles(Destination::Proc0, 3);
    port.writes(of(Destination::Proc0, CTRL), 0)?;
    port.reads(of(Destination::Proc0, COUNT), 0, "the ticks are stopped")
}

/// The choice: none comes.
fn zero(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(of(Destination::Riscv, CTRL), ENABLE)?;
    let count = port.cycles(Destination::Riscv, 2_000);
    held(count == 0, || format!("{count} ticks of 0 cycles"))
}

/// The choice: a new interval begins.
fn change(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.starts(Destination::Timer0, 10)?;
    port.cycles(Destination::Timer0, 7);
    port.writes(of(Destination::Timer0, CYCLES), 6)?;
    port.ticks_after(Destination::Timer0, 6, "a new length")
}

/// The choice: the interval goes on.
fn again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.starts(Destination::Timer0, 10)?;
    port.cycles(Destination::Timer0, 7);
    port.writes(of(Destination::Timer0, CTRL), ENABLE)?;
    port.ticks_after(Destination::Timer0, 3, "started twice")
}

fn running(wrong: Option<Wrong>) -> Result<(), String> {
    for (length, enable, wanted) in [(1, 1, RUNNING), (1, 0, 0), (0, 1, 0), (LONGEST, 1, RUNNING)] {
        let mut port = Port::started(wrong);
        port.writes(CYCLES, length)?;
        port.writes(CTRL, enable)?;
        port.reads(CTRL, wanted | enable, "RUNNING")?;
    }
    Ok(())
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for register in 0..18 {
        port.reads(4 * register, 0, "after a power-up")?;
    }
    Ok(())
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/rp2350-ticks-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
