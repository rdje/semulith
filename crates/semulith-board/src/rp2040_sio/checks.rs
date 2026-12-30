//! The contract checks of the block that both processors share, realized (`MCU-RP2040.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::rp2040_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the blocks that each break one of the contract's obligations.
//!
//! Where the data sheet leaves a point open, the examination holds the model to its own choice, which is not a
//! fact about the chip: the first line of each says so.
use super::divider::{QUOTIENT, REMAINDER};
use super::interpolator::{
    ACCUM0, ACCUM1, ADD0, ADD1, BASE0, BASE1, BASE2, BOTH, CTRL0, CTRL1, PEEK, POP,
};
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::rp2040_bus::tests::Fault;
use semulith_core::env::AccessWidth::W;

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-SIO-MAP-POS",
        obligation: "OB-SIO-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-SIO-MAP-NEG",
        obligation: "OB-SIO-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-SIO-NARROW-WRITE-POS",
        obligation: "OB-SIO-NARROW-WRITE",
        evidence: Evidence::Keeps(narrow_write),
    },
    ContractCheck {
        id: "CHK-SIO-NARROW-WRITE-NEG",
        obligation: "OB-SIO-NARROW-WRITE",
        evidence: Evidence::Refuses(narrow_write, Wrong::Bus(Fault::NarrowWritesItsBytes)),
    },
    ContractCheck {
        id: "CHK-SIO-NARROW-READ-POS",
        obligation: "OB-SIO-NARROW-READ",
        evidence: Evidence::Keeps(narrow_read),
    },
    ContractCheck {
        id: "CHK-SIO-NARROW-READ-NEG",
        obligation: "OB-SIO-NARROW-READ",
        evidence: Evidence::Refuses(narrow_read, Wrong::Bus(Fault::NarrowReadsTheLowest)),
    },
    ContractCheck {
        id: "CHK-SIO-ACCESS-OTHER-POS",
        obligation: "OB-SIO-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-SIO-ACCESS-OTHER-NEG",
        obligation: "OB-SIO-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-SIO-RESERVED-POS",
        obligation: "OB-SIO-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-SIO-RESERVED-NEG",
        obligation: "OB-SIO-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-SIO-RESERVED-BITS-POS",
        obligation: "OB-SIO-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-SIO-RESERVED-BITS-NEG",
        obligation: "OB-SIO-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-SIO-READ-ONLY-POS",
        obligation: "OB-SIO-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-SIO-READ-ONLY-NEG",
        obligation: "OB-SIO-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-SIO-WRITE-ONLY-POS",
        obligation: "OB-SIO-WRITE-ONLY",
        evidence: Evidence::Keeps(write_only),
    },
    ContractCheck {
        id: "CHK-SIO-WRITE-ONLY-NEG",
        obligation: "OB-SIO-WRITE-ONLY",
        evidence: Evidence::Refuses(write_only, Wrong::SetsReadBack),
    },
    ContractCheck {
        id: "CHK-SIO-CPUID-POS",
        obligation: "OB-SIO-CPUID",
        evidence: Evidence::Keeps(cpuid),
    },
    ContractCheck {
        id: "CHK-SIO-CPUID-NEG",
        obligation: "OB-SIO-CPUID",
        evidence: Evidence::Refuses(cpuid, Wrong::ProcessorsExchanged),
    },
    ContractCheck {
        id: "CHK-SIO-PINS-POS",
        obligation: "OB-SIO-PINS",
        evidence: Evidence::Keeps(pins),
    },
    ContractCheck {
        id: "CHK-SIO-PINS-NEG",
        obligation: "OB-SIO-PINS",
        evidence: Evidence::Refuses(pins, Wrong::InputReadsTheOutput),
    },
    ContractCheck {
        id: "CHK-SIO-OUT-POS",
        obligation: "OB-SIO-OUT",
        evidence: Evidence::Keeps(out),
    },
    ContractCheck {
        id: "CHK-SIO-OUT-NEG",
        obligation: "OB-SIO-OUT",
        evidence: Evidence::Refuses(out, Wrong::OutReadsThePin),
    },
    ContractCheck {
        id: "CHK-SIO-CHANGE-POS",
        obligation: "OB-SIO-CHANGE",
        evidence: Evidence::Keeps(change),
    },
    ContractCheck {
        id: "CHK-SIO-CHANGE-NEG",
        obligation: "OB-SIO-CHANGE",
        evidence: Evidence::Refuses(change, Wrong::SetAndClearExchanged),
    },
    ContractCheck {
        id: "CHK-SIO-SAME-CYCLE-POS",
        obligation: "OB-SIO-SAME-CYCLE",
        evidence: Evidence::Keeps(same_cycle),
    },
    ContractCheck {
        id: "CHK-SIO-SAME-CYCLE-NEG",
        obligation: "OB-SIO-SAME-CYCLE",
        evidence: Evidence::Refuses(same_cycle, Wrong::TheFirstWins),
    },
    ContractCheck {
        id: "CHK-SIO-LOCK-POS",
        obligation: "OB-SIO-LOCK",
        evidence: Evidence::Keeps(lock),
    },
    ContractCheck {
        id: "CHK-SIO-LOCK-NEG",
        obligation: "OB-SIO-LOCK",
        evidence: Evidence::Refuses(lock, Wrong::LockIsNeverTaken),
    },
    ContractCheck {
        id: "CHK-SIO-LOCK-VALUE-POS",
        obligation: "OB-SIO-LOCK-VALUE",
        evidence: Evidence::Keeps(lock_value),
    },
    ContractCheck {
        id: "CHK-SIO-LOCK-VALUE-NEG",
        obligation: "OB-SIO-LOCK-VALUE",
        evidence: Evidence::Refuses(lock_value, Wrong::LockGivesOne),
    },
    ContractCheck {
        id: "CHK-SIO-LOCK-RELEASE-POS",
        obligation: "OB-SIO-LOCK-RELEASE",
        evidence: Evidence::Keeps(lock_release),
    },
    ContractCheck {
        id: "CHK-SIO-LOCK-RELEASE-NEG",
        obligation: "OB-SIO-LOCK-RELEASE",
        evidence: Evidence::Refuses(lock_release, Wrong::OnlyTheOwnerReleases),
    },
    ContractCheck {
        id: "CHK-SIO-LOCK-STATE-POS",
        obligation: "OB-SIO-LOCK-STATE",
        evidence: Evidence::Keeps(lock_state),
    },
    ContractCheck {
        id: "CHK-SIO-LOCK-STATE-NEG",
        obligation: "OB-SIO-LOCK-STATE",
        evidence: Evidence::Refuses(lock_state, Wrong::StateReadsFree),
    },
    ContractCheck {
        id: "CHK-SIO-FIFO-POS",
        obligation: "OB-SIO-FIFO",
        evidence: Evidence::Keeps(fifo),
    },
    ContractCheck {
        id: "CHK-SIO-FIFO-NEG",
        obligation: "OB-SIO-FIFO",
        evidence: Evidence::Refuses(fifo, Wrong::FifoIsAStack),
    },
    ContractCheck {
        id: "CHK-SIO-FIFO-WAY-POS",
        obligation: "OB-SIO-FIFO-WAY",
        evidence: Evidence::Keeps(fifo_way),
    },
    ContractCheck {
        id: "CHK-SIO-FIFO-WAY-NEG",
        obligation: "OB-SIO-FIFO-WAY",
        evidence: Evidence::Refuses(fifo_way, Wrong::ReadsItsOwnWords),
    },
    ContractCheck {
        id: "CHK-SIO-FIFO-DELAY-POS",
        obligation: "OB-SIO-FIFO-DELAY",
        evidence: Evidence::Keeps(fifo_delay),
    },
    ContractCheck {
        id: "CHK-SIO-FIFO-DELAY-NEG",
        obligation: "OB-SIO-FIFO-DELAY",
        evidence: Evidence::Refuses(fifo_delay, Wrong::ArrivesLater),
    },
    ContractCheck {
        id: "CHK-SIO-FIFO-FULL-POS",
        obligation: "OB-SIO-FIFO-FULL",
        evidence: Evidence::Keeps(fifo_full),
    },
    ContractCheck {
        id: "CHK-SIO-FIFO-FULL-NEG",
        obligation: "OB-SIO-FIFO-FULL",
        evidence: Evidence::Refuses(fifo_full, Wrong::FullOverwrites),
    },
    ContractCheck {
        id: "CHK-SIO-FIFO-EMPTY-POS",
        obligation: "OB-SIO-FIFO-EMPTY",
        evidence: Evidence::Keeps(fifo_empty),
    },
    ContractCheck {
        id: "CHK-SIO-FIFO-EMPTY-NEG",
        obligation: "OB-SIO-FIFO-EMPTY",
        evidence: Evidence::Refuses(fifo_empty, Wrong::EmptyUnnoticed),
    },
    ContractCheck {
        id: "CHK-SIO-FIFO-EMPTY-DATA-POS",
        obligation: "OB-SIO-FIFO-EMPTY-DATA",
        evidence: Evidence::Keeps(fifo_empty_data),
    },
    ContractCheck {
        id: "CHK-SIO-FIFO-EMPTY-DATA-NEG",
        obligation: "OB-SIO-FIFO-EMPTY-DATA",
        evidence: Evidence::Refuses(fifo_empty_data, Wrong::EmptyRepeatsTheLast),
    },
    ContractCheck {
        id: "CHK-SIO-FIFO-STATE-POS",
        obligation: "OB-SIO-FIFO-STATE",
        evidence: Evidence::Keeps(fifo_state),
    },
    ContractCheck {
        id: "CHK-SIO-FIFO-STATE-NEG",
        obligation: "OB-SIO-FIFO-STATE",
        evidence: Evidence::Refuses(fifo_state, Wrong::ReadyMeansEmpty),
    },
    ContractCheck {
        id: "CHK-SIO-FIFO-CLEAR-POS",
        obligation: "OB-SIO-FIFO-CLEAR",
        evidence: Evidence::Keeps(fifo_clear),
    },
    ContractCheck {
        id: "CHK-SIO-FIFO-CLEAR-NEG",
        obligation: "OB-SIO-FIFO-CLEAR",
        evidence: Evidence::Refuses(fifo_clear, Wrong::FlagsStay),
    },
    ContractCheck {
        id: "CHK-SIO-FIFO-CLEAR-ZERO-POS",
        obligation: "OB-SIO-FIFO-CLEAR-ZERO",
        evidence: Evidence::Keeps(fifo_clear_zero),
    },
    ContractCheck {
        id: "CHK-SIO-FIFO-CLEAR-ZERO-NEG",
        obligation: "OB-SIO-FIFO-CLEAR-ZERO",
        evidence: Evidence::Refuses(fifo_clear_zero, Wrong::AnyWriteClears),
    },
    ContractCheck {
        id: "CHK-SIO-FIFO-LINE-POS",
        obligation: "OB-SIO-FIFO-LINE",
        evidence: Evidence::Keeps(fifo_line),
    },
    ContractCheck {
        id: "CHK-SIO-FIFO-LINE-NEG",
        obligation: "OB-SIO-FIFO-LINE",
        evidence: Evidence::Refuses(fifo_line, Wrong::FlagsRaiseNoLine),
    },
    ContractCheck {
        id: "CHK-SIO-DIVIDE-POS",
        obligation: "OB-SIO-DIVIDE",
        evidence: Evidence::Keeps(divide),
    },
    ContractCheck {
        id: "CHK-SIO-DIVIDE-NEG",
        obligation: "OB-SIO-DIVIDE",
        evidence: Evidence::Refuses(divide, Wrong::FloorsTheQuotient),
    },
    ContractCheck {
        id: "CHK-SIO-DIVIDE-OPERANDS-POS",
        obligation: "OB-SIO-DIVIDE-OPERANDS",
        evidence: Evidence::Keeps(divide_operands),
    },
    ContractCheck {
        id: "CHK-SIO-DIVIDE-OPERANDS-NEG",
        obligation: "OB-SIO-DIVIDE-OPERANDS",
        evidence: Evidence::Refuses(divide_operands, Wrong::TwoDividends),
    },
    ContractCheck {
        id: "CHK-SIO-DIVIDE-TIME-POS",
        obligation: "OB-SIO-DIVIDE-TIME",
        evidence: Evidence::Keeps(divide_time),
    },
    ContractCheck {
        id: "CHK-SIO-DIVIDE-TIME-NEG",
        obligation: "OB-SIO-DIVIDE-TIME",
        evidence: Evidence::Refuses(divide_time, Wrong::ReadyAtOnce),
    },
    ContractCheck {
        id: "CHK-SIO-DIVIDE-EARLY-POS",
        obligation: "OB-SIO-DIVIDE-EARLY",
        evidence: Evidence::Keeps(divide_early),
    },
    ContractCheck {
        id: "CHK-SIO-DIVIDE-EARLY-NEG",
        obligation: "OB-SIO-DIVIDE-EARLY",
        evidence: Evidence::Refuses(divide_early, Wrong::EarlyReadsZero),
    },
    ContractCheck {
        id: "CHK-SIO-DIVIDE-AGAIN-POS",
        obligation: "OB-SIO-DIVIDE-AGAIN",
        evidence: Evidence::Keeps(divide_again),
    },
    ContractCheck {
        id: "CHK-SIO-DIVIDE-AGAIN-NEG",
        obligation: "OB-SIO-DIVIDE-AGAIN",
        evidence: Evidence::Refuses(divide_again, Wrong::GoesOnWithTheOld),
    },
    ContractCheck {
        id: "CHK-SIO-DIVIDE-ZERO-POS",
        obligation: "OB-SIO-DIVIDE-ZERO",
        evidence: Evidence::Keeps(divide_zero),
    },
    ContractCheck {
        id: "CHK-SIO-DIVIDE-ZERO-NEG",
        obligation: "OB-SIO-DIVIDE-ZERO",
        evidence: Evidence::Refuses(divide_zero, Wrong::ZeroGivesZero),
    },
    ContractCheck {
        id: "CHK-SIO-DIVIDE-OVERFLOW-POS",
        obligation: "OB-SIO-DIVIDE-OVERFLOW",
        evidence: Evidence::Keeps(divide_overflow),
    },
    ContractCheck {
        id: "CHK-SIO-DIVIDE-OVERFLOW-NEG",
        obligation: "OB-SIO-DIVIDE-OVERFLOW",
        evidence: Evidence::Refuses(divide_overflow, Wrong::OverflowGivesTheLargest),
    },
    ContractCheck {
        id: "CHK-SIO-DIVIDE-RESULT-POS",
        obligation: "OB-SIO-DIVIDE-RESULT",
        evidence: Evidence::Keeps(divide_result),
    },
    ContractCheck {
        id: "CHK-SIO-DIVIDE-RESULT-NEG",
        obligation: "OB-SIO-DIVIDE-RESULT",
        evidence: Evidence::Refuses(divide_result, Wrong::ResultCannotBeWritten),
    },
    ContractCheck {
        id: "CHK-SIO-DIVIDE-CANCEL-POS",
        obligation: "OB-SIO-DIVIDE-CANCEL",
        evidence: Evidence::Keeps(divide_cancel),
    },
    ContractCheck {
        id: "CHK-SIO-DIVIDE-CANCEL-NEG",
        obligation: "OB-SIO-DIVIDE-CANCEL",
        evidence: Evidence::Refuses(divide_cancel, Wrong::CancelClears),
    },
    ContractCheck {
        id: "CHK-SIO-DIVIDE-DIRTY-POS",
        obligation: "OB-SIO-DIVIDE-DIRTY",
        evidence: Evidence::Keeps(divide_dirty),
    },
    ContractCheck {
        id: "CHK-SIO-DIVIDE-DIRTY-NEG",
        obligation: "OB-SIO-DIVIDE-DIRTY",
        evidence: Evidence::Refuses(divide_dirty, Wrong::ReadingTheRemainderCleans),
    },
    ContractCheck {
        id: "CHK-SIO-LANES-POS",
        obligation: "OB-SIO-LANES",
        evidence: Evidence::Keeps(lanes),
    },
    ContractCheck {
        id: "CHK-SIO-LANES-NEG",
        obligation: "OB-SIO-LANES",
        evidence: Evidence::Refuses(lanes, Wrong::MaskEndsEarly),
    },
    ContractCheck {
        id: "CHK-SIO-LANE-ORDER-POS",
        obligation: "OB-SIO-LANE-ORDER",
        evidence: Evidence::Keeps(lane_order),
    },
    ContractCheck {
        id: "CHK-SIO-LANE-ORDER-NEG",
        obligation: "OB-SIO-LANE-ORDER",
        evidence: Evidence::Refuses(lane_order, Wrong::WrapsTheMask),
    },
    ContractCheck {
        id: "CHK-SIO-RESULTS-POS",
        obligation: "OB-SIO-RESULTS",
        evidence: Evidence::Keeps(results),
    },
    ContractCheck {
        id: "CHK-SIO-RESULTS-NEG",
        obligation: "OB-SIO-RESULTS",
        evidence: Evidence::Refuses(results, Wrong::FullLeavesOutLaneOne),
    },
    ContractCheck {
        id: "CHK-SIO-POP-POS",
        obligation: "OB-SIO-POP",
        evidence: Evidence::Keeps(pop),
    },
    ContractCheck {
        id: "CHK-SIO-POP-NEG",
        obligation: "OB-SIO-POP",
        evidence: Evidence::Refuses(pop, Wrong::PopWritesOneLane),
    },
    ContractCheck {
        id: "CHK-SIO-CROSS-INPUT-POS",
        obligation: "OB-SIO-CROSS-INPUT",
        evidence: Evidence::Keeps(cross_input),
    },
    ContractCheck {
        id: "CHK-SIO-CROSS-INPUT-NEG",
        obligation: "OB-SIO-CROSS-INPUT",
        evidence: Evidence::Refuses(cross_input, Wrong::CrossInputIgnored),
    },
    ContractCheck {
        id: "CHK-SIO-CROSS-RESULT-POS",
        obligation: "OB-SIO-CROSS-RESULT",
        evidence: Evidence::Keeps(cross_result),
    },
    ContractCheck {
        id: "CHK-SIO-CROSS-RESULT-NEG",
        obligation: "OB-SIO-CROSS-RESULT",
        evidence: Evidence::Refuses(cross_result, Wrong::CrossResultIgnored),
    },
    ContractCheck {
        id: "CHK-SIO-RAW-POS",
        obligation: "OB-SIO-RAW",
        evidence: Evidence::Keeps(raw),
    },
    ContractCheck {
        id: "CHK-SIO-RAW-NEG",
        obligation: "OB-SIO-RAW",
        evidence: Evidence::Refuses(raw, Wrong::RawCountsInTheFull),
    },
    ContractCheck {
        id: "CHK-SIO-FORCE-POS",
        obligation: "OB-SIO-FORCE",
        evidence: Evidence::Keeps(force),
    },
    ContractCheck {
        id: "CHK-SIO-FORCE-NEG",
        obligation: "OB-SIO-FORCE",
        evidence: Evidence::Refuses(force, Wrong::ForceReachesTheAccumulator),
    },
    ContractCheck {
        id: "CHK-SIO-FORCE-FULL-POS",
        obligation: "OB-SIO-FORCE-FULL",
        evidence: Evidence::Keeps(force_full),
    },
    ContractCheck {
        id: "CHK-SIO-FORCE-FULL-NEG",
        obligation: "OB-SIO-FORCE-FULL",
        evidence: Evidence::Refuses(force_full, Wrong::ForceShowsInTheFull),
    },
    ContractCheck {
        id: "CHK-SIO-ADD-POS",
        obligation: "OB-SIO-ADD",
        evidence: Evidence::Keeps(add),
    },
    ContractCheck {
        id: "CHK-SIO-ADD-NEG",
        obligation: "OB-SIO-ADD",
        evidence: Evidence::Refuses(add, Wrong::AddReplaces),
    },
    ContractCheck {
        id: "CHK-SIO-ADD-SIGN-POS",
        obligation: "OB-SIO-ADD-SIGN",
        evidence: Evidence::Keeps(add_sign),
    },
    ContractCheck {
        id: "CHK-SIO-ADD-SIGN-NEG",
        obligation: "OB-SIO-ADD-SIGN",
        evidence: Evidence::Refuses(add_sign, Wrong::AddsWithASign),
    },
    ContractCheck {
        id: "CHK-SIO-LANE-VALUE-POS",
        obligation: "OB-SIO-LANE-VALUE",
        evidence: Evidence::Keeps(lane_value),
    },
    ContractCheck {
        id: "CHK-SIO-LANE-VALUE-NEG",
        obligation: "OB-SIO-LANE-VALUE",
        evidence: Evidence::Refuses(lane_value, Wrong::LaneValueHas24Bits),
    },
    ContractCheck {
        id: "CHK-SIO-BOTH-BASES-POS",
        obligation: "OB-SIO-BOTH-BASES",
        evidence: Evidence::Keeps(both_bases),
    },
    ContractCheck {
        id: "CHK-SIO-BOTH-BASES-NEG",
        obligation: "OB-SIO-BOTH-BASES",
        evidence: Evidence::Refuses(both_bases, Wrong::HalvesNeverExtend),
    },
    ContractCheck {
        id: "CHK-SIO-BLEND-POS",
        obligation: "OB-SIO-BLEND",
        evidence: Evidence::Keeps(blend),
    },
    ContractCheck {
        id: "CHK-SIO-BLEND-NEG",
        obligation: "OB-SIO-BLEND",
        evidence: Evidence::Refuses(blend, Wrong::BlendOf255),
    },
    ContractCheck {
        id: "CHK-SIO-BLEND-SIGN-POS",
        obligation: "OB-SIO-BLEND-SIGN",
        evidence: Evidence::Keeps(blend_sign),
    },
    ContractCheck {
        id: "CHK-SIO-BLEND-SIGN-NEG",
        obligation: "OB-SIO-BLEND-SIGN",
        evidence: Evidence::Refuses(blend_sign, Wrong::BlendIsAlwaysSigned),
    },
    ContractCheck {
        id: "CHK-SIO-BLEND-BASES-POS",
        obligation: "OB-SIO-BLEND-BASES",
        evidence: Evidence::Keeps(blend_bases),
    },
    ContractCheck {
        id: "CHK-SIO-BLEND-BASES-NEG",
        obligation: "OB-SIO-BLEND-BASES",
        evidence: Evidence::Refuses(blend_bases, Wrong::EachLaneDecides),
    },
    ContractCheck {
        id: "CHK-SIO-CLAMP-POS",
        obligation: "OB-SIO-CLAMP",
        evidence: Evidence::Keeps(clamp),
    },
    ContractCheck {
        id: "CHK-SIO-CLAMP-NEG",
        obligation: "OB-SIO-CLAMP",
        evidence: Evidence::Refuses(clamp, Wrong::ClampAddsTheBase),
    },
    ContractCheck {
        id: "CHK-SIO-CLAMP-SIGN-POS",
        obligation: "OB-SIO-CLAMP-SIGN",
        evidence: Evidence::Keeps(clamp_sign),
    },
    ContractCheck {
        id: "CHK-SIO-CLAMP-SIGN-NEG",
        obligation: "OB-SIO-CLAMP-SIGN",
        evidence: Evidence::Refuses(clamp_sign, Wrong::ClampIsAlwaysUnsigned),
    },
    ContractCheck {
        id: "CHK-SIO-CLAMP-ORDER-POS",
        obligation: "OB-SIO-CLAMP-ORDER",
        evidence: Evidence::Keeps(clamp_order),
    },
    ContractCheck {
        id: "CHK-SIO-CLAMP-ORDER-NEG",
        obligation: "OB-SIO-CLAMP-ORDER",
        evidence: Evidence::Refuses(clamp_order, Wrong::LowerLimitFirst),
    },
    ContractCheck {
        id: "CHK-SIO-OVERFLOW-POS",
        obligation: "OB-SIO-OVERFLOW",
        evidence: Evidence::Keeps(overflow),
    },
    ContractCheck {
        id: "CHK-SIO-OVERFLOW-NEG",
        obligation: "OB-SIO-OVERFLOW",
        evidence: Evidence::Refuses(overflow, Wrong::OverflowSeesTheMask),
    },
    ContractCheck {
        id: "CHK-SIO-OVERFLOW-CROSS-POS",
        obligation: "OB-SIO-OVERFLOW-CROSS",
        evidence: Evidence::Keeps(overflow_cross),
    },
    ContractCheck {
        id: "CHK-SIO-OVERFLOW-CROSS-NEG",
        obligation: "OB-SIO-OVERFLOW-CROSS",
        evidence: Evidence::Refuses(overflow_cross, Wrong::OverflowIgnoresTheCrossing),
    },
    ContractCheck {
        id: "CHK-SIO-OWN-POS",
        obligation: "OB-SIO-OWN",
        evidence: Evidence::Keeps(own),
    },
    ContractCheck {
        id: "CHK-SIO-OWN-NEG",
        obligation: "OB-SIO-OWN",
        evidence: Evidence::Refuses(own, Wrong::OneDividerForBoth),
    },
    ContractCheck {
        id: "CHK-SIO-RESET-POS",
        obligation: "OB-SIO-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-SIO-RESET-NEG",
        obligation: "OB-SIO-RESET",
        evidence: Evidence::Refuses(reset, Wrong::StartsLocked),
    },
];

const CSR: u64 = DIV + 0x18;
const SIGNED: u32 = 1 << 15;
const CROSS_INPUT: u32 = 1 << 16;
const CROSS_RESULT: u32 = 1 << 17;
const ADD_RAW: u32 = 1 << 18;
const BLEND: u32 = 1 << 21;
const CLAMP: u32 = 1 << 22;

/// The control word of a lane that shifts, and lets the bits `first` to `last` pass.
pub(super) const fn lane(shift: u32, first: u32, last: u32) -> u32 {
    last << 10 | first << 5 | shift
}
pub(super) const WHOLE: u32 = lane(0, 0, 31);

impl Port {
    /// Hold a read by one processor to one answer.
    fn finds(
        &mut self,
        processor: usize,
        offset: u64,
        wanted: u32,
        why: &str,
    ) -> Result<(), String> {
        let answer = self.block.ask(processor, offset, W);
        held(answer == Ok(wanted.into()), || {
            format!(
                "{why}: processor {processor} reads {answer:x?} at {offset:#x}, not {wanted:#x}"
            )
        })
    }

    fn tells(&mut self, processor: usize, offset: u64, data: u32) -> Result<(), String> {
        let answer = self.block.tell(processor, offset, W, data.into());
        answer.map_err(|failure| format!("a store at {offset:#x} is refused: {failure:?}"))
    }

    /// Give both lanes of an interpolator what they need.
    fn lanes(
        &mut self,
        at: u64,
        ctrl: [u32; 2],
        accumulators: [u32; 2],
        bases: [u32; 3],
    ) -> Result<(), String> {
        for (register, data) in [
            (CTRL0, ctrl[0]),
            (CTRL1, ctrl[1]),
            (ACCUM0, accumulators[0]),
            (ACCUM1, accumulators[1]),
            (BASE0, bases[0]),
            (BASE1, bases[1]),
            (BASE2, bases[2]),
        ] {
            self.writes(at + register, data)?;
        }
        Ok(())
    }

    /// Hold the three results to these, without a change.
    fn results(&mut self, at: u64, wanted: [u32; 3], why: &str) -> Result<(), String> {
        for (register, wanted) in [0, 4, 8].into_iter().zip(wanted) {
            self.reads(at + PEEK + register, wanted, why)?;
        }
        Ok(())
    }

    /// Divide, and wait.
    fn divides(&mut self, operands: u64, dividend: u32, divisor: u32) -> Result<(), String> {
        self.writes(DIV + operands, dividend)?;
        self.writes(DIV + operands + 4, divisor)?;
        self.block.advance(9);
        Ok(())
    }

    fn gives(&mut self, quotient: u32, remainder: u32, why: &str) -> Result<(), String> {
        self.reads(DIV + REMAINDER, remainder, why)?;
        self.reads(DIV + QUOTIENT, quotient, why)
    }

    fn line(&self, processor: usize, wanted: bool, why: &str) -> Result<(), String> {
        held(self.block.interrupt(processor) == wanted, || {
            format!("{why}: the line of processor {processor} is {}", !wanted)
        })
    }
}

/// The operands of an unsigned calculation, and those of a signed one.
const PLAIN: u64 = 0;
const WITH_SIGN: u64 = 8;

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
    // By what they do, because two registers that are alike would read back what was written either way.
    port.writes(GPIO_OUT, 0x1234_5678)?;
    port.writes(GPIO_OE, 0x0FED_CBA9)?;
    port.writes(GPIO_HI_OUT, 0x2A)?;
    port.writes(GPIO_HI_OE, 0x15)?;
    let found = port.block.sio.outputs();
    let wanted = [[0x1234_5678, 0x0FED_CBA9], [0x2A, 0x15]];
    held(found == wanted, || format!("the pins are {found:x?}"))?;
    port.divides(PLAIN, 47, 9)?;
    port.gives(5, 2, "47 by 9")?;
    for at in [INTERP0, INTERP1] {
        port.lanes(at, [WHOLE, WHOLE], [1, 20], [300, 4_000, 50_000])?;
        port.results(at, [301, 4_020, 50_021], "three sums")?;
    }
    port.tells(1, FIFO_WR, 7)?;
    port.reads(FIFO_ST, 3, "a word is there")?;
    port.reads(FIFO_RD, 7, "it")?;
    port.reads(SPINLOCK0 + 0x7C, 1 << 31, "the last lock")?;
    port.reads(SPINLOCK_ST, 1 << 31, "it alone is taken")
}

fn write_only(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for at in [GPIO_OUT, GPIO_OE, GPIO_HI_OUT, GPIO_HI_OE] {
        port.writes(at, 0x35)?;
        for kind in [4, 8, 12] {
            port.reads(at + kind, 0, "it can only be written")?;
        }
    }
    port.reads(FIFO_WR, 0, "it takes a word")?;
    port.writes(INTERP0 + BOTH, 0x1_0002)?;
    port.reads(INTERP0 + BOTH, 0, "it takes two bases")
}

fn cpuid(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.finds(0, CPUID, 0, "itself")?;
    port.finds(1, CPUID, 1, "itself")
}

fn pins(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.sio.set_inputs(0x1555_AAAA, 0x19);
    for (at, data) in [
        (GPIO_OUT, u32::MAX),
        (GPIO_OE, 0xFFFF),
        (GPIO_HI_OUT, 0),
        (GPIO_HI_OE, 0xF),
    ] {
        port.writes(at, data)?;
    }
    for processor in 0..2 {
        port.finds(processor, GPIO_IN, 0x1555_AAAA, "the levels at the pins")?;
        port.finds(
            processor,
            GPIO_HI_IN,
            0x19,
            "those at the pins of the flash memory",
        )?;
    }
    Ok(())
}

fn out(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.sio.set_inputs(u32::MAX, u32::MAX);
    for (bank, at) in [(0, GPIO_OUT), (1, GPIO_HI_OUT)] {
        port.writes(at, 0x2A)?;
        port.writes(at + 0x10, 0x0F)?;
        port.reads(at, 0x2A, "what was written, and not the pins")?;
        port.finds(1, at + 0x10, 0x0F, "both processors share it")?;
        let found = port.block.sio.outputs()[bank];
        held(found == [0x2A, 0x0F], || format!("the pins are {found:x?}"))?;
    }
    Ok(())
}

fn change(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for at in [GPIO_OUT, GPIO_OE, GPIO_HI_OUT, GPIO_HI_OE] {
        port.writes(at, 0x13)?;
        port.writes(at + 0x4, 0x0D)?;
        port.reads(at, 0x1F, "three bits are set, and one of them was")?;
        port.writes(at + 0x8, 0x21)?;
        port.reads(at, 0x1E, "two are cleared, and one of them was")?;
        port.writes(at + 0xC, 0x36)?;
        port.reads(at, 0x28, "four are toggled")?;
    }
    Ok(())
}

fn same_cycle(wrong: Option<Wrong>) -> Result<(), String> {
    for before in [0, 1] {
        let mut port = Port::started(wrong);
        port.writes(GPIO_OUT, before)?;
        port.block.advance(1);
        port.tells(0, GPIO_OUT + 0x4, 1)?;
        port.tells(1, GPIO_OUT + 0xC, 1)?;
        port.reads(GPIO_OUT, 0, "set and then toggled")?;
        port.finds(0, SPINLOCK0, 1, "the first one gets the lock")?;
        port.finds(1, SPINLOCK0, 0, "the second one does not")?;
    }
    Ok(())
}

fn lock(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (first, at) in [(0, SPINLOCK0), (1, SPINLOCK0 + 4), (0, SPINLOCK0 + 0x7C)] {
        let answer = port.block.ask(first, at, W);
        held(matches!(answer, Ok(1..)), || {
            format!("a free lock gives {answer:x?}")
        })?;
        port.finds(1 - first, at, 0, "it is taken")?;
        port.finds(first, at, 0, "for the one who has it too")?;
    }
    Ok(())
}

fn lock_value(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for lock in 0..32 {
        port.reads(SPINLOCK0 + 4 * lock, 1 << lock, "its number")?;
    }
    Ok(())
}

fn lock_release(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.finds(1, SPINLOCK0 + 0x18, 0x40, "its neighbour is free")?;
    for (processor, data) in [(0, 0), (1, 0), (0, 1), (1, u32::MAX)] {
        port.finds(0, SPINLOCK0 + 0x14, 0x20, "it is free")?;
        port.tells(processor, SPINLOCK0 + 0x14, data)?;
    }
    port.finds(1, SPINLOCK0 + 0x14, 0x20, "it is free again")?;
    port.finds(1, SPINLOCK0 + 0x18, 0, "its neighbour is not")
}

fn lock_state(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(SPINLOCK_ST, 0, "all are free")?;
    port.finds(0, SPINLOCK0 + 0xC, 8, "the fourth")?;
    port.finds(1, SPINLOCK0 + 0x40, 1 << 16, "the seventeenth")?;
    port.finds(0, SPINLOCK_ST, 0x1_0008, "a bit for each")?;
    port.finds(1, SPINLOCK_ST, 0x1_0008, "and reading them takes none")
}

fn fifo(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for from in 0..2 {
        for word in 1..=8 {
            port.tells(from, FIFO_WR, word * 0x0101_0101)?;
        }
        for word in 1..=8 {
            port.finds(1 - from, FIFO_RD, word * 0x0101_0101, "in their order")?;
        }
    }
    Ok(())
}

fn fifo_way(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.tells(0, FIFO_WR, 0xA0)?;
    port.tells(1, FIFO_WR, 0xB1)?;
    port.finds(0, FIFO_RD, 0xB1, "the word of the other one")?;
    port.finds(1, FIFO_RD, 0xA0, "the word of the other one")
}

/// The choice: at once.
fn fifo_delay(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.tells(0, FIFO_WR, 5)?;
    port.finds(1, FIFO_ST, 3, "in the same cycle")?;
    port.finds(1, FIFO_RD, 5, "in the same cycle")
}

fn fifo_full(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for word in 1..=8 {
        port.tells(0, FIFO_WR, word)?;
    }
    port.finds(0, FIFO_ST, 0, "it is full")?;
    port.tells(0, FIFO_WR, 9)?;
    port.finds(0, FIFO_ST, WOF, "a word too many")?;
    port.finds(1, FIFO_ST, RDY | VLD, "the other one sees nothing of it")?;
    for word in 1..=8 {
        port.finds(1, FIFO_RD, word, "as they were")?;
    }
    port.finds(1, FIFO_ST, RDY, "the ninth is lost")?;
    port.finds(0, FIFO_ST, WOF | RDY, "the flag stays")
}

fn fifo_empty(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.tells(1, FIFO_WR, 3)?;
    port.finds(0, FIFO_RD, 3, "the only word")?;
    port.finds(0, FIFO_ST, RDY, "nothing went wrong")?;
    let _ = port.block.ask(0, FIFO_RD, W);
    port.finds(0, FIFO_ST, ROE | RDY, "a read too many")?;
    port.finds(1, FIFO_ST, RDY, "the other one sees nothing of it")?;
    port.tells(1, FIFO_WR, 4)?;
    port.finds(0, FIFO_RD, 4, "the next word is not lost")?;
    port.finds(0, FIFO_ST, ROE | RDY, "the flag stays")
}

/// The choice: 0.
fn fifo_empty_data(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.finds(0, FIFO_RD, 0, "nothing came yet")?;
    port.tells(1, FIFO_WR, 0x55)?;
    port.finds(0, FIFO_RD, 0x55, "the word")?;
    port.finds(0, FIFO_RD, 0, "nothing is left")
}

fn fifo_state(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.finds(0, FIFO_ST, RDY, "both are empty")?;
    for word in 1..=8 {
        port.tells(0, FIFO_WR, word)?;
        port.finds(1, FIFO_ST, RDY | VLD, "there is a word")?;
        port.finds(0, FIFO_ST, if word < 8 { RDY } else { 0 }, "eight fit")?;
    }
    port.finds(1, FIFO_RD, 1, "the first")?;
    port.finds(0, FIFO_ST, RDY, "there is room again")
}

/// Processor 0 with both flags.
fn with_flags(wrong: Option<Wrong>) -> Result<Port, String> {
    let mut port = Port::started(wrong);
    let _ = port.block.ask(0, FIFO_RD, W);
    for word in 0..9 {
        port.tells(0, FIFO_WR, word)?;
    }
    port.finds(0, FIFO_ST, ROE | WOF, "both flags")?;
    Ok(port)
}

fn fifo_clear(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = with_flags(wrong)?;
    port.tells(1, FIFO_ST, u32::MAX)?;
    port.finds(0, FIFO_ST, ROE | WOF, "they are its own")?;
    port.tells(0, FIFO_ST, u32::MAX)?;
    port.finds(0, FIFO_ST, 0, "cleared, and the mailbox is still full")?;
    port.finds(1, FIFO_RD, 0, "it lost nothing")
}

/// The choice: they stay, each for itself.
fn fifo_clear_zero(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = with_flags(wrong)?;
    port.tells(0, FIFO_ST, 0)?;
    port.finds(0, FIFO_ST, ROE | WOF, "a write of 0")?;
    port.tells(0, FIFO_ST, ROE)?;
    port.finds(0, FIFO_ST, WOF, "a write to one")
}

fn fifo_line(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.line(0, false, "at first")?;
    port.tells(1, FIFO_WR, 1)?;
    port.line(0, true, "a word")?;
    port.line(1, false, "a word for the other one")?;
    port.finds(0, FIFO_RD, 1, "the word")?;
    port.line(0, false, "it was read")?;
    let _ = port.block.ask(0, FIFO_RD, W);
    port.line(0, true, "a read too many")?;
    port.tells(0, FIFO_ST, ROE)?;
    port.line(0, false, "the flag is cleared")?;
    for word in 0..9 {
        port.tells(0, FIFO_WR, word)?;
    }
    port.line(0, true, "a word too many")?;
    port.line(1, true, "eight words")
}

fn divide(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let minus = |number: u32| number.wrapping_neg();
    for (operands, dividend, divisor, quotient, remainder) in [
        (PLAIN, 100, 7, 14, 2),
        (PLAIN, u32::MAX, 10, 429_496_729, 5),
        (PLAIN, 3, u32::MAX, 0, 3),
        (WITH_SIGN, 100, 7, 14, 2),
        (WITH_SIGN, minus(100), 7, minus(14), minus(2)),
        (WITH_SIGN, 100, minus(7), minus(14), 2),
        (WITH_SIGN, minus(100), minus(7), 14, minus(2)),
        (WITH_SIGN, minus(3), 5, 0, minus(3)),
    ] {
        port.divides(operands, dividend, divisor)?;
        port.gives(quotient, remainder, "the quotient goes towards 0")?;
    }
    Ok(())
}

fn divide_operands(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let minus_ten = 10_u32.wrapping_neg();
    port.writes(DIV, 7)?;
    port.writes(DIV + 4, 9)?;
    port.writes(DIV + 8, minus_ten)?;
    port.writes(DIV + 12, 3)?;
    for operands in [PLAIN, WITH_SIGN] {
        port.reads(DIV + operands, minus_ten, "one register with two names")?;
        port.reads(DIV + operands + 4, 3, "one register with two names")?;
    }
    port.block.advance(9);
    port.gives(
        3_u32.wrapping_neg(),
        1_u32.wrapping_neg(),
        "the last name has a sign",
    )?;
    port.writes(DIV + 4, 3)?;
    port.block.advance(9);
    port.gives(1_431_655_762, 0, "the last name has none")?;
    port.writes(DIV + 8, minus_ten)?;
    port.block.advance(9);
    port.gives(
        3_u32.wrapping_neg(),
        1_u32.wrapping_neg(),
        "the dividend's last name has a sign too",
    )
}

fn divide_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(DIV, 50)?;
    port.writes(DIV + 4, 8)?;
    for _ in 0..8 {
        port.block.advance(1);
        port.reads(CSR, 2, "in the next eight cycles")?;
    }
    port.block.advance(1);
    port.reads(CSR, 3, "in the ninth")?;
    port.gives(6, 2, "50 by 8")
}

/// The choice: the results of before.
fn divide_early(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.divides(PLAIN, 50, 8)?;
    port.writes(DIV, 90)?;
    port.gives(6, 2, "at once")?;
    port.block.advance(8);
    port.gives(6, 2, "a cycle early")?;
    port.block.advance(1);
    port.gives(11, 2, "in time")
}

fn divide_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.divides(PLAIN, 50, 8)?;
    port.writes(DIV, 90)?;
    port.block.advance(5);
    port.writes(DIV, 77)?;
    port.block.advance(8);
    port.reads(CSR, 2, "it began anew")?;
    port.block.advance(1);
    port.reads(CSR, 3, "nine cycles after the last write")?;
    port.gives(9, 5, "77 by 8")
}

/// The choice: the largest number, with the sign of the quotient, and the dividend is left.
fn divide_zero(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let minus_five = 5_u32.wrapping_neg();
    for (operands, dividend, quotient) in [
        (PLAIN, 5, u32::MAX),
        (PLAIN, 0, u32::MAX),
        (WITH_SIGN, 5, u32::MAX),
        (WITH_SIGN, minus_five, 1),
    ] {
        port.divides(operands, dividend, 0)?;
        port.gives(quotient, dividend, "by 0")?;
    }
    Ok(())
}

/// The choice: -2^31, and 0.
fn divide_overflow(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.divides(WITH_SIGN, 1 << 31, u32::MAX)?;
    port.gives(1 << 31, 0, "-2^31 by -1")
}

fn divide_result(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.divides(PLAIN, 50, 8)?;
    port.writes(DIV, 90)?;
    port.block.advance(3);
    port.writes(DIV + REMAINDER, 0x1111)?;
    port.reads(CSR, 3, "the calculation is over")?;
    port.writes(DIV + QUOTIENT, 0x2222)?;
    port.gives(0x2222, 0x1111, "as they were saved")?;
    port.block.advance(9);
    port.gives(0x2222, 0x1111, "nothing comes later")
}

/// The choice: what it did before the calculation.
fn divide_cancel(wrong: Option<Wrong>) -> Result<(), String> {
    for (written, other, left) in [(QUOTIENT, REMAINDER, 2), (REMAINDER, QUOTIENT, 6)] {
        let mut port = Port::started(wrong);
        port.divides(PLAIN, 50, 8)?;
        port.writes(DIV, 90)?;
        port.writes(DIV + written, 0x1111)?;
        port.reads(DIV + other, left, "the other result")?;
        port.block.advance(9);
        port.reads(DIV + other, left, "the other result, later")?;
    }
    Ok(())
}

fn divide_dirty(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(CSR, 1, "nothing was written")?;
    for register in [0x0, 0x4, 0x8, 0xC, QUOTIENT, REMAINDER] {
        port.writes(DIV + register, 1)?;
        port.block.advance(9);
        port.reads(CSR, 3, "something was")?;
        for other in [0x0, 0x4, 0x8, 0xC, REMAINDER] {
            let _ = port.load(DIV + other, W);
        }
        port.reads(CSR, 3, "it still is")?;
        let _ = port.load(DIV + QUOTIENT, W);
        port.reads(CSR, 1, "the quotient was read")?;
    }
    Ok(())
}

fn lanes(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for at in [INTERP0, INTERP1] {
        for (ctrl, wanted) in [
            (lane(8, 4, 7), 0xB0),
            (lane(8, 4, 7) | SIGNED, 0xFFFF_FFB0),
            (lane(0, 0, 31), 0xDEAD_BEEF),
            (lane(31, 0, 0), 1),
            (lane(31, 0, 0) | SIGNED, u32::MAX),
            (lane(4, 0, 30) | SIGNED, 0x0DEA_DBEE),
            (lane(0, 16, 31) | SIGNED, 0xDEAD_0000),
        ] {
            port.lanes(at, [ctrl, ctrl], [0xDEAD_BEEF; 2], [0; 3])?;
            let full = wanted.wrapping_add(wanted);
            port.results(at, [wanted, wanted, full], "shifted, masked and extended")?;
        }
    }
    Ok(())
}

/// The choice: nothing passes.
fn lane_order(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for flags in [0, SIGNED] {
        port.lanes(
            INTERP0,
            [lane(0, 8, 7) | flags, lane(0, 31, 0) | flags],
            [u32::MAX; 2],
            [5, 6, 7],
        )?;
        port.reads(INTERP0 + ADD0, 0, "the end before the beginning")?;
        port.reads(INTERP0 + ADD1, 0, "the end before the beginning")?;
        port.results(INTERP0, [5, 6, 7], "the bases alone")?;
    }
    Ok(())
}

fn results(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for at in [INTERP0, INTERP1] {
        port.lanes(
            at,
            [lane(4, 0, 7), lane(0, 8, 15)],
            [0x1230, 0x4567],
            [0x10_0000, 0x20_0000, 0x30_0000],
        )?;
        port.results(at, [0x10_0023, 0x20_4500, 0x30_4523], "three sums")?;
        port.lanes(at, [WHOLE, WHOLE], [u32::MAX, 2], [1, u32::MAX, u32::MAX])?;
        port.results(at, [0, 1, 0], "they wrap")?;
    }
    Ok(())
}

fn pop(wrong: Option<Wrong>) -> Result<(), String> {
    for (at, which) in [
        (INTERP0, 0),
        (INTERP0, 4),
        (INTERP0, 8),
        (INTERP1, 0),
        (INTERP1, 4),
        (INTERP1, 8),
    ] {
        let mut port = Port::started(wrong);
        port.lanes(at, [lane(1, 0, 31), WHOLE], [40, 5], [3, 100, 1_000])?;
        for _ in 0..2 {
            port.results(at, [23, 105, 1_025], "a look changes nothing")?;
        }
        let wanted = [23, 105, 1_025][which as usize / 4];
        port.reads(at + POP + which, wanted, "the same result")?;
        port.reads(at + ACCUM0, 23, "the first one is back")?;
        port.reads(at + ACCUM1, 105, "the second one is back")?;
    }
    Ok(())
}

fn cross_input(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let ctrl = [lane(0, 0, 7) | CROSS_INPUT, lane(8, 0, 7)];
    port.lanes(INTERP0, ctrl, [0x1122, 0x3344], [0; 3])?;
    port.results(
        INTERP0,
        [0x44, 0x33, 0x77],
        "both lanes work on the second one",
    )?;
    port.writes(INTERP0 + CTRL0, ctrl[0] | ADD_RAW)?;
    port.reads(INTERP0 + PEEK, 0x3344, "before the lane is passed by")?;
    port.lanes(
        INTERP1,
        [lane(8, 0, 7), lane(0, 0, 7) | CROSS_INPUT],
        [0x1122, 0x3344],
        [0; 3],
    )?;
    port.results(
        INTERP1,
        [0x11, 0x22, 0x33],
        "both lanes work on the first one",
    )
}

fn cross_result(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.lanes(
        INTERP0,
        [WHOLE | CROSS_RESULT, WHOLE],
        [1, 20],
        [300, 4_000, 0],
    )?;
    port.reads(INTERP0 + POP, 301, "its own result")?;
    port.reads(INTERP0 + ACCUM0, 4_020, "it gets the other one")?;
    port.reads(INTERP0 + ACCUM1, 4_020, "and this one its own")?;
    port.lanes(
        INTERP1,
        [WHOLE, WHOLE | CROSS_RESULT],
        [1, 20],
        [300, 4_000, 0],
    )?;
    port.reads(INTERP1 + POP + 8, 21, "the full result")?;
    port.reads(INTERP1 + ACCUM0, 301, "its own")?;
    port.reads(INTERP1 + ACCUM1, 301, "the other one")
}

fn raw(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let ctrl = lane(8, 0, 3) | ADD_RAW;
    port.lanes(INTERP0, [ctrl, ctrl], [0x1234, 0x5678], [1, 2, 3])?;
    port.results(
        INTERP0,
        [0x1235, 0x567A, 3 + 2 + 6],
        "the full result has the lanes",
    )
}

fn force(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let ctrl = [WHOLE | 1 << 19, WHOLE | 2 << 19];
    port.lanes(INTERP0, ctrl, [0x10, 0x20], [1, 2, 3])?;
    port.reads(INTERP0 + PEEK, 0x1000_0011, "bit 28")?;
    port.reads(INTERP0 + PEEK + 4, 0x2000_0022, "bit 29")?;
    port.reads(INTERP0 + POP, 0x1000_0011, "bit 28")?;
    port.reads(INTERP0 + ACCUM0, 0x11, "inside it is not there")?;
    port.reads(INTERP0 + ACCUM1, 0x22, "inside it is not there")
}

/// The choice: they show in the results of the lanes alone.
fn force_full(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let ctrl = WHOLE | 3 << 19;
    port.lanes(INTERP0, [ctrl, ctrl], [0x10, 0x20], [1, 2, 3])?;
    port.reads(INTERP0 + PEEK + 8, 0x33, "the full result")?;
    port.reads(INTERP0 + ADD0, 0x10, "the value of a lane")
}

fn add(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for at in [INTERP0, INTERP1] {
        port.lanes(at, [WHOLE, WHOLE], [1_000, 0xFFFF_FFF0], [0; 3])?;
        port.writes(at + ADD0, 234)?;
        port.writes(at + ADD1, 0x15)?;
        port.reads(at + ACCUM0, 1_234, "added")?;
        port.reads(at + ACCUM1, 5, "added, and round")?;
    }
    Ok(())
}

/// The choice: 24 bits without a sign.
fn add_sign(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for data in [0x00FF_FFFF, u32::MAX] {
        port.writes(INTERP0 + ACCUM0, 1)?;
        port.writes(INTERP0 + ADD0, data)?;
        port.reads(INTERP0 + ACCUM0, 0x100_0000, "24 bits")?;
    }
    Ok(())
}

fn lane_value(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.lanes(
        INTERP0,
        [lane(0, 28, 31), lane(0, 0, 3) | SIGNED],
        [0x1234_ABCD; 2],
        [5, 6, 7],
    )?;
    port.reads(INTERP0 + ADD0, 0x1000_0000, "without the base")?;
    port.reads(INTERP0 + ADD1, 0xFFFF_FFFD, "with its sign")?;
    port.reads(INTERP0 + ACCUM0, 0x1234_ABCD, "nothing was added")
}

fn both_bases(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (at, flags, bases) in [
        (INTERP0, [0, 0], [0x8001, 0x9002]),
        (INTERP0, [SIGNED, 0], [0xFFFF_8001, 0x9002]),
        (INTERP1, [0, SIGNED], [0x8001, 0xFFFF_9002]),
        (
            INTERP1,
            [SIGNED | CLAMP, SIGNED],
            [0xFFFF_8001, 0xFFFF_9002],
        ),
    ] {
        port.writes(at + CTRL0, WHOLE | flags[0])?;
        port.writes(at + CTRL1, WHOLE | flags[1])?;
        port.writes(at + BOTH, 0x9002_8001)?;
        port.reads(at + BASE0, bases[0], "the lower half")?;
        port.reads(at + BASE1, bases[1], "the upper half")?;
    }
    port.writes(INTERP0 + BOTH, 0x7000_6000)?;
    port.reads(INTERP0 + BASE0, 0x6000, "no sign to extend")
}

fn blend(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.lanes(INTERP0, [WHOLE | BLEND, WHOLE], [9, 0], [500, 1_000, 70])?;
    for (accumulator, wanted) in [(0, 500), (42, 582), (128, 750), (255, 998), (0x4380, 750)] {
        port.writes(INTERP0 + ACCUM1, accumulator)?;
        port.reads(
            INTERP0 + PEEK,
            accumulator & 0xFF,
            "the lowest 8 bits of the second lane",
        )?;
        port.reads(INTERP0 + PEEK + 4, wanted, "256ths of the way")?;
        port.reads(
            INTERP0 + PEEK + 8,
            79,
            "the full result has the first lane alone",
        )?;
    }
    port.reads(INTERP0 + POP + 4, 750, "the same")?;
    port.reads(INTERP0 + ACCUM0, 0x80, "the results are put back")?;
    port.reads(INTERP0 + ACCUM1, 750, "the results are put back")
}

fn blend_sign(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let minus = |number: u32| number.wrapping_neg();
    for (flags, wanted) in [(SIGNED, minus(672)), (0, 0xD5FF_FD60)] {
        port.lanes(
            INTERP0,
            [WHOLE | BLEND, WHOLE | flags],
            [0, 42],
            [minus(1_000), 1_000, 0],
        )?;
        port.reads(INTERP0 + PEEK + 4, wanted, "the second lane decides")?;
        port.writes(INTERP0 + CTRL0, WHOLE | BLEND | SIGNED)?;
        port.reads(INTERP0 + PEEK + 4, wanted, "and the first one does not")?;
    }
    Ok(())
}

fn blend_bases(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (flags, bases) in [
        ([0, SIGNED], [0xFFFF_8001, 0xFFFF_9002]),
        ([SIGNED, 0], [0x8001, 0x9002]),
    ] {
        port.writes(INTERP0 + CTRL0, WHOLE | BLEND | flags[0])?;
        port.writes(INTERP0 + CTRL1, WHOLE | flags[1])?;
        port.writes(INTERP0 + BOTH, 0x9002_8001)?;
        port.reads(
            INTERP0 + BASE0,
            bases[0],
            "the second lane decides for both",
        )?;
        port.reads(
            INTERP0 + BASE1,
            bases[1],
            "the second lane decides for both",
        )?;
    }
    Ok(())
}

fn clamp(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let ctrl = [lane(2, 0, 29) | CLAMP, WHOLE];
    for (accumulator, wanted) in [
        (0, 40),
        (156, 40),
        (160, 40),
        (164, 41),
        (1_020, 255),
        (1_024, 255),
    ] {
        port.lanes(INTERP1, ctrl, [accumulator, 7], [40, 255, 1_000])?;
        let full = 1_000 + accumulator / 4 + 7;
        port.results(
            INTERP1,
            [wanted, 262, full],
            "only the first result is held within the limits",
        )?;
    }
    port.reads(INTERP1 + POP, 255, "the same")?;
    port.reads(INTERP1 + ACCUM0, 255, "it is put back")
}

fn clamp_sign(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let minus = |number: u32| number.wrapping_neg();
    for (flags, accumulator, wanted) in [
        (SIGNED, minus(300), minus(200)),
        (SIGNED, minus(100), minus(100)),
        (SIGNED, 300, 200),
    ] {
        port.lanes(
            INTERP1,
            [WHOLE | CLAMP | flags, WHOLE],
            [accumulator, 0],
            [minus(200), 200, 0],
        )?;
        port.reads(INTERP1 + PEEK, wanted, "with a sign")?;
    }
    port.lanes(
        INTERP1,
        [WHOLE | CLAMP, WHOLE],
        [minus(300), 0],
        [10, 200, 0],
    )?;
    port.reads(INTERP1 + PEEK, 200, "without one")
}

/// The choice: the upper limit counts first.
fn clamp_order(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.lanes(INTERP1, [WHOLE | CLAMP, WHOLE], [50, 0], [100, 20, 0])?;
    port.reads(
        INTERP1 + PEEK,
        20,
        "above the upper and below the lower limit",
    )
}

fn overflow(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for at in [INTERP0, INTERP1] {
        let ctrl = lane(4, 2, 7);
        for (accumulators, flags) in [
            ([0xFFF, 0xFFF], 0),
            ([0x1000, 0xFFF], 1 << 25 | 1 << 23),
            ([0xFFF, 0x8000_0000], 1 << 25 | 1 << 24),
            ([0x1000, 0x1000], 7 << 23),
        ] {
            port.lanes(at, [ctrl, ctrl], accumulators, [0; 3])?;
            port.reads(at + CTRL0, ctrl | flags, "bits above the mask")?;
            port.reads(at + CTRL1, ctrl, "the second lane has no flags")?;
        }
        port.lanes(at, [WHOLE, WHOLE], [u32::MAX; 2], [0; 3])?;
        port.reads(at + CTRL0, WHOLE, "nothing is above the whole")?;
    }
    Ok(())
}

/// The choice: the accumulator that the lane works on.
fn overflow_cross(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let ctrl = lane(0, 0, 7) | CROSS_INPUT;
    port.lanes(INTERP0, [ctrl, lane(0, 0, 31)], [0, 0x100], [0; 3])?;
    port.reads(
        INTERP0 + CTRL0,
        ctrl | 1 << 25 | 1 << 23,
        "the second accumulator",
    )
}

fn own(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (processor, dividend) in [(0, 50), (1, 90)] {
        port.tells(processor, DIV, dividend)?;
        port.tells(processor, DIV + 4, 8)?;
        port.tells(processor, INTERP0 + CTRL0, WHOLE)?;
        port.tells(processor, INTERP0 + ACCUM0, dividend)?;
    }
    port.block.advance(9);
    for (processor, quotient, value) in [(0, 6, 50), (1, 11, 90)] {
        port.finds(processor, DIV + QUOTIENT, quotient, "its own divider")?;
        port.finds(processor, INTERP0 + PEEK, value, "its own interpolator")?;
        port.finds(processor, INTERP1 + PEEK, 0, "which is not the other one")?;
    }
    Ok(())
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for why in ["after a power-up", "after a reset"] {
        for processor in 0..2 {
            for at in [
                GPIO_OUT,
                GPIO_OE,
                GPIO_HI_OUT,
                GPIO_HI_OE,
                SPINLOCK_ST,
                DIV,
                DIV + 4,
                DIV + REMAINDER,
            ] {
                port.finds(processor, at, 0, why)?;
            }
            port.finds(processor, FIFO_ST, RDY, why)?;
            port.finds(processor, CSR, 1, why)?;
            for at in [INTERP0, INTERP1] {
                for register in (0..0x3C).step_by(4).filter(|at| !(POP..PEEK).contains(at)) {
                    port.finds(processor, at + register, 0, why)?;
                }
            }
            port.line(processor, false, why)?;
        }
        for at in (0x10..0x180).step_by(4) {
            port.tells(0, at, 0xFFFF_FFFF)?;
            port.tells(1, at, 0x7FFF_FFFF)?;
            let _ = (port.block.ask(0, at, W), port.block.ask(1, at, W));
        }
        port.block.reset();
    }
    Ok(())
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract = include_str!("../../../../profiles/rp2040-sio-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
