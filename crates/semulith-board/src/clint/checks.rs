//! The timer block's contract checks, realized (`P5-BOARD.15` slice c).
//!
//! [`crate::contract`] says what a check is, and [`wrong`] has the blocks that each break one of the
//! contract's 18 obligations.
//!
//! Six obligations record what the sources leave open. Their examinations hold the model to its own
//! choice, which is not a fact about the part: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use AccessWidth::{B, D, H, W};

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-CLINT-MAP-POS",
        obligation: "OB-CLINT-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-CLINT-MAP-NEG",
        obligation: "OB-CLINT-MAP",
        evidence: Evidence::Refuses(map, Wrong::MsipEightApart),
    },
    ContractCheck {
        id: "CHK-CLINT-HARTS-POS",
        obligation: "OB-CLINT-HARTS",
        evidence: Evidence::Keeps(harts),
    },
    ContractCheck {
        id: "CHK-CLINT-HARTS-NEG",
        obligation: "OB-CLINT-HARTS",
        evidence: Evidence::Refuses(harts, Wrong::ServesOneMore),
    },
    ContractCheck {
        id: "CHK-CLINT-MSIP-POS",
        obligation: "OB-CLINT-MSIP",
        evidence: Evidence::Keeps(msip),
    },
    ContractCheck {
        id: "CHK-CLINT-MSIP-NEG",
        obligation: "OB-CLINT-MSIP",
        evidence: Evidence::Refuses(msip, Wrong::KeepsEveryBit),
    },
    ContractCheck {
        id: "CHK-CLINT-MSIP-PENDING-POS",
        obligation: "OB-CLINT-MSIP-PENDING",
        evidence: Evidence::Keeps(msip_pending),
    },
    ContractCheck {
        id: "CHK-CLINT-MSIP-PENDING-NEG",
        obligation: "OB-CLINT-MSIP-PENDING",
        evidence: Evidence::Refuses(msip_pending, Wrong::NeverPending),
    },
    ContractCheck {
        id: "CHK-CLINT-MSIP-ANY-HART-POS",
        obligation: "OB-CLINT-MSIP-ANY-HART",
        evidence: Evidence::Keeps(msip_any_hart),
    },
    ContractCheck {
        id: "CHK-CLINT-MSIP-ANY-HART-NEG",
        obligation: "OB-CLINT-MSIP-ANY-HART",
        evidence: Evidence::Refuses(msip_any_hart, Wrong::OnlyTheFirst),
    },
    ContractCheck {
        id: "CHK-CLINT-MSIP-RESET-POS",
        obligation: "OB-CLINT-MSIP-RESET",
        evidence: Evidence::Keeps(msip_reset),
    },
    ContractCheck {
        id: "CHK-CLINT-MSIP-RESET-NEG",
        obligation: "OB-CLINT-MSIP-RESET",
        evidence: Evidence::Refuses(msip_reset, Wrong::KeepsMsip),
    },
    ContractCheck {
        id: "CHK-CLINT-MTIME-POS",
        obligation: "OB-CLINT-MTIME",
        evidence: Evidence::Keeps(mtime),
    },
    ContractCheck {
        id: "CHK-CLINT-MTIME-NEG",
        obligation: "OB-CLINT-MTIME",
        evidence: Evidence::Refuses(mtime, Wrong::ReadOnlyTime),
    },
    ContractCheck {
        id: "CHK-CLINT-MTIME-RESET-POS",
        obligation: "OB-CLINT-MTIME-RESET",
        evidence: Evidence::Keeps(mtime_reset),
    },
    ContractCheck {
        id: "CHK-CLINT-MTIME-RESET-NEG",
        obligation: "OB-CLINT-MTIME-RESET",
        evidence: Evidence::Refuses(mtime_reset, Wrong::KeepsTime),
    },
    ContractCheck {
        id: "CHK-CLINT-MTIME-WRAP-POS",
        obligation: "OB-CLINT-MTIME-WRAP",
        evidence: Evidence::Keeps(mtime_wrap),
    },
    ContractCheck {
        id: "CHK-CLINT-MTIME-WRAP-NEG",
        obligation: "OB-CLINT-MTIME-WRAP",
        evidence: Evidence::Refuses(mtime_wrap, Wrong::StopsAtTheEnd),
    },
    ContractCheck {
        id: "CHK-CLINT-MTIME-TICK-POS",
        obligation: "OB-CLINT-MTIME-TICK",
        evidence: Evidence::Keeps(mtime_tick),
    },
    ContractCheck {
        id: "CHK-CLINT-MTIME-TICK-NEG",
        obligation: "OB-CLINT-MTIME-TICK",
        evidence: Evidence::Refuses(mtime_tick, Wrong::TicksOnAccess),
    },
    ContractCheck {
        id: "CHK-CLINT-MTIMECMP-POS",
        obligation: "OB-CLINT-MTIMECMP",
        evidence: Evidence::Keeps(mtimecmp),
    },
    ContractCheck {
        id: "CHK-CLINT-MTIMECMP-NEG",
        obligation: "OB-CLINT-MTIMECMP",
        evidence: Evidence::Refuses(mtimecmp, Wrong::OneCompare),
    },
    ContractCheck {
        id: "CHK-CLINT-MTIMECMP-RESET-POS",
        obligation: "OB-CLINT-MTIMECMP-RESET",
        evidence: Evidence::Keeps(mtimecmp_reset),
    },
    ContractCheck {
        id: "CHK-CLINT-MTIMECMP-RESET-NEG",
        obligation: "OB-CLINT-MTIMECMP-RESET",
        evidence: Evidence::Refuses(mtimecmp_reset, Wrong::ResetsCompare),
    },
    ContractCheck {
        id: "CHK-CLINT-TIMER-PENDING-POS",
        obligation: "OB-CLINT-TIMER-PENDING",
        evidence: Evidence::Keeps(timer_pending),
    },
    ContractCheck {
        id: "CHK-CLINT-TIMER-PENDING-NEG",
        obligation: "OB-CLINT-TIMER-PENDING",
        evidence: Evidence::Refuses(timer_pending, Wrong::SignedComparison),
    },
    ContractCheck {
        id: "CHK-CLINT-MTIP-DELAY-POS",
        obligation: "OB-CLINT-MTIP-DELAY",
        evidence: Evidence::Keeps(mtip_delay),
    },
    ContractCheck {
        id: "CHK-CLINT-MTIP-DELAY-NEG",
        obligation: "OB-CLINT-MTIP-DELAY",
        evidence: Evidence::Refuses(mtip_delay, Wrong::LateLevel),
    },
    ContractCheck {
        id: "CHK-CLINT-ACCESS-64-POS",
        obligation: "OB-CLINT-ACCESS-64",
        evidence: Evidence::Keeps(access_64),
    },
    ContractCheck {
        id: "CHK-CLINT-ACCESS-64-NEG",
        obligation: "OB-CLINT-ACCESS-64",
        evidence: Evidence::Refuses(access_64, Wrong::StoresOneHalf),
    },
    ContractCheck {
        id: "CHK-CLINT-ACCESS-32-POS",
        obligation: "OB-CLINT-ACCESS-32",
        evidence: Evidence::Keeps(access_32),
    },
    ContractCheck {
        id: "CHK-CLINT-ACCESS-32-NEG",
        obligation: "OB-CLINT-ACCESS-32",
        evidence: Evidence::Refuses(access_32, Wrong::ClearsTheOtherHalf),
    },
    ContractCheck {
        id: "CHK-CLINT-ACCESS-OTHER-POS",
        obligation: "OB-CLINT-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-CLINT-ACCESS-OTHER-NEG",
        obligation: "OB-CLINT-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::AnswersBytes),
    },
    ContractCheck {
        id: "CHK-CLINT-RESERVED-POS",
        obligation: "OB-CLINT-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-CLINT-RESERVED-NEG",
        obligation: "OB-CLINT-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::OnesInTheGaps),
    },
];

impl Port {
    /// Hold a load to one answer.
    fn reads(
        &mut self,
        offset: u64,
        width: AccessWidth,
        wanted: Result<u64, Failure>,
        why: &str,
    ) -> Result<(), String> {
        let answer = self.load(offset, width);
        held(answer == wanted, || {
            format!("{why}: {width:?} at {offset:#x} is {answer:x?}, not {wanted:x?}")
        })
    }

    fn writes(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), String> {
        self.store(offset, width, data)
            .map_err(|failure| format!("{width:?} at {offset:#x} is refused: {failure:?}"))
    }

    fn timers(&self, wanted: &[bool], why: &str) -> Result<(), String> {
        let levels: Vec<_> = (0..wanted.len())
            .map(|hart| self.timer_pending(hart))
            .collect();
        held(levels == wanted, || {
            format!("{why}: MTIP is {levels:?}, not {wanted:?}")
        })
    }

    fn softwares(&self, wanted: &[bool], why: &str) -> Result<(), String> {
        let levels: Vec<_> = (0..wanted.len())
            .map(|hart| self.software_pending(hart))
            .collect();
        held(levels == wanted, || {
            format!("{why}: MSIP is {levels:?}, not {wanted:?}")
        })
    }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(5, wrong);
    port.tick(7);
    port.reads(0xBFF8, D, Ok(7), "mtime")?;
    for hart in 0..5 {
        port.writes(0x4000 + 8 * hart, D, 0x100 + hart)?;
        port.writes(4 * hart, W, 1)?;
    }
    for hart in 0..5 {
        port.reads(0x4000 + 8 * hart, D, Ok(0x100 + hart), "mtimecmp")?;
        port.reads(4 * hart, W, Ok(1), "msip")?;
    }
    port.softwares(&[true; 5], "each msip is its hart's")
}

/// The choice: the board says how many.
fn harts(wrong: Option<Wrong>) -> Result<(), String> {
    for count in [1, 5] {
        let mut port = Port::new(count, wrong);
        let last = count as u64 - 1;
        port.writes(4 * last, W, 1)?;
        port.reads(4 * last, W, Ok(1), "the last hart has an msip")?;
        port.writes(4 * last + 4, W, 1)?;
        port.reads(4 * last + 4, W, Ok(0), "there is no hart after it")?;
    }
    Ok(())
}

fn msip(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(1, wrong);
    for (data, kept) in [(0xFFFF_FFFF, 1), (0xFFFF_FFFE, 0), (1, 1), (0, 0)] {
        port.writes(0, W, data)?;
        port.reads(0, W, Ok(kept), "bit 0 alone is kept")?;
    }
    Ok(())
}

fn msip_pending(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(2, wrong);
    port.softwares(&[false, false], "none is asked for")?;
    port.writes(4, W, 1)?;
    port.softwares(&[false, true], "hart 1 is asked")?;
    port.tick(1000);
    port.softwares(&[false, true], "until msip is written")?;
    port.writes(4, W, 0)?;
    port.softwares(&[false, false], "it is over")
}

/// The block does not know which hart writes, so any one reaches every msip.
fn msip_any_hart(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(3, wrong);
    for hart in 0..3 {
        port.writes(4 * hart, W, 1)?;
    }
    port.softwares(&[true; 3], "one writer, three harts")
}

fn msip_reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(2, wrong);
    port.writes(0, W, 1)?;
    port.writes(4, W, 1)?;
    port.reset();
    port.softwares(&[false, false], "after a reset")?;
    port.reads(4, W, Ok(0), "msip after a reset")
}

fn mtime(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(1, wrong);
    port.tick(3);
    port.reads(MTIME, D, Ok(3), "three ticks")?;
    port.writes(MTIME, D, 0x1_0000_0000)?;
    port.reads(MTIME, D, Ok(0x1_0000_0000), "mtime can be written")?;
    port.tick(2);
    port.reads(MTIME, D, Ok(0x1_0000_0002), "and counts on from there")?;
    let halves = [
        (MTIME, 0x7654_3210),
        (MTIME + 4, 0x0123_4567),
        (MTIME, 0x89AB_CDEF),
    ];
    for (half, value) in halves {
        port.writes(half, W, value)?;
        port.reads(half, W, Ok(value), "each half can be read and written")?;
    }
    port.reads(
        MTIME,
        D,
        Ok(0x0123_4567_89AB_CDEF),
        "and leaves the other alone",
    )
}

fn mtime_reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(1, wrong);
    port.tick(1234);
    port.reset();
    port.reads(MTIME, D, Ok(0), "after a reset")
}

fn mtime_wrap(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(1, wrong);
    port.writes(MTIME, D, u64::MAX - 1)?;
    port.tick(1);
    port.reads(MTIME, D, Ok(u64::MAX), "the last value")?;
    port.tick(1);
    port.reads(MTIME, D, Ok(0), "the first again")?;
    port.writes(MTIME, D, u64::MAX)?;
    port.tick(5);
    port.reads(MTIME, D, Ok(4), "several ticks at once")
}

/// The choice: a tick is what the board says it is, and nothing else moves the counter.
fn mtime_tick(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(1, wrong);
    for _ in 0..10 {
        port.reads(MTIME, D, Ok(0), "no tick has passed")?;
        port.writes(MTIMECMP, D, 9)?;
    }
    for ticks in 1..=10 {
        port.tick(1);
        port.reads(MTIME, D, Ok(ticks), "one for each tick")?;
    }
    port.tick(90);
    port.reads(MTIME, D, Ok(100), "ninety more")
}

fn mtimecmp(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(2, wrong);
    let values = [0x0123_4567_89AB_CDEF, 0xFEDC_BA98_7654_3210];
    port.writes(MTIMECMP, D, values[0])?;
    port.writes(MTIMECMP + 8, D, values[1])?;
    port.reads(MTIMECMP, D, Ok(values[0]), "hart 0's")?;
    port.reads(MTIMECMP + 8, D, Ok(values[1]), "hart 1's")
}

/// The choice: it holds 0 when power is applied.
fn mtimecmp_reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(1, wrong);
    port.reads(MTIMECMP, D, Ok(0), "when power is applied")?;
    port.timers(&[true], "so the interrupt is pending at once")?;
    port.writes(MTIMECMP, D, 77)?;
    port.reset();
    port.reads(MTIMECMP, D, Ok(77), "a reset leaves it")
}

fn timer_pending(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(2, wrong);
    port.writes(MTIMECMP, D, 10)?;
    port.writes(MTIMECMP + 8, D, 12)?;
    port.tick(9);
    port.timers(&[false, false], "at 9")?;
    port.tick(1);
    port.timers(&[true, false], "at 10, equal is enough")?;
    port.tick(2);
    port.timers(&[true, true], "at 12")?;
    port.writes(MTIMECMP, D, 1 << 63)?;
    port.timers(
        &[false, true],
        "a later time ends it, and the numbers are unsigned",
    )?;
    port.writes(MTIME, D, 1 << 63)?;
    port.timers(&[true, true], "a write of mtime counts as well")
}

/// The choice: at once.
fn mtip_delay(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(1, wrong);
    port.writes(MTIMECMP, D, 5)?;
    port.timers(&[false], "ended by the write")?;
    port.tick(5);
    port.timers(&[true], "raised by the tick")?;
    port.writes(MTIMECMP, D, 6)?;
    port.timers(&[false], "ended by the write again")
}

fn access_64(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(1, wrong);
    for offset in [MTIMECMP, MTIME] {
        for value in [u64::MAX, 0, 0x8000_0001_8000_0001] {
            port.writes(offset, D, value)?;
            port.reads(offset, D, Ok(value), "both halves at once")?;
        }
    }
    Ok(())
}

fn access_32(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(1, wrong);
    port.writes(MTIMECMP, D, 0x1111_1111_2222_2222)?;
    port.writes(MTIMECMP + 4, W, 0xAAAA_AAAA)?;
    port.reads(
        MTIMECMP,
        D,
        Ok(0xAAAA_AAAA_2222_2222),
        "the high half alone",
    )?;
    port.writes(MTIMECMP, W, 0xFFFF_FFFF_BBBB_BBBB)?;
    port.reads(MTIMECMP, D, Ok(0xAAAA_AAAA_BBBB_BBBB), "the low half alone")?;
    port.reads(MTIMECMP, W, Ok(0xBBBB_BBBB), "a read of the low half")?;
    port.reads(MTIMECMP + 4, W, Ok(0xAAAA_AAAA), "a read of the high half")
}

/// The choice: 32 bits at `mtime` reach a half, and the others are refused and change nothing.
fn access_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(1, wrong);
    port.writes(MTIME, D, 0x1111_1111_2222_2222)?;
    port.writes(MTIME + 4, W, 3)?;
    port.reads(MTIME, D, Ok(0x3_2222_2222), "the high half of mtime")?;
    port.reads(MTIME + 4, W, Ok(3), "and its read")?;
    port.writes(MTIMECMP, D, 0x0102_0304_0506_0708)?;
    port.writes(MSIP, W, 1)?;
    let refused = [
        (MSIP, D, Failure::AccessFault),
        (MSIP, H, Failure::AccessFault),
        (MSIP, B, Failure::AccessFault),
        (MSIP + 2, W, Failure::Misaligned),
        (MTIMECMP, H, Failure::AccessFault),
        (MTIMECMP + 1, B, Failure::AccessFault),
        (MTIMECMP + 4, D, Failure::Misaligned),
        (MTIME, B, Failure::AccessFault),
        (MTIME + 2, H, Failure::AccessFault),
        (MTIME + 1, W, Failure::Misaligned),
    ];
    for (offset, width, failure) in refused {
        port.reads(offset, width, Err(failure), "refused")?;
        let answer = port.store(offset, width, 0);
        held(answer == Err(failure), || {
            format!("a store of {width:?} at {offset:#x} is {answer:?}")
        })?;
    }
    port.reads(MTIME, D, Ok(0x3_2222_2222), "mtime is as it was")?;
    port.reads(MTIMECMP, D, Ok(0x0102_0304_0506_0708), "mtimecmp too")?;
    port.reads(MSIP, W, Ok(1), "and msip")
}

/// The choice: it reads 0, ignores writes, and is counted.
fn reserved(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(5, wrong);
    let before = port.part.clone();
    for offset in [0x14, 0x3FFC, 0x4028, 0xBFF4, 0xC000, 0xFFFC] {
        port.writes(offset, W, 0xFFFF_FFFF)?;
        port.reads(offset, W, Ok(0), "a reserved offset")?;
    }
    let noted = port.part.off_map();
    held(noted == 12, || format!("12 accesses, {noted} noted"))?;
    port.part.off_map = 0;
    held(port.part == before, || {
        "a reserved offset changed the block".to_owned()
    })
}

#[test]
fn every_declared_check_holds() {
    run(CHECKS);
}

/// The registry is the contract's list: every declared check, under its own obligation, and no other.
#[test]
fn the_registry_is_what_the_contract_declares() {
    let contract =
        include_str!("../../../../profiles/sifive-clint-lab-v0/contract-obligations.sexp");
    assert_eq!(declared(contract), realized(CHECKS));
    assert_eq!(CHECKS.len(), 36);
}
