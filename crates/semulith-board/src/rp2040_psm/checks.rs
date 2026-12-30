//! The contract checks of the power-on state machine, realized (`MCU-RP2040.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::rp2040_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the machines that each break one of the contract's obligations.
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
        id: "CHK-PSM-MAP-POS",
        obligation: "OB-PSM-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-PSM-MAP-NEG",
        obligation: "OB-PSM-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-PSM-ALIAS-POS",
        obligation: "OB-PSM-ALIAS",
        evidence: Evidence::Keeps(alias),
    },
    ContractCheck {
        id: "CHK-PSM-ALIAS-NEG",
        obligation: "OB-PSM-ALIAS",
        evidence: Evidence::Refuses(alias, Wrong::Bus(Fault::PlacesExchanged)),
    },
    ContractCheck {
        id: "CHK-PSM-ALIAS-READ-POS",
        obligation: "OB-PSM-ALIAS-READ",
        evidence: Evidence::Keeps(alias_read),
    },
    ContractCheck {
        id: "CHK-PSM-ALIAS-READ-NEG",
        obligation: "OB-PSM-ALIAS-READ",
        evidence: Evidence::Refuses(alias_read, Wrong::Bus(Fault::OtherPlacesReadZero)),
    },
    ContractCheck {
        id: "CHK-PSM-NARROW-WRITE-POS",
        obligation: "OB-PSM-NARROW-WRITE",
        evidence: Evidence::Keeps(narrow_write),
    },
    ContractCheck {
        id: "CHK-PSM-NARROW-WRITE-NEG",
        obligation: "OB-PSM-NARROW-WRITE",
        evidence: Evidence::Refuses(narrow_write, Wrong::Bus(Fault::NarrowWritesItsBytes)),
    },
    ContractCheck {
        id: "CHK-PSM-NARROW-READ-POS",
        obligation: "OB-PSM-NARROW-READ",
        evidence: Evidence::Keeps(narrow_read),
    },
    ContractCheck {
        id: "CHK-PSM-NARROW-READ-NEG",
        obligation: "OB-PSM-NARROW-READ",
        evidence: Evidence::Refuses(narrow_read, Wrong::Bus(Fault::NarrowReadsTheLowest)),
    },
    ContractCheck {
        id: "CHK-PSM-ACCESS-OTHER-POS",
        obligation: "OB-PSM-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-PSM-ACCESS-OTHER-NEG",
        obligation: "OB-PSM-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-PSM-RESERVED-POS",
        obligation: "OB-PSM-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-PSM-RESERVED-NEG",
        obligation: "OB-PSM-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-PSM-RESERVED-BITS-POS",
        obligation: "OB-PSM-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-PSM-RESERVED-BITS-NEG",
        obligation: "OB-PSM-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-PSM-READ-ONLY-POS",
        obligation: "OB-PSM-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-PSM-READ-ONLY-NEG",
        obligation: "OB-PSM-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-PSM-SEQUENCE-POS",
        obligation: "OB-PSM-SEQUENCE",
        evidence: Evidence::Keeps(sequence),
    },
    ContractCheck {
        id: "CHK-PSM-SEQUENCE-NEG",
        obligation: "OB-PSM-SEQUENCE",
        evidence: Evidence::Refuses(sequence, Wrong::BusBeforeTheMemories),
    },
    ContractCheck {
        id: "CHK-PSM-WAIT-POS",
        obligation: "OB-PSM-WAIT",
        evidence: Evidence::Keeps(wait),
    },
    ContractCheck {
        id: "CHK-PSM-WAIT-NEG",
        obligation: "OB-PSM-WAIT",
        evidence: Evidence::Refuses(wait, Wrong::NobodyWaits),
    },
    ContractCheck {
        id: "CHK-PSM-ROSC-POS",
        obligation: "OB-PSM-ROSC",
        evidence: Evidence::Keeps(rosc),
    },
    ContractCheck {
        id: "CHK-PSM-ROSC-NEG",
        obligation: "OB-PSM-ROSC",
        evidence: Evidence::Refuses(rosc, Wrong::RoscIsDoneAtOnce),
    },
    ContractCheck {
        id: "CHK-PSM-XOSC-POS",
        obligation: "OB-PSM-XOSC",
        evidence: Evidence::Keeps(xosc),
    },
    ContractCheck {
        id: "CHK-PSM-XOSC-NEG",
        obligation: "OB-PSM-XOSC",
        evidence: Evidence::Refuses(xosc, Wrong::XoscIsNeverDone),
    },
    ContractCheck {
        id: "CHK-PSM-STEP-TIME-POS",
        obligation: "OB-PSM-STEP-TIME",
        evidence: Evidence::Keeps(step_time),
    },
    ContractCheck {
        id: "CHK-PSM-STEP-TIME-NEG",
        obligation: "OB-PSM-STEP-TIME",
        evidence: Evidence::Refuses(step_time, Wrong::StepsTakeTwo),
    },
    ContractCheck {
        id: "CHK-PSM-TOGETHER-POS",
        obligation: "OB-PSM-TOGETHER",
        evidence: Evidence::Keeps(together),
    },
    ContractCheck {
        id: "CHK-PSM-TOGETHER-NEG",
        obligation: "OB-PSM-TOGETHER",
        evidence: Evidence::Refuses(together, Wrong::MemoriesWaitForTheRom),
    },
    ContractCheck {
        id: "CHK-PSM-SIO-PLACE-POS",
        obligation: "OB-PSM-SIO-PLACE",
        evidence: Evidence::Keeps(sio_place),
    },
    ContractCheck {
        id: "CHK-PSM-SIO-PLACE-NEG",
        obligation: "OB-PSM-SIO-PLACE",
        evidence: Evidence::Refuses(sio_place, Wrong::SioComesWithTheBus),
    },
    ContractCheck {
        id: "CHK-PSM-PROCESSORS-POS",
        obligation: "OB-PSM-PROCESSORS",
        evidence: Evidence::Keeps(processors),
    },
    ContractCheck {
        id: "CHK-PSM-PROCESSORS-NEG",
        obligation: "OB-PSM-PROCESSORS",
        evidence: Evidence::Refuses(processors, Wrong::SecondProcessorWaits),
    },
    ContractCheck {
        id: "CHK-PSM-DONE-POS",
        obligation: "OB-PSM-DONE",
        evidence: Evidence::Keeps(done),
    },
    ContractCheck {
        id: "CHK-PSM-DONE-NEG",
        obligation: "OB-PSM-DONE",
        evidence: Evidence::Refuses(done, Wrong::DoneIsEverything),
    },
    ContractCheck {
        id: "CHK-PSM-STOPPED-POS",
        obligation: "OB-PSM-STOPPED",
        evidence: Evidence::Keeps(stopped),
    },
    ContractCheck {
        id: "CHK-PSM-STOPPED-NEG",
        obligation: "OB-PSM-STOPPED",
        evidence: Evidence::Refuses(stopped, Wrong::StoppingItResets),
    },
    ContractCheck {
        id: "CHK-PSM-FORCE-OFF-POS",
        obligation: "OB-PSM-FORCE-OFF",
        evidence: Evidence::Keeps(force_off),
    },
    ContractCheck {
        id: "CHK-PSM-FORCE-OFF-NEG",
        obligation: "OB-PSM-FORCE-OFF",
        evidence: Evidence::Refuses(force_off, Wrong::OffIsIgnored),
    },
    ContractCheck {
        id: "CHK-PSM-FORCE-AFTER-POS",
        obligation: "OB-PSM-FORCE-AFTER",
        evidence: Evidence::Keeps(force_after),
    },
    ContractCheck {
        id: "CHK-PSM-FORCE-AFTER-NEG",
        obligation: "OB-PSM-FORCE-AFTER",
        evidence: Evidence::Refuses(force_after, Wrong::OthersStayOut),
    },
    ContractCheck {
        id: "CHK-PSM-FORCE-ON-POS",
        obligation: "OB-PSM-FORCE-ON",
        evidence: Evidence::Keeps(force_on),
    },
    ContractCheck {
        id: "CHK-PSM-FORCE-ON-NEG",
        obligation: "OB-PSM-FORCE-ON",
        evidence: Evidence::Refuses(force_on, Wrong::OnIsIgnored),
    },
    ContractCheck {
        id: "CHK-PSM-FORCE-BOTH-POS",
        obligation: "OB-PSM-FORCE-BOTH",
        evidence: Evidence::Keeps(force_both),
    },
    ContractCheck {
        id: "CHK-PSM-FORCE-BOTH-NEG",
        obligation: "OB-PSM-FORCE-BOTH",
        evidence: Evidence::Refuses(force_both, Wrong::OnWins),
    },
    ContractCheck {
        id: "CHK-PSM-FORCE-CHAIN-POS",
        obligation: "OB-PSM-FORCE-CHAIN",
        evidence: Evidence::Keeps(force_chain),
    },
    ContractCheck {
        id: "CHK-PSM-FORCE-CHAIN-NEG",
        obligation: "OB-PSM-FORCE-CHAIN",
        evidence: Evidence::Refuses(force_chain, Wrong::WaitsForAll),
    },
    ContractCheck {
        id: "CHK-PSM-WATCHDOG-POS",
        obligation: "OB-PSM-WATCHDOG",
        evidence: Evidence::Keeps(watchdog),
    },
    ContractCheck {
        id: "CHK-PSM-WATCHDOG-NEG",
        obligation: "OB-PSM-WATCHDOG",
        evidence: Evidence::Refuses(watchdog, Wrong::OnlyTheSelected),
    },
    ContractCheck {
        id: "CHK-PSM-WATCHDOG-NONE-POS",
        obligation: "OB-PSM-WATCHDOG-NONE",
        evidence: Evidence::Keeps(watchdog_none),
    },
    ContractCheck {
        id: "CHK-PSM-WATCHDOG-NONE-NEG",
        obligation: "OB-PSM-WATCHDOG-NONE",
        evidence: Evidence::Refuses(watchdog_none, Wrong::WatchdogResetsAll),
    },
    ContractCheck {
        id: "CHK-PSM-WATCHDOG-KEEPS-POS",
        obligation: "OB-PSM-WATCHDOG-KEEPS",
        evidence: Evidence::Keeps(watchdog_keeps),
    },
    ContractCheck {
        id: "CHK-PSM-WATCHDOG-KEEPS-NEG",
        obligation: "OB-PSM-WATCHDOG-KEEPS",
        evidence: Evidence::Refuses(watchdog_keeps, Wrong::WatchdogClears),
    },
    ContractCheck {
        id: "CHK-PSM-RESET-POS",
        obligation: "OB-PSM-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-PSM-RESET-NEG",
        obligation: "OB-PSM-RESET",
        evidence: Evidence::Refuses(reset, Wrong::StartsReady),
    },
];

const PROCESSORS: u32 = PROC0 | PROC1;

impl Port {
    /// A chip that has started.
    fn ready(wrong: Option<Wrong>) -> Self {
        let mut port = Self::started(wrong);
        port.cycles(20, true);
        port
    }

    fn cycles(&mut self, count: u32, is_stable: bool) {
        (0..count).for_each(|_| self.block.cycle(is_stable));
    }

    fn are_out(&self, parts: u32, why: &str) -> Result<(), String> {
        let out = self.block.out();
        held(out == parts, || {
            format!("{why}: {out:#x} are out of reset, not {parts:#x}")
        })
    }

    /// When each of the parts comes out of reset, in cycles from the first.
    fn times(&mut self, parts: &[u32]) -> Vec<Option<u32>> {
        let mut times = vec![None; parts.len()];
        for cycle in 0..30 {
            self.block.cycle(true);
            for (time, part) in times.iter_mut().zip(parts) {
                if time.is_none() && self.block.out() & part != 0 {
                    *time = Some(cycle);
                }
            }
        }
        times
    }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.writes(0x0, 0x11)?;
    port.writes(0x4, PROC1)?;
    port.writes(0x8, 0x33)?;
    port.reads(0x0, 0x11, "what is forced on")?;
    port.reads(0x4, PROC1, "what is forced off")?;
    port.reads(0x8, 0x33, "what the watchdog resets")?;
    port.reads(0xC, 0xFFFF, "what is ready")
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

fn sequence(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let parts = [
        ROSC,
        XOSC,
        CLOCKS,
        RESETS,
        VREG_AND_CHIP_RESET,
        XIP,
        ROM,
        BUSFABRIC,
        PROC0,
    ];
    let times = port.times(&parts);
    held(times.is_sorted() && times[0].is_some(), || {
        format!("the parts come at {times:?}")
    })
}

fn wait(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let parts = [
        XOSC,
        CLOCKS,
        RESETS,
        VREG_AND_CHIP_RESET,
        XIP,
        ROM,
        BUSFABRIC,
        PROC0,
    ];
    let times = port.times(&parts);
    held(times.windows(2).all(|pair| pair[0] < pair[1]), || {
        format!("the parts come at {times:?}")
    })
}

fn rosc(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.cycles(100, false);
    port.are_out(ROSC, "without a stable oscillator")?;
    port.reads(DONE, 0, "nothing is ready")?;
    port.cycles(1, true);
    port.are_out(ROSC | XOSC, "with one")?;
    port.reads(DONE, 3, "both are ready")
}

fn xosc(wrong: Option<Wrong>) -> Result<(), String> {
    let port = Port::ready(wrong);
    port.are_out(PARTS, "nobody has started the crystal oscillator")
}

/// The choice: a cycle for each step.
fn step_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let times = port.times(&[ROSC, XOSC, CLOCKS, PROC0]);
    held(times == [Some(0), Some(1), Some(2), Some(8)], || {
        format!("the parts come at {times:?}")
    })
}

/// The choice: they come at once.
fn together(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let times = port.times(&[ROM, 1 << 6, 1 << 7, 1 << 8, 1 << 9, 1 << 10, 1 << 11]);
    held(times == [Some(6); 7], || format!("they come at {times:?}"))
}

/// The choice: with the processors.
fn sio_place(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let times = port.times(&[SIO, PROC0]);
    held(times[0] == times[1], || {
        format!("SIO and the processors come at {times:?}")
    })
}

fn processors(wrong: Option<Wrong>) -> Result<(), String> {
    let port = Port::ready(wrong);
    let out = port.block.out() & PROCESSORS;
    held(out == PROCESSORS, || format!("{out:#x} are out of reset"))
}

fn done(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.reads(DONE, PARTS, "all are ready")?;
    port.writes(FRCE_OFF, BUSFABRIC)?;
    port.reads(
        DONE,
        PARTS & !(BUSFABRIC | SIO | PROCESSORS),
        "some are in reset",
    )
}

/// The choice: it is still done.
fn stopped(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.cycles(10, false);
    port.are_out(PARTS, "the oscillator has stopped")?;
    port.reads(DONE, PARTS, "all are ready")
}

fn force_off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.writes(FRCE_OFF, PROC1)?;
    port.are_out(PARTS & !PROC1, "at once")?;
    port.cycles(10, true);
    port.are_out(PARTS & !PROC1, "and it stays there")?;
    port.writes(FRCE_OFF, 0)?;
    port.cycles(1, true);
    port.are_out(PARTS, "until it may leave")
}

fn force_after(wrong: Option<Wrong>) -> Result<(), String> {
    let later = [(XIP, 0x200F), (CLOCKS, 0x3), (ROM, 0x3FCF), (ROSC, 0)];
    for (part, left) in later {
        let mut port = Port::ready(wrong);
        port.writes(FRCE_OFF, part)?;
        port.are_out(left, "a part and those after it")?;
    }
    Ok(())
}

fn force_on(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(FRCE_ON, XIP)?;
    port.are_out(XIP, "nothing else has begun")?;
    port.reads(DONE, XIP, "it is ready")?;
    port.writes(WDSEL, XIP)?;
    port.block.fire();
    port.are_out(XIP, "the watchdog has fired")
}

/// The choice: it is in reset.
fn force_both(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.writes(FRCE_ON, PROC1)?;
    port.writes(FRCE_OFF, PROC1)?;
    port.are_out(PARTS & !PROC1, "forced both ways")
}

/// The choice: that one alone counts.
fn force_chain(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.writes(FRCE_ON, BUSFABRIC)?;
    port.writes(FRCE_OFF, RESETS)?;
    port.are_out(
        ROSC | XOSC | CLOCKS | BUSFABRIC | SIO | PROCESSORS,
        "the processors look at the bus",
    )
}

fn watchdog(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.writes(WDSEL, RESETS)?;
    port.are_out(PARTS, "nothing has happened yet")?;
    port.block.fire();
    port.are_out(0x7, "the selected one and those after it")?;
    port.cycles(1, false);
    port.are_out(0xF, "the sequence goes on there")?;
    port.cycles(5, false);
    port.are_out(PARTS, "to its end")
}

fn watchdog_none(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.block.fire();
    port.are_out(PARTS, "nothing is selected")
}

/// The choice: they do.
fn watchdog_keeps(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.writes(WDSEL, 0x1_FFFC)?;
    port.block.fire();
    port.reads(WDSEL, 0x1_FFFC, "after the watchdog")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for _ in 0..2 {
        port.are_out(0, "after a reset")?;
        for at in [FRCE_ON, FRCE_OFF, WDSEL, DONE] {
            port.reads(at, 0, "after a reset")?;
        }
        port.cycles(9, true);
        port.are_out(PARTS, "after the sequence")?;
        port.writes(WDSEL, 5)?;
        port.writes(FRCE_ON, 5)?;
        port.block.reset();
    }
    Ok(())
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract = include_str!("../../../../profiles/rp2040-psm-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
