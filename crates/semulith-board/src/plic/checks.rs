//! The interrupt controller's contract checks, realized (`P7-COMPUTER.2`).
//!
//! [`crate::contract`] says what a check is, and [`wrong`] has the blocks that each break one of the
//! contract's 30 obligations.
//!
//! Thirteen obligations record what the specification leaves open. Their examinations hold the model to
//! its own choice, which is not a fact about the standard: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use AccessWidth::{B, D, H, W};

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-PLIC-MAP-POS",
        obligation: "OB-PLIC-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-PLIC-MAP-NEG",
        obligation: "OB-PLIC-MAP",
        evidence: Evidence::Refuses(map, Wrong::ContextsTogether),
    },
    ContractCheck {
        id: "CHK-PLIC-SOURCES-POS",
        obligation: "OB-PLIC-SOURCES",
        evidence: Evidence::Keeps(sources),
    },
    ContractCheck {
        id: "CHK-PLIC-SOURCES-NEG",
        obligation: "OB-PLIC-SOURCES",
        evidence: Evidence::Refuses(sources, Wrong::OneMoreSource),
    },
    ContractCheck {
        id: "CHK-PLIC-CONTEXTS-POS",
        obligation: "OB-PLIC-CONTEXTS",
        evidence: Evidence::Keeps(contexts),
    },
    ContractCheck {
        id: "CHK-PLIC-CONTEXTS-NEG",
        obligation: "OB-PLIC-CONTEXTS",
        evidence: Evidence::Refuses(contexts, Wrong::OneMoreContext),
    },
    ContractCheck {
        id: "CHK-PLIC-SOURCE-0-POS",
        obligation: "OB-PLIC-SOURCE-0",
        evidence: Evidence::Keeps(source_0),
    },
    ContractCheck {
        id: "CHK-PLIC-SOURCE-0-NEG",
        obligation: "OB-PLIC-SOURCE-0",
        evidence: Evidence::Refuses(source_0, Wrong::EnablesSource0),
    },
    ContractCheck {
        id: "CHK-PLIC-ACCESS-32-POS",
        obligation: "OB-PLIC-ACCESS-32",
        evidence: Evidence::Keeps(access_32),
    },
    ContractCheck {
        id: "CHK-PLIC-ACCESS-32-NEG",
        obligation: "OB-PLIC-ACCESS-32",
        evidence: Evidence::Refuses(access_32, Wrong::StoresHalfAWord),
    },
    ContractCheck {
        id: "CHK-PLIC-ACCESS-OTHER-POS",
        obligation: "OB-PLIC-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-PLIC-ACCESS-OTHER-NEG",
        obligation: "OB-PLIC-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::AnswersBytes),
    },
    ContractCheck {
        id: "CHK-PLIC-RESERVED-POS",
        obligation: "OB-PLIC-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-PLIC-RESERVED-NEG",
        obligation: "OB-PLIC-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::OnesInTheGaps),
    },
    ContractCheck {
        id: "CHK-PLIC-PRIORITY-POS",
        obligation: "OB-PLIC-PRIORITY",
        evidence: Evidence::Keeps(priority),
    },
    ContractCheck {
        id: "CHK-PLIC-PRIORITY-NEG",
        obligation: "OB-PLIC-PRIORITY",
        evidence: Evidence::Refuses(priority, Wrong::SmallerFirst),
    },
    ContractCheck {
        id: "CHK-PLIC-PRIORITY-BITS-POS",
        obligation: "OB-PLIC-PRIORITY-BITS",
        evidence: Evidence::Keeps(priority_bits),
    },
    ContractCheck {
        id: "CHK-PLIC-PRIORITY-BITS-NEG",
        obligation: "OB-PLIC-PRIORITY-BITS",
        evidence: Evidence::Refuses(priority_bits, Wrong::PriorityKeepsEveryBit),
    },
    ContractCheck {
        id: "CHK-PLIC-PRIORITY-TIE-POS",
        obligation: "OB-PLIC-PRIORITY-TIE",
        evidence: Evidence::Keeps(priority_tie),
    },
    ContractCheck {
        id: "CHK-PLIC-PRIORITY-TIE-NEG",
        obligation: "OB-PLIC-PRIORITY-TIE",
        evidence: Evidence::Refuses(priority_tie, Wrong::LastOfEquals),
    },
    ContractCheck {
        id: "CHK-PLIC-REQUEST-LEVEL-POS",
        obligation: "OB-PLIC-REQUEST-LEVEL",
        evidence: Evidence::Keeps(request_level),
    },
    ContractCheck {
        id: "CHK-PLIC-REQUEST-LEVEL-NEG",
        obligation: "OB-PLIC-REQUEST-LEVEL",
        evidence: Evidence::Refuses(request_level, Wrong::AsksAfterTheClaim),
    },
    ContractCheck {
        id: "CHK-PLIC-REQUEST-STAYS-POS",
        obligation: "OB-PLIC-REQUEST-STAYS",
        evidence: Evidence::Keeps(request_stays),
    },
    ContractCheck {
        id: "CHK-PLIC-REQUEST-STAYS-NEG",
        obligation: "OB-PLIC-REQUEST-STAYS",
        evidence: Evidence::Refuses(request_stays, Wrong::TakesTheRequestBack),
    },
    ContractCheck {
        id: "CHK-PLIC-REQUEST-AGAIN-POS",
        obligation: "OB-PLIC-REQUEST-AGAIN",
        evidence: Evidence::Keeps(request_again),
    },
    ContractCheck {
        id: "CHK-PLIC-REQUEST-AGAIN-NEG",
        obligation: "OB-PLIC-REQUEST-AGAIN",
        evidence: Evidence::Refuses(request_again, Wrong::WaitsForAnEdge),
    },
    ContractCheck {
        id: "CHK-PLIC-REQUEST-EDGE-POS",
        obligation: "OB-PLIC-REQUEST-EDGE",
        evidence: Evidence::Keeps(request_edge),
    },
    ContractCheck {
        id: "CHK-PLIC-REQUEST-EDGE-NEG",
        obligation: "OB-PLIC-REQUEST-EDGE",
        evidence: Evidence::Refuses(request_edge, Wrong::CountsEdges),
    },
    ContractCheck {
        id: "CHK-PLIC-PENDING-POS",
        obligation: "OB-PLIC-PENDING",
        evidence: Evidence::Keeps(pending),
    },
    ContractCheck {
        id: "CHK-PLIC-PENDING-NEG",
        obligation: "OB-PLIC-PENDING",
        evidence: Evidence::Refuses(pending, Wrong::ClaimLeavesPending),
    },
    ContractCheck {
        id: "CHK-PLIC-PENDING-WRITE-POS",
        obligation: "OB-PLIC-PENDING-WRITE",
        evidence: Evidence::Keeps(pending_write),
    },
    ContractCheck {
        id: "CHK-PLIC-PENDING-WRITE-NEG",
        obligation: "OB-PLIC-PENDING-WRITE",
        evidence: Evidence::Refuses(pending_write, Wrong::WritablePending),
    },
    ContractCheck {
        id: "CHK-PLIC-ENABLE-POS",
        obligation: "OB-PLIC-ENABLE",
        evidence: Evidence::Keeps(enable_bits),
    },
    ContractCheck {
        id: "CHK-PLIC-ENABLE-NEG",
        obligation: "OB-PLIC-ENABLE",
        evidence: Evidence::Refuses(enable_bits, Wrong::ServesTheDisabled),
    },
    ContractCheck {
        id: "CHK-PLIC-ENABLE-FIXED-POS",
        obligation: "OB-PLIC-ENABLE-FIXED",
        evidence: Evidence::Keeps(enable_fixed),
    },
    ContractCheck {
        id: "CHK-PLIC-ENABLE-FIXED-NEG",
        obligation: "OB-PLIC-ENABLE-FIXED",
        evidence: Evidence::Refuses(enable_fixed, Wrong::HardwiredEnable),
    },
    ContractCheck {
        id: "CHK-PLIC-THRESHOLD-POS",
        obligation: "OB-PLIC-THRESHOLD",
        evidence: Evidence::Keeps(threshold_masks),
    },
    ContractCheck {
        id: "CHK-PLIC-THRESHOLD-NEG",
        obligation: "OB-PLIC-THRESHOLD",
        evidence: Evidence::Refuses(threshold_masks, Wrong::EqualIsEnough),
    },
    ContractCheck {
        id: "CHK-PLIC-THRESHOLD-BITS-POS",
        obligation: "OB-PLIC-THRESHOLD-BITS",
        evidence: Evidence::Keeps(threshold_bits),
    },
    ContractCheck {
        id: "CHK-PLIC-THRESHOLD-BITS-NEG",
        obligation: "OB-PLIC-THRESHOLD-BITS",
        evidence: Evidence::Refuses(threshold_bits, Wrong::ThresholdKeepsEveryBit),
    },
    ContractCheck {
        id: "CHK-PLIC-NOTIFY-POS",
        obligation: "OB-PLIC-NOTIFY",
        evidence: Evidence::Keeps(notify),
    },
    ContractCheck {
        id: "CHK-PLIC-NOTIFY-NEG",
        obligation: "OB-PLIC-NOTIFY",
        evidence: Evidence::Refuses(notify, Wrong::ClaimSilencesTheRest),
    },
    ContractCheck {
        id: "CHK-PLIC-NOTIFY-ALL-POS",
        obligation: "OB-PLIC-NOTIFY-ALL",
        evidence: Evidence::Keeps(notify_all),
    },
    ContractCheck {
        id: "CHK-PLIC-NOTIFY-ALL-NEG",
        obligation: "OB-PLIC-NOTIFY-ALL",
        evidence: Evidence::Refuses(notify_all, Wrong::NotifiesOne),
    },
    ContractCheck {
        id: "CHK-PLIC-NOTIFY-DELAY-POS",
        obligation: "OB-PLIC-NOTIFY-DELAY",
        evidence: Evidence::Keeps(notify_delay),
    },
    ContractCheck {
        id: "CHK-PLIC-NOTIFY-DELAY-NEG",
        obligation: "OB-PLIC-NOTIFY-DELAY",
        evidence: Evidence::Refuses(notify_delay, Wrong::LateNotification),
    },
    ContractCheck {
        id: "CHK-PLIC-CLAIM-POS",
        obligation: "OB-PLIC-CLAIM",
        evidence: Evidence::Keeps(claim_order),
    },
    ContractCheck {
        id: "CHK-PLIC-CLAIM-NEG",
        obligation: "OB-PLIC-CLAIM",
        evidence: Evidence::Refuses(claim_order, Wrong::ClaimsTheLowest),
    },
    ContractCheck {
        id: "CHK-PLIC-CLAIM-THRESHOLD-POS",
        obligation: "OB-PLIC-CLAIM-THRESHOLD",
        evidence: Evidence::Keeps(claim_threshold),
    },
    ContractCheck {
        id: "CHK-PLIC-CLAIM-THRESHOLD-NEG",
        obligation: "OB-PLIC-CLAIM-THRESHOLD",
        evidence: Evidence::Refuses(claim_threshold, Wrong::ThresholdMasksClaims),
    },
    ContractCheck {
        id: "CHK-PLIC-CLAIM-PRIORITY-0-POS",
        obligation: "OB-PLIC-CLAIM-PRIORITY-0",
        evidence: Evidence::Keeps(claim_priority_0),
    },
    ContractCheck {
        id: "CHK-PLIC-CLAIM-PRIORITY-0-NEG",
        obligation: "OB-PLIC-CLAIM-PRIORITY-0",
        evidence: Evidence::Refuses(claim_priority_0, Wrong::ClaimsPriority0),
    },
    ContractCheck {
        id: "CHK-PLIC-COMPLETE-POS",
        obligation: "OB-PLIC-COMPLETE",
        evidence: Evidence::Keeps(complete),
    },
    ContractCheck {
        id: "CHK-PLIC-COMPLETE-NEG",
        obligation: "OB-PLIC-COMPLETE",
        evidence: Evidence::Refuses(complete, Wrong::NeverCompletes),
    },
    ContractCheck {
        id: "CHK-PLIC-COMPLETE-IGNORED-POS",
        obligation: "OB-PLIC-COMPLETE-IGNORED",
        evidence: Evidence::Keeps(complete_ignored),
    },
    ContractCheck {
        id: "CHK-PLIC-COMPLETE-IGNORED-NEG",
        obligation: "OB-PLIC-COMPLETE-IGNORED",
        evidence: Evidence::Refuses(complete_ignored, Wrong::CompletesTheDisabled),
    },
    ContractCheck {
        id: "CHK-PLIC-COMPLETE-UNCLAIMED-POS",
        obligation: "OB-PLIC-COMPLETE-UNCLAIMED",
        evidence: Evidence::Keeps(complete_unclaimed),
    },
    ContractCheck {
        id: "CHK-PLIC-COMPLETE-UNCLAIMED-NEG",
        obligation: "OB-PLIC-COMPLETE-UNCLAIMED",
        evidence: Evidence::Refuses(complete_unclaimed, Wrong::CompletionTakesTheRequest),
    },
    ContractCheck {
        id: "CHK-PLIC-RESET-POS",
        obligation: "OB-PLIC-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-PLIC-RESET-NEG",
        obligation: "OB-PLIC-RESET",
        evidence: Evidence::Refuses(reset, Wrong::ResetKeepsEnables),
    },
];

const SMALL: Shape = Shape {
    sources: 40,
    contexts: 2,
    priority_bits: 3,
};
const NOTHING: u64 = 0;

fn enable(context: u64) -> u64 {
    ENABLE + ENABLE_STRIDE * context
}

fn threshold(context: u64) -> u64 {
    THRESHOLD + CONTEXT_STRIDE * context
}

fn claim(context: u64) -> u64 {
    threshold(context) + CLAIM
}

impl Port {
    /// A block whose context 0 is given each of these sources, with its priority.
    fn with(wrong: Option<Wrong>, sources: &[(u64, u64)]) -> Result<Self, String> {
        let mut port = Self::new(SMALL, wrong);
        let mut enabled = [0; 2];
        for (source, priority) in sources {
            port.writes(4 * source, *priority)?;
            enabled[*source as usize / 32] |= 1 << (source % 32);
        }
        port.writes(enable(0), enabled[0])?;
        port.writes(enable(0) + 4, enabled[1])?;
        Ok(port)
    }

    /// Hold a load of 32 bits to one answer.
    fn reads(&mut self, offset: u64, wanted: u64, why: &str) -> Result<(), String> {
        let answer = self.load(offset, W);
        held(answer == Ok(wanted), || {
            format!("{why}: {offset:#x} is {answer:x?}, not {wanted:#x}")
        })
    }

    fn writes(&mut self, offset: u64, data: u64) -> Result<(), String> {
        self.store(offset, W, data)
            .map_err(|failure| format!("a store at {offset:#x} is refused: {failure:?}"))
    }

    /// Hold the notifications of contexts 0 and 1 to these levels.
    fn notified(&self, wanted: [bool; 2], why: &str) -> Result<(), String> {
        let levels = [self.notifies(0), self.notifies(1)];
        held(levels == wanted, || {
            format!("{why}: the contexts are notified {levels:?}, not {wanted:?}")
        })
    }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(
        Shape {
            sources: 1023,
            contexts: 3,
            priority_bits: 32,
        },
        wrong,
    );
    let mut places = vec![(0x4, 101), (0xFFC, 102)];
    for context in 0..3 {
        places.push((0x2000 + 0x80 * context, 0x10 + 2 * context));
        places.push((0x207C + 0x80 * context, 0x8000_0000 + context));
        places.push((0x20_0000 + 0x1000 * context, 0x7000 + context));
    }
    for (offset, data) in &places {
        port.writes(*offset, *data)?;
    }
    for (offset, data) in places {
        port.reads(offset, data, "each register has its own place")?;
    }
    port.writes(0x20_2000, 0)?;
    port.drive(1023, true);
    port.reads(0x107C, 0x8000_0000, "source 1023 is the last pending bit")?;
    port.reads(0x20_2004, 1023, "and context 2 claims it")
}

/// The choice: the board says how many.
fn sources(wrong: Option<Wrong>) -> Result<(), String> {
    for count in [1, 31, 32, 1023] {
        let mut port = Port::new(
            Shape {
                sources: count,
                ..SMALL
            },
            wrong,
        );
        let last = count as u64;
        port.writes(4 * last, 5)?;
        port.reads(4 * last, 5, "the last source has a priority")?;
        let word = enable(0) + 4 * (last / 32);
        port.writes(word, u32::MAX.into())?;
        let mut there = u64::from(u32::MAX >> (31 - last % 32));
        if last < 32 {
            there &= !1;
        }
        port.reads(word, there, "there is no source after it")?;
    }
    Ok(())
}

/// The choice: the board says how many.
fn contexts(wrong: Option<Wrong>) -> Result<(), String> {
    for count in [1, 2, 9] {
        let shape = Shape {
            contexts: count,
            ..SMALL
        };
        let mut port = Port::new(shape, wrong);
        let after = count as u64;
        for register in [enable, threshold] {
            port.writes(register(after - 1), 6)?;
            port.reads(register(after - 1), 6, "the last context has it")?;
            port.writes(register(after), 6)?;
            port.reads(register(after), 0, "there is no context after it")?;
        }
    }
    Ok(())
}

fn source_0(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(SMALL, wrong);
    port.writes(0, 7)?;
    port.reads(0, 0, "the word of its priority")?;
    port.writes(PENDING, 1)?;
    port.reads(PENDING, 0, "its pending bit")?;
    for context in 0..2 {
        port.writes(enable(context), 0xFFFF_FFFF)?;
        port.reads(enable(context), 0xFFFF_FFFE, "its enable bit")?;
        port.reads(claim(context), NOTHING, "a claim with nothing pending")?;
    }
    Ok(())
}

fn access_32(wrong: Option<Wrong>) -> Result<(), String> {
    let shape = Shape {
        priority_bits: 32,
        ..SMALL
    };
    let mut port = Port::new(shape, wrong);
    for offset in [4, 40, enable(1), threshold(1)] {
        for value in [0xFFFF_FFFE, 0, 0x8001_8002] {
            port.writes(offset, value)?;
            port.reads(offset, value, "every bit at once")?;
        }
    }
    Ok(())
}

/// The choice: they are refused and change nothing.
fn access_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with(wrong, &[(3, 2)])?;
    port.drive(3, true);
    let before = port.part.clone();
    let refused = [
        (12, B, Failure::AccessFault),
        (12, H, Failure::AccessFault),
        (16, D, Failure::AccessFault),
        (13, W, Failure::Misaligned),
        (PENDING, D, Failure::AccessFault),
        (enable(0) + 2, H, Failure::AccessFault),
        (enable(0) + 4, D, Failure::Misaligned),
        (claim(0), B, Failure::AccessFault),
        (claim(0), D, Failure::Misaligned),
        (threshold(0), D, Failure::AccessFault),
    ];
    for (offset, width, failure) in refused {
        let load = port.load(offset, width);
        let store = port.store(offset, width, 0);
        held((load, store) == (Err(failure), Err(failure)), || {
            format!("{width:?} at {offset:#x}: a load is {load:x?}, a store {store:?}")
        })?;
    }
    held(port.part == before, || {
        "a refused access changed the block".to_owned()
    })
}

/// The choice: it reads 0, ignores writes, and is counted.
fn reserved(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with(wrong, &[(3, 2)])?;
    let before = port.part.clone();
    let places = [
        0,
        4 * 41,
        0xFFC,
        PENDING + 8,
        0x1FFC,
        enable(0) + 8,
        enable(2),
        0x1F_FFFC,
        threshold(0) + 8,
        threshold(1) + 0xFFC,
        threshold(2),
        claim(2),
        0x3FF_FFFC,
    ];
    for offset in places {
        port.writes(offset, 0xFFFF_FFFF)?;
        port.reads(offset, 0, "a reserved offset")?;
    }
    let noted = port.part.off_map();
    held(noted == 26, || format!("26 accesses, {noted} noted"))?;
    port.part.off_map = 0;
    held(port.part == before, || {
        "a reserved offset changed the block".to_owned()
    })
}

fn priority(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with(wrong, &[(2, 1), (4, 7), (6, 0), (8, 3)])?;
    port.drive(6, true);
    port.notified([false; 2], "priority 0 never interrupts")?;
    for source in [2, 8, 4] {
        port.drive(source, true);
        port.notified([true, false], "1 is enough")?;
    }
    for source in [4, 8, 2] {
        port.reads(claim(0), source, "the greatest number first")?;
    }
    port.notified([false; 2], "source 6 is left")
}

/// The choice: the low bits that the board says, the same for every source.
fn priority_bits(wrong: Option<Wrong>) -> Result<(), String> {
    for bits in [0, 1, 3, 32] {
        let shape = Shape {
            priority_bits: bits,
            ..SMALL
        };
        let mut port = Port::new(shape, wrong);
        let kept = (1_u64 << bits) - 1;
        for source in [1, 40] {
            for value in [0xFFFF_FFFF, 0x5555_5555, 0xAAAA_AAAA] {
                port.writes(4 * source, value)?;
                port.reads(4 * source, value & kept, "the low bits are kept")?;
            }
        }
    }
    Ok(())
}

fn priority_tie(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with(wrong, &[(5, 3), (9, 3), (33, 3), (40, 3)])?;
    for source in [40, 9, 33, 5] {
        port.drive(source, true);
    }
    for source in [5, 9, 33, 40] {
        port.reads(claim(0), source, "the lowest number first")?;
    }
    Ok(())
}

fn request_level(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with(wrong, &[(3, 1)])?;
    port.drive(3, true);
    port.reads(PENDING, 8, "the first level is a request")?;
    port.reads(claim(0), 3, "which is claimed")?;
    port.reads(PENDING, 0, "the level that is still on makes no other")?;
    port.drive(3, false);
    port.drive(3, true);
    port.reads(PENDING, 0, "nor does the next, before the completion")?;
    port.reads(claim(0), NOTHING, "so there is nothing to claim")
}

fn request_stays(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with(wrong, &[(3, 1)])?;
    port.drive(3, true);
    port.drive(3, false);
    port.reads(PENDING, 8, "the line is off again")?;
    port.notified([true, false], "the context still hears of it")?;
    port.reads(claim(0), 3, "and gets it")
}

fn request_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with(wrong, &[(3, 1)])?;
    port.drive(3, true);
    for _ in 0..3 {
        port.reads(claim(0), 3, "a request")?;
        port.writes(claim(0), 3)?;
        port.reads(PENDING, 8, "the line is still on after the completion")?;
    }
    port.reads(claim(0), 3, "the last one")?;
    port.drive(3, false);
    port.writes(claim(0), 3)?;
    port.reads(PENDING, 0, "the line is off")
}

/// The choice: every source is level-sensitive, so an edge before the completion leaves no trace.
fn request_edge(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with(wrong, &[(3, 1)])?;
    port.drive(3, true);
    port.reads(claim(0), 3, "the first request")?;
    for asserted in [false, true, false, true, false] {
        port.drive(3, asserted);
    }
    port.writes(claim(0), 3)?;
    port.reads(PENDING, 0, "two edges came and went")
}

fn pending(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with(wrong, &[(1, 1), (31, 1), (32, 1), (40, 1)])?;
    for source in [1, 31, 32, 40] {
        port.drive(source, true);
        port.drive(source, true);
    }
    port.drive(7, true);
    port.reads(PENDING, 0x8000_0082, "sources 1, 7 and 31")?;
    port.reads(PENDING + 4, 0x101, "sources 32 and 40")?;
    port.reads(claim(0), 1, "a claim")?;
    port.reads(PENDING, 0x8000_0080, "clears one bit")?;
    for source in [31, 32, 40, NOTHING] {
        port.reads(claim(0), source, "each is claimed once")?;
    }
    port.reads(PENDING, 0x80, "source 7 is enabled nowhere, and stays")
}

/// The choice: nothing, and it is counted.
fn pending_write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with(wrong, &[(3, 1), (5, 1)])?;
    port.drive(3, true);
    for data in [0, 0xFFFF_FFFF, 0x20] {
        port.writes(PENDING, data)?;
        port.reads(PENDING, 8, "a store sets and clears nothing")?;
    }
    let noted = port.part.off_map();
    held(noted == 3, || format!("3 stores, {noted} noted"))
}

fn enable_bits(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with(wrong, &[(3, 1), (5, 2)])?;
    port.reads(enable(0), 0x28, "the bits can be read")?;
    port.writes(enable(0), 0x8)?;
    port.drive(5, true);
    port.notified([false; 2], "source 5 is enabled for neither")?;
    port.reads(claim(0), NOTHING, "nor claimed")?;
    port.writes(enable(1), 0x20)?;
    port.notified([false, true], "now it is, for context 1")?;
    port.reads(claim(0), NOTHING, "context 0 does not get it")?;
    port.writes(enable(1), 0)?;
    port.notified([false; 2], "and no more")?;
    port.reads(PENDING, 0x20, "it stays pending")?;
    port.writes(enable(0), 0x28)?;
    port.reads(claim(0), 5, "until a context that has it claims")
}

/// The choice: every enable bit of a source that exists can be written.
fn enable_fixed(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(SMALL, wrong);
    for context in 0..2 {
        for value in [0, 0xFFFF_FFFE, 0x5555_5554, 0xAAAA_AAAA, 0] {
            port.writes(enable(context), value)?;
            port.reads(enable(context), value, "each bit is as it was written")?;
        }
    }
    Ok(())
}

fn threshold_masks(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with(wrong, &[(3, 4)])?;
    port.drive(3, true);
    for (level, notified) in [(0, true), (3, true), (4, false), (5, false), (7, false)] {
        port.writes(threshold(0), level)?;
        let why = format!("priority 4 and threshold {level}");
        port.notified([notified, false], &why)?;
    }
    Ok(())
}

/// The choice: the low bits that the board says, as many as a priority has.
fn threshold_bits(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(SMALL, wrong);
    for context in 0..2 {
        for value in [0xFFFF_FFFF, 0x5555_5555, 0xAAAA_AAAA] {
            port.writes(threshold(context), value)?;
            port.reads(threshold(context), value & 7, "three bits are kept")?;
        }
    }
    Ok(())
}

fn notify(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with(wrong, &[(3, 2), (5, 1)])?;
    port.notified([false; 2], "nothing is pending")?;
    port.drive(3, true);
    port.drive(5, true);
    port.notified([true, false], "two are")?;
    port.reads(claim(0), 3, "the first is claimed")?;
    port.notified([true, false], "the second still waits")?;
    port.reads(claim(0), 5, "it is claimed too")?;
    port.notified([false; 2], "none is left")
}

fn notify_all(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with(wrong, &[(3, 2)])?;
    port.writes(enable(1), 8)?;
    port.drive(3, true);
    port.notified([true; 2], "both have it")?;
    port.reads(claim(1), 3, "the first claim takes it")?;
    port.notified([false; 2], "so neither is notified any more")?;
    port.reads(claim(0), NOTHING, "and the later one gets nothing")
}

/// The choice: at once.
fn notify_delay(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with(wrong, &[(3, 2)])?;
    port.drive(3, true);
    port.notified([true, false], "with the line")?;
    port.writes(threshold(0), 2)?;
    port.notified([false; 2], "with the threshold")?;
    port.writes(threshold(0), 1)?;
    port.notified([true, false], "with the threshold again")?;
    port.reads(claim(0), 3, "a claim")?;
    port.notified([false; 2], "with the claim")
}

fn claim_order(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with(wrong, &[(3, 1), (5, 6), (33, 7), (40, 6)])?;
    port.reads(claim(0), NOTHING, "nothing is pending")?;
    for source in [3, 5, 33, 40] {
        port.drive(source, true);
    }
    for source in [33, 5, 40, 3, NOTHING] {
        port.reads(claim(0), source, "the highest priority first")?;
    }
    port.reads(PENDING, 0, "each claim cleared its bit")
}

fn claim_threshold(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with(wrong, &[(3, 1), (5, 6)])?;
    port.writes(threshold(0), 7)?;
    port.drive(3, true);
    port.drive(5, true);
    port.notified([false; 2], "the greatest threshold masks all")?;
    for source in [5, 3, NOTHING] {
        port.reads(claim(0), source, "a program that asks gets them")?;
    }
    Ok(())
}

/// The choice: it does not.
fn claim_priority_0(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with(wrong, &[(3, 0)])?;
    port.drive(3, true);
    port.reads(claim(0), NOTHING, "its priority is 0")?;
    port.reads(PENDING, 8, "it stays pending")?;
    port.writes(12, 1)?;
    port.reads(claim(0), 3, "now it is 1")
}

fn complete(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with(wrong, &[(3, 1)])?;
    port.drive(3, true);
    port.reads(claim(0), 3, "a request")?;
    port.drive(3, false);
    port.writes(claim(0), 3)?;
    port.reads(PENDING, 0, "a completion is no request")?;
    port.drive(3, true);
    port.reads(claim(0), 3, "but the next one can come")
}

fn complete_ignored(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with(wrong, &[(3, 1), (5, 1)])?;
    port.drive(3, true);
    port.reads(claim(0), 3, "a request")?;
    for number in [NOTHING, 5, 41, 1023, 0xFFFF_FFFF] {
        port.writes(claim(0), number)?;
        port.reads(PENDING, 0, "not the number of source 3")?;
    }
    port.writes(claim(1), 3)?;
    port.reads(PENDING, 0, "context 1 does not have source 3")?;
    port.writes(enable(0), 0x20)?;
    port.writes(claim(0), 3)?;
    port.writes(enable(0), 0x28)?;
    port.reads(PENDING, 0, "context 0 did not have it at that moment")?;
    port.writes(claim(0), 3)?;
    port.reads(PENDING, 8, "now it does")
}

/// The choice: nothing for a source of which no claim is open. Who claimed it does not matter.
fn complete_unclaimed(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with(wrong, &[(3, 1), (5, 2)])?;
    port.writes(enable(1), 8)?;
    port.drive(3, true);
    port.writes(claim(0), 3)?;
    port.reads(PENDING, 8, "its request still waits")?;
    port.drive(5, true);
    port.reads(claim(0), 5, "context 0 claims one")?;
    port.reads(claim(0), 3, "and another")?;
    port.writes(claim(0), 5)?;
    port.reads(PENDING, 0x20, "the first can be completed first")?;
    port.writes(claim(1), 3)?;
    port.reads(PENDING, 0x28, "and another context can complete")
}

/// The choice: everything is 0. The lines are the devices', and stay.
fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with(wrong, &[(3, 1), (5, 2)])?;
    port.writes(threshold(1), 5)?;
    port.drive(3, true);
    port.drive(5, true);
    port.reads(claim(0), 5, "a claim is open")?;
    port.drive(3, false);
    port.reset();
    for offset in [12, 20, enable(0), enable(1), threshold(0), threshold(1)] {
        port.reads(offset, 0, "after a reset")?;
    }
    port.reads(
        PENDING,
        0x20,
        "the line of source 5 is on, and nothing is claimed",
    )?;
    port.notified([false; 2], "but no context hears of it")
}

#[test]
fn every_declared_check_holds() {
    run(CHECKS);
}

/// The registry is the contract's list: every declared check, under its own obligation, and no other.
#[test]
fn the_registry_is_what_the_contract_declares() {
    let contract = include_str!("../../../../profiles/riscv-plic-lab-v0/contract-obligations.sexp");
    assert_eq!(declared(contract), realized(CHECKS));
    assert_eq!(CHECKS.len(), 60);
}
