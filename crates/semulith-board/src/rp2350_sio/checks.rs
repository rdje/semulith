//! The contract checks of the block that both processors share, realized (`MCU-RP2350.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::rp2040_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the blocks that each break one of the contract's obligations.
//!
//! Where the data sheet leaves a point open, the examination holds the model to its own choice, which is not a
//! fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::rp2040_bus::tests::Fault;
use crate::rp2040_sio::interpolator::{
    ACCUM0, ACCUM1, ADD0, ADD1, BASE0, BASE1, BASE2, BOTH, CTRL0, CTRL1, PEEK, POP,
};
use semulith_core::env::AccessWidth::W;

mod wrong;
use wrong::{From, Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-SIO2-MAP-POS",
        obligation: "OB-SIO2-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-SIO2-MAP-NEG",
        obligation: "OB-SIO2-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-SIO2-NARROW-WRITE-POS",
        obligation: "OB-SIO2-NARROW-WRITE",
        evidence: Evidence::Keeps(narrow_write),
    },
    ContractCheck {
        id: "CHK-SIO2-NARROW-WRITE-NEG",
        obligation: "OB-SIO2-NARROW-WRITE",
        evidence: Evidence::Refuses(narrow_write, Wrong::Bus(Fault::NarrowWritesItsBytes)),
    },
    ContractCheck {
        id: "CHK-SIO2-NARROW-READ-POS",
        obligation: "OB-SIO2-NARROW-READ",
        evidence: Evidence::Keeps(narrow_read),
    },
    ContractCheck {
        id: "CHK-SIO2-NARROW-READ-NEG",
        obligation: "OB-SIO2-NARROW-READ",
        evidence: Evidence::Refuses(narrow_read, Wrong::Bus(Fault::NarrowReadsTheLowest)),
    },
    ContractCheck {
        id: "CHK-SIO2-ACCESS-OTHER-POS",
        obligation: "OB-SIO2-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-SIO2-ACCESS-OTHER-NEG",
        obligation: "OB-SIO2-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-SIO2-RESERVED-POS",
        obligation: "OB-SIO2-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-SIO2-RESERVED-NEG",
        obligation: "OB-SIO2-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-SIO2-RESERVED-BITS-POS",
        obligation: "OB-SIO2-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-SIO2-RESERVED-BITS-NEG",
        obligation: "OB-SIO2-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-SIO2-READ-ONLY-POS",
        obligation: "OB-SIO2-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-SIO2-READ-ONLY-NEG",
        obligation: "OB-SIO2-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-SIO2-WRITE-ONLY-POS",
        obligation: "OB-SIO2-WRITE-ONLY",
        evidence: Evidence::Keeps(write_only),
    },
    ContractCheck {
        id: "CHK-SIO2-WRITE-ONLY-NEG",
        obligation: "OB-SIO2-WRITE-ONLY",
        evidence: Evidence::Refuses(write_only, Wrong::SetsReadBack),
    },
    ContractCheck {
        id: "CHK-SIO2-CPUID-POS",
        obligation: "OB-SIO2-CPUID",
        evidence: Evidence::Keeps(cpuid),
    },
    ContractCheck {
        id: "CHK-SIO2-CPUID-NEG",
        obligation: "OB-SIO2-CPUID",
        evidence: Evidence::Refuses(cpuid, Wrong::ProcessorsExchanged),
    },
    ContractCheck {
        id: "CHK-SIO2-PINS-POS",
        obligation: "OB-SIO2-PINS",
        evidence: Evidence::Keeps(pins),
    },
    ContractCheck {
        id: "CHK-SIO2-PINS-NEG",
        obligation: "OB-SIO2-PINS",
        evidence: Evidence::Refuses(pins, Wrong::InputReadsTheOutput),
    },
    ContractCheck {
        id: "CHK-SIO2-OUT-POS",
        obligation: "OB-SIO2-OUT",
        evidence: Evidence::Keeps(out),
    },
    ContractCheck {
        id: "CHK-SIO2-OUT-NEG",
        obligation: "OB-SIO2-OUT",
        evidence: Evidence::Refuses(out, Wrong::OutReadsThePin),
    },
    ContractCheck {
        id: "CHK-SIO2-CHANGE-POS",
        obligation: "OB-SIO2-CHANGE",
        evidence: Evidence::Keeps(change),
    },
    ContractCheck {
        id: "CHK-SIO2-CHANGE-NEG",
        obligation: "OB-SIO2-CHANGE",
        evidence: Evidence::Refuses(change, Wrong::SetAndClearExchanged),
    },
    ContractCheck {
        id: "CHK-SIO2-SAME-CYCLE-POS",
        obligation: "OB-SIO2-SAME-CYCLE",
        evidence: Evidence::Keeps(same_cycle),
    },
    ContractCheck {
        id: "CHK-SIO2-SAME-CYCLE-NEG",
        obligation: "OB-SIO2-SAME-CYCLE",
        evidence: Evidence::Refuses(same_cycle, Wrong::TheFirstWins),
    },
    ContractCheck {
        id: "CHK-SIO2-TWO-BANKS-POS",
        obligation: "OB-SIO2-TWO-BANKS",
        evidence: Evidence::Keeps(two_banks),
    },
    ContractCheck {
        id: "CHK-SIO2-TWO-BANKS-NEG",
        obligation: "OB-SIO2-TWO-BANKS",
        evidence: Evidence::Refuses(two_banks, Wrong::OneBankForBoth),
    },
    ContractCheck {
        id: "CHK-SIO2-NONSECURE-PINS-POS",
        obligation: "OB-SIO2-NONSECURE-PINS",
        evidence: Evidence::Keeps(nonsecure_pins),
    },
    ContractCheck {
        id: "CHK-SIO2-NONSECURE-PINS-NEG",
        obligation: "OB-SIO2-NONSECURE-PINS",
        evidence: Evidence::Refuses(nonsecure_pins, Wrong::EveryPinIsOpen),
    },
    ContractCheck {
        id: "CHK-SIO2-NONSECURE-ABSENT-POS",
        obligation: "OB-SIO2-NONSECURE-ABSENT",
        evidence: Evidence::Keeps(nonsecure_absent),
    },
    ContractCheck {
        id: "CHK-SIO2-NONSECURE-ABSENT-NEG",
        obligation: "OB-SIO2-NONSECURE-ABSENT",
        evidence: Evidence::Refuses(nonsecure_absent, Wrong::TimerIsThereTwice),
    },
    ContractCheck {
        id: "CHK-SIO2-ATTACHED-POS",
        obligation: "OB-SIO2-ATTACHED",
        evidence: Evidence::Keeps(attached),
    },
    ContractCheck {
        id: "CHK-SIO2-ATTACHED-NEG",
        obligation: "OB-SIO2-ATTACHED",
        evidence: Evidence::Refuses(attached, Wrong::BothSidesReach),
    },
    ContractCheck {
        id: "CHK-SIO2-ATTACHED-OWN-POS",
        obligation: "OB-SIO2-ATTACHED-OWN",
        evidence: Evidence::Keeps(attached_own),
    },
    ContractCheck {
        id: "CHK-SIO2-ATTACHED-OWN-NEG",
        obligation: "OB-SIO2-ATTACHED-OWN",
        evidence: Evidence::Refuses(attached_own, Wrong::OneListForBoth),
    },
    ContractCheck {
        id: "CHK-SIO2-LOCK-POS",
        obligation: "OB-SIO2-LOCK",
        evidence: Evidence::Keeps(lock),
    },
    ContractCheck {
        id: "CHK-SIO2-LOCK-NEG",
        obligation: "OB-SIO2-LOCK",
        evidence: Evidence::Refuses(lock, Wrong::LockIsNeverTaken),
    },
    ContractCheck {
        id: "CHK-SIO2-LOCK-VALUE-POS",
        obligation: "OB-SIO2-LOCK-VALUE",
        evidence: Evidence::Keeps(lock_value),
    },
    ContractCheck {
        id: "CHK-SIO2-LOCK-VALUE-NEG",
        obligation: "OB-SIO2-LOCK-VALUE",
        evidence: Evidence::Refuses(lock_value, Wrong::LockGivesOne),
    },
    ContractCheck {
        id: "CHK-SIO2-LOCK-RELEASE-POS",
        obligation: "OB-SIO2-LOCK-RELEASE",
        evidence: Evidence::Keeps(lock_release),
    },
    ContractCheck {
        id: "CHK-SIO2-LOCK-RELEASE-NEG",
        obligation: "OB-SIO2-LOCK-RELEASE",
        evidence: Evidence::Refuses(lock_release, Wrong::OnlyTheOwnerReleases),
    },
    ContractCheck {
        id: "CHK-SIO2-LOCK-STATE-POS",
        obligation: "OB-SIO2-LOCK-STATE",
        evidence: Evidence::Keeps(lock_state),
    },
    ContractCheck {
        id: "CHK-SIO2-LOCK-STATE-NEG",
        obligation: "OB-SIO2-LOCK-STATE",
        evidence: Evidence::Refuses(lock_state, Wrong::StateReadsFree),
    },
    ContractCheck {
        id: "CHK-SIO2-LOCK-ALIAS-POS",
        obligation: "OB-SIO2-LOCK-ALIAS",
        evidence: Evidence::Keeps(lock_alias),
    },
    ContractCheck {
        id: "CHK-SIO2-LOCK-ALIAS-NEG",
        obligation: "OB-SIO2-LOCK-ALIAS",
        evidence: Evidence::Refuses(lock_alias, Wrong::DecodesTheWholeAddress),
    },
    ContractCheck {
        id: "CHK-SIO2-FIFO-POS",
        obligation: "OB-SIO2-FIFO",
        evidence: Evidence::Keeps(fifo),
    },
    ContractCheck {
        id: "CHK-SIO2-FIFO-NEG",
        obligation: "OB-SIO2-FIFO",
        evidence: Evidence::Refuses(fifo, Wrong::FifoIsAStack),
    },
    ContractCheck {
        id: "CHK-SIO2-FIFO-WAY-POS",
        obligation: "OB-SIO2-FIFO-WAY",
        evidence: Evidence::Keeps(fifo_way),
    },
    ContractCheck {
        id: "CHK-SIO2-FIFO-WAY-NEG",
        obligation: "OB-SIO2-FIFO-WAY",
        evidence: Evidence::Refuses(fifo_way, Wrong::ReadsItsOwnWords),
    },
    ContractCheck {
        id: "CHK-SIO2-FIFO-DELAY-POS",
        obligation: "OB-SIO2-FIFO-DELAY",
        evidence: Evidence::Keeps(fifo_delay),
    },
    ContractCheck {
        id: "CHK-SIO2-FIFO-DELAY-NEG",
        obligation: "OB-SIO2-FIFO-DELAY",
        evidence: Evidence::Refuses(fifo_delay, Wrong::ArrivesLater),
    },
    ContractCheck {
        id: "CHK-SIO2-FIFO-FULL-POS",
        obligation: "OB-SIO2-FIFO-FULL",
        evidence: Evidence::Keeps(fifo_full),
    },
    ContractCheck {
        id: "CHK-SIO2-FIFO-FULL-NEG",
        obligation: "OB-SIO2-FIFO-FULL",
        evidence: Evidence::Refuses(fifo_full, Wrong::FullOverwrites),
    },
    ContractCheck {
        id: "CHK-SIO2-FIFO-EMPTY-POS",
        obligation: "OB-SIO2-FIFO-EMPTY",
        evidence: Evidence::Keeps(fifo_empty),
    },
    ContractCheck {
        id: "CHK-SIO2-FIFO-EMPTY-NEG",
        obligation: "OB-SIO2-FIFO-EMPTY",
        evidence: Evidence::Refuses(fifo_empty, Wrong::EmptyUnnoticed),
    },
    ContractCheck {
        id: "CHK-SIO2-FIFO-EMPTY-DATA-POS",
        obligation: "OB-SIO2-FIFO-EMPTY-DATA",
        evidence: Evidence::Keeps(fifo_empty_data),
    },
    ContractCheck {
        id: "CHK-SIO2-FIFO-EMPTY-DATA-NEG",
        obligation: "OB-SIO2-FIFO-EMPTY-DATA",
        evidence: Evidence::Refuses(fifo_empty_data, Wrong::EmptyRepeatsTheLast),
    },
    ContractCheck {
        id: "CHK-SIO2-FIFO-STATE-POS",
        obligation: "OB-SIO2-FIFO-STATE",
        evidence: Evidence::Keeps(fifo_state),
    },
    ContractCheck {
        id: "CHK-SIO2-FIFO-STATE-NEG",
        obligation: "OB-SIO2-FIFO-STATE",
        evidence: Evidence::Refuses(fifo_state, Wrong::ReadyMeansEmpty),
    },
    ContractCheck {
        id: "CHK-SIO2-FIFO-CLEAR-POS",
        obligation: "OB-SIO2-FIFO-CLEAR",
        evidence: Evidence::Keeps(fifo_clear),
    },
    ContractCheck {
        id: "CHK-SIO2-FIFO-CLEAR-NEG",
        obligation: "OB-SIO2-FIFO-CLEAR",
        evidence: Evidence::Refuses(fifo_clear, Wrong::FlagsStay),
    },
    ContractCheck {
        id: "CHK-SIO2-FIFO-CLEAR-ZERO-POS",
        obligation: "OB-SIO2-FIFO-CLEAR-ZERO",
        evidence: Evidence::Keeps(fifo_clear_zero),
    },
    ContractCheck {
        id: "CHK-SIO2-FIFO-CLEAR-ZERO-NEG",
        obligation: "OB-SIO2-FIFO-CLEAR-ZERO",
        evidence: Evidence::Refuses(fifo_clear_zero, Wrong::AnyWriteClears),
    },
    ContractCheck {
        id: "CHK-SIO2-FIFO-LINE-POS",
        obligation: "OB-SIO2-FIFO-LINE",
        evidence: Evidence::Keeps(fifo_line),
    },
    ContractCheck {
        id: "CHK-SIO2-FIFO-LINE-NEG",
        obligation: "OB-SIO2-FIFO-LINE",
        evidence: Evidence::Refuses(fifo_line, Wrong::FlagsRaiseNoLine),
    },
    ContractCheck {
        id: "CHK-SIO2-BELL-POS",
        obligation: "OB-SIO2-BELL",
        evidence: Evidence::Keeps(bell),
    },
    ContractCheck {
        id: "CHK-SIO2-BELL-NEG",
        obligation: "OB-SIO2-BELL",
        evidence: Evidence::Refuses(bell, Wrong::BellRingsAtHome),
    },
    ContractCheck {
        id: "CHK-SIO2-BELL-READ-POS",
        obligation: "OB-SIO2-BELL-READ",
        evidence: Evidence::Keeps(bell_read),
    },
    ContractCheck {
        id: "CHK-SIO2-BELL-READ-NEG",
        obligation: "OB-SIO2-BELL-READ",
        evidence: Evidence::Refuses(bell_read, Wrong::BellReadsItsOwn),
    },
    ContractCheck {
        id: "CHK-SIO2-BELL-LINE-POS",
        obligation: "OB-SIO2-BELL-LINE",
        evidence: Evidence::Keeps(bell_line),
    },
    ContractCheck {
        id: "CHK-SIO2-BELL-LINE-NEG",
        obligation: "OB-SIO2-BELL-LINE",
        evidence: Evidence::Refuses(bell_line, Wrong::OneBellIsHeard),
    },
    ContractCheck {
        id: "CHK-SIO2-BELL-RACE-POS",
        obligation: "OB-SIO2-BELL-RACE",
        evidence: Evidence::Keeps(bell_race),
    },
    ContractCheck {
        id: "CHK-SIO2-BELL-RACE-NEG",
        obligation: "OB-SIO2-BELL-RACE",
        evidence: Evidence::Refuses(bell_race, Wrong::RingingWins),
    },
    ContractCheck {
        id: "CHK-SIO2-SOFTIRQ-POS",
        obligation: "OB-SIO2-SOFTIRQ",
        evidence: Evidence::Keeps(softirq),
    },
    ContractCheck {
        id: "CHK-SIO2-SOFTIRQ-NEG",
        obligation: "OB-SIO2-SOFTIRQ",
        evidence: Evidence::Refuses(softirq, Wrong::ClearBitsReadZero),
    },
    ContractCheck {
        id: "CHK-SIO2-SOFTIRQ-RACE-POS",
        obligation: "OB-SIO2-SOFTIRQ-RACE",
        evidence: Evidence::Keeps(softirq_race),
    },
    ContractCheck {
        id: "CHK-SIO2-SOFTIRQ-RACE-NEG",
        obligation: "OB-SIO2-SOFTIRQ-RACE",
        evidence: Evidence::Refuses(softirq_race, Wrong::TheClearWins),
    },
    ContractCheck {
        id: "CHK-SIO2-TIME-POS",
        obligation: "OB-SIO2-TIME",
        evidence: Evidence::Keeps(time),
    },
    ContractCheck {
        id: "CHK-SIO2-TIME-NEG",
        obligation: "OB-SIO2-TIME",
        evidence: Evidence::Refuses(time, Wrong::CyclesInsteadOfTicks),
    },
    ContractCheck {
        id: "CHK-SIO2-FULLSPEED-POS",
        obligation: "OB-SIO2-FULLSPEED",
        evidence: Evidence::Keeps(fullspeed),
    },
    ContractCheck {
        id: "CHK-SIO2-FULLSPEED-NEG",
        obligation: "OB-SIO2-FULLSPEED",
        evidence: Evidence::Refuses(fullspeed, Wrong::FullSpeedIgnored),
    },
    ContractCheck {
        id: "CHK-SIO2-TIME-ENABLE-POS",
        obligation: "OB-SIO2-TIME-ENABLE",
        evidence: Evidence::Keeps(time_enable),
    },
    ContractCheck {
        id: "CHK-SIO2-TIME-ENABLE-NEG",
        obligation: "OB-SIO2-TIME-ENABLE",
        evidence: Evidence::Refuses(time_enable, Wrong::NeverStops),
    },
    ContractCheck {
        id: "CHK-SIO2-TIME-DEBUG-POS",
        obligation: "OB-SIO2-TIME-DEBUG",
        evidence: Evidence::Keeps(time_debug),
    },
    ContractCheck {
        id: "CHK-SIO2-TIME-DEBUG-NEG",
        obligation: "OB-SIO2-TIME-DEBUG",
        evidence: Evidence::Refuses(time_debug, Wrong::RunsUnderTheDebugger),
    },
    ContractCheck {
        id: "CHK-SIO2-TIME-WRITE-POS",
        obligation: "OB-SIO2-TIME-WRITE",
        evidence: Evidence::Keeps(time_write),
    },
    ContractCheck {
        id: "CHK-SIO2-TIME-WRITE-NEG",
        obligation: "OB-SIO2-TIME-WRITE",
        evidence: Evidence::Refuses(time_write, Wrong::HalfClearsTheOther),
    },
    ContractCheck {
        id: "CHK-SIO2-TIME-LINE-POS",
        obligation: "OB-SIO2-TIME-LINE",
        evidence: Evidence::Keeps(time_line),
    },
    ContractCheck {
        id: "CHK-SIO2-TIME-LINE-NEG",
        obligation: "OB-SIO2-TIME-LINE",
        evidence: Evidence::Refuses(time_line, Wrong::OnlyAtTheMoment),
    },
    ContractCheck {
        id: "CHK-SIO2-COMPARE-OWN-POS",
        obligation: "OB-SIO2-COMPARE-OWN",
        evidence: Evidence::Keeps(compare_own),
    },
    ContractCheck {
        id: "CHK-SIO2-COMPARE-OWN-NEG",
        obligation: "OB-SIO2-COMPARE-OWN",
        evidence: Evidence::Refuses(compare_own, Wrong::OneCompareForBoth),
    },
    ContractCheck {
        id: "CHK-SIO2-ENCODER-POS",
        obligation: "OB-SIO2-ENCODER",
        evidence: Evidence::Keeps(encoder),
    },
    ContractCheck {
        id: "CHK-SIO2-ENCODER-NEG",
        obligation: "OB-SIO2-ENCODER",
        evidence: Evidence::Refuses(encoder, Wrong::EncoderIsThere),
    },
    ContractCheck {
        id: "CHK-SIO2-LANES-POS",
        obligation: "OB-SIO2-LANES",
        evidence: Evidence::Keeps(lanes),
    },
    ContractCheck {
        id: "CHK-SIO2-LANES-NEG",
        obligation: "OB-SIO2-LANES",
        evidence: Evidence::Refuses(lanes, Wrong::MaskEndsEarly),
    },
    ContractCheck {
        id: "CHK-SIO2-ROTATE-POS",
        obligation: "OB-SIO2-ROTATE",
        evidence: Evidence::Keeps(rotate),
    },
    ContractCheck {
        id: "CHK-SIO2-ROTATE-NEG",
        obligation: "OB-SIO2-ROTATE",
        evidence: Evidence::Refuses(rotate, Wrong::BitsAreLost),
    },
    ContractCheck {
        id: "CHK-SIO2-OVERFLOW-ROTATE-POS",
        obligation: "OB-SIO2-OVERFLOW-ROTATE",
        evidence: Evidence::Keeps(overflow_rotate),
    },
    ContractCheck {
        id: "CHK-SIO2-OVERFLOW-ROTATE-NEG",
        obligation: "OB-SIO2-OVERFLOW-ROTATE",
        evidence: Evidence::Refuses(overflow_rotate, Wrong::RoundBitsCount),
    },
    ContractCheck {
        id: "CHK-SIO2-LANE-ORDER-POS",
        obligation: "OB-SIO2-LANE-ORDER",
        evidence: Evidence::Keeps(lane_order),
    },
    ContractCheck {
        id: "CHK-SIO2-LANE-ORDER-NEG",
        obligation: "OB-SIO2-LANE-ORDER",
        evidence: Evidence::Refuses(lane_order, Wrong::WrapsTheMask),
    },
    ContractCheck {
        id: "CHK-SIO2-RESULTS-POS",
        obligation: "OB-SIO2-RESULTS",
        evidence: Evidence::Keeps(results),
    },
    ContractCheck {
        id: "CHK-SIO2-RESULTS-NEG",
        obligation: "OB-SIO2-RESULTS",
        evidence: Evidence::Refuses(results, Wrong::FullLeavesOutLaneOne),
    },
    ContractCheck {
        id: "CHK-SIO2-POP-POS",
        obligation: "OB-SIO2-POP",
        evidence: Evidence::Keeps(pop),
    },
    ContractCheck {
        id: "CHK-SIO2-POP-NEG",
        obligation: "OB-SIO2-POP",
        evidence: Evidence::Refuses(pop, Wrong::PopWritesOneLane),
    },
    ContractCheck {
        id: "CHK-SIO2-CROSS-INPUT-POS",
        obligation: "OB-SIO2-CROSS-INPUT",
        evidence: Evidence::Keeps(cross_input),
    },
    ContractCheck {
        id: "CHK-SIO2-CROSS-INPUT-NEG",
        obligation: "OB-SIO2-CROSS-INPUT",
        evidence: Evidence::Refuses(cross_input, Wrong::CrossInputIgnored),
    },
    ContractCheck {
        id: "CHK-SIO2-CROSS-RESULT-POS",
        obligation: "OB-SIO2-CROSS-RESULT",
        evidence: Evidence::Keeps(cross_result),
    },
    ContractCheck {
        id: "CHK-SIO2-CROSS-RESULT-NEG",
        obligation: "OB-SIO2-CROSS-RESULT",
        evidence: Evidence::Refuses(cross_result, Wrong::CrossResultIgnored),
    },
    ContractCheck {
        id: "CHK-SIO2-RAW-POS",
        obligation: "OB-SIO2-RAW",
        evidence: Evidence::Keeps(raw),
    },
    ContractCheck {
        id: "CHK-SIO2-RAW-NEG",
        obligation: "OB-SIO2-RAW",
        evidence: Evidence::Refuses(raw, Wrong::RawCountsInTheFull),
    },
    ContractCheck {
        id: "CHK-SIO2-FORCE-POS",
        obligation: "OB-SIO2-FORCE",
        evidence: Evidence::Keeps(force),
    },
    ContractCheck {
        id: "CHK-SIO2-FORCE-NEG",
        obligation: "OB-SIO2-FORCE",
        evidence: Evidence::Refuses(force, Wrong::ForceReachesTheAccumulator),
    },
    ContractCheck {
        id: "CHK-SIO2-FORCE-FULL-POS",
        obligation: "OB-SIO2-FORCE-FULL",
        evidence: Evidence::Keeps(force_full),
    },
    ContractCheck {
        id: "CHK-SIO2-FORCE-FULL-NEG",
        obligation: "OB-SIO2-FORCE-FULL",
        evidence: Evidence::Refuses(force_full, Wrong::ForceShowsInTheFull),
    },
    ContractCheck {
        id: "CHK-SIO2-ADD-POS",
        obligation: "OB-SIO2-ADD",
        evidence: Evidence::Keeps(add),
    },
    ContractCheck {
        id: "CHK-SIO2-ADD-NEG",
        obligation: "OB-SIO2-ADD",
        evidence: Evidence::Refuses(add, Wrong::AddReplaces),
    },
    ContractCheck {
        id: "CHK-SIO2-ADD-SIGN-POS",
        obligation: "OB-SIO2-ADD-SIGN",
        evidence: Evidence::Keeps(add_sign),
    },
    ContractCheck {
        id: "CHK-SIO2-ADD-SIGN-NEG",
        obligation: "OB-SIO2-ADD-SIGN",
        evidence: Evidence::Refuses(add_sign, Wrong::AddsWithASign),
    },
    ContractCheck {
        id: "CHK-SIO2-LANE-VALUE-POS",
        obligation: "OB-SIO2-LANE-VALUE",
        evidence: Evidence::Keeps(lane_value),
    },
    ContractCheck {
        id: "CHK-SIO2-LANE-VALUE-NEG",
        obligation: "OB-SIO2-LANE-VALUE",
        evidence: Evidence::Refuses(lane_value, Wrong::LaneValueHas24Bits),
    },
    ContractCheck {
        id: "CHK-SIO2-BOTH-BASES-POS",
        obligation: "OB-SIO2-BOTH-BASES",
        evidence: Evidence::Keeps(both_bases),
    },
    ContractCheck {
        id: "CHK-SIO2-BOTH-BASES-NEG",
        obligation: "OB-SIO2-BOTH-BASES",
        evidence: Evidence::Refuses(both_bases, Wrong::HalvesNeverExtend),
    },
    ContractCheck {
        id: "CHK-SIO2-BLEND-POS",
        obligation: "OB-SIO2-BLEND",
        evidence: Evidence::Keeps(blend),
    },
    ContractCheck {
        id: "CHK-SIO2-BLEND-NEG",
        obligation: "OB-SIO2-BLEND",
        evidence: Evidence::Refuses(blend, Wrong::BlendOf255),
    },
    ContractCheck {
        id: "CHK-SIO2-BLEND-SIGN-POS",
        obligation: "OB-SIO2-BLEND-SIGN",
        evidence: Evidence::Keeps(blend_sign),
    },
    ContractCheck {
        id: "CHK-SIO2-BLEND-SIGN-NEG",
        obligation: "OB-SIO2-BLEND-SIGN",
        evidence: Evidence::Refuses(blend_sign, Wrong::BlendIsAlwaysSigned),
    },
    ContractCheck {
        id: "CHK-SIO2-BLEND-BASES-POS",
        obligation: "OB-SIO2-BLEND-BASES",
        evidence: Evidence::Keeps(blend_bases),
    },
    ContractCheck {
        id: "CHK-SIO2-BLEND-BASES-NEG",
        obligation: "OB-SIO2-BLEND-BASES",
        evidence: Evidence::Refuses(blend_bases, Wrong::EachLaneDecides),
    },
    ContractCheck {
        id: "CHK-SIO2-CLAMP-POS",
        obligation: "OB-SIO2-CLAMP",
        evidence: Evidence::Keeps(clamp),
    },
    ContractCheck {
        id: "CHK-SIO2-CLAMP-NEG",
        obligation: "OB-SIO2-CLAMP",
        evidence: Evidence::Refuses(clamp, Wrong::ClampAddsTheBase),
    },
    ContractCheck {
        id: "CHK-SIO2-CLAMP-SIGN-POS",
        obligation: "OB-SIO2-CLAMP-SIGN",
        evidence: Evidence::Keeps(clamp_sign),
    },
    ContractCheck {
        id: "CHK-SIO2-CLAMP-SIGN-NEG",
        obligation: "OB-SIO2-CLAMP-SIGN",
        evidence: Evidence::Refuses(clamp_sign, Wrong::ClampIsAlwaysUnsigned),
    },
    ContractCheck {
        id: "CHK-SIO2-CLAMP-ORDER-POS",
        obligation: "OB-SIO2-CLAMP-ORDER",
        evidence: Evidence::Keeps(clamp_order),
    },
    ContractCheck {
        id: "CHK-SIO2-CLAMP-ORDER-NEG",
        obligation: "OB-SIO2-CLAMP-ORDER",
        evidence: Evidence::Refuses(clamp_order, Wrong::LowerLimitFirst),
    },
    ContractCheck {
        id: "CHK-SIO2-OVERFLOW-POS",
        obligation: "OB-SIO2-OVERFLOW",
        evidence: Evidence::Keeps(overflow),
    },
    ContractCheck {
        id: "CHK-SIO2-OVERFLOW-NEG",
        obligation: "OB-SIO2-OVERFLOW",
        evidence: Evidence::Refuses(overflow, Wrong::OverflowSeesTheMask),
    },
    ContractCheck {
        id: "CHK-SIO2-OVERFLOW-CROSS-POS",
        obligation: "OB-SIO2-OVERFLOW-CROSS",
        evidence: Evidence::Keeps(overflow_cross),
    },
    ContractCheck {
        id: "CHK-SIO2-OVERFLOW-CROSS-NEG",
        obligation: "OB-SIO2-OVERFLOW-CROSS",
        evidence: Evidence::Refuses(overflow_cross, Wrong::OverflowIgnoresTheCrossing),
    },
    ContractCheck {
        id: "CHK-SIO2-OWN-POS",
        obligation: "OB-SIO2-OWN",
        evidence: Evidence::Keeps(own),
    },
    ContractCheck {
        id: "CHK-SIO2-OWN-NEG",
        obligation: "OB-SIO2-OWN",
        evidence: Evidence::Refuses(own, Wrong::OneInterpolatorForBoth),
    },
    ContractCheck {
        id: "CHK-SIO2-RESET-POS",
        obligation: "OB-SIO2-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-SIO2-RESET-NEG",
        obligation: "OB-SIO2-RESET",
        evidence: Evidence::Refuses(reset, Wrong::StartsLocked),
    },
];

const SIGNED: u32 = 1 << 15;
const CROSS_INPUT: u32 = 1 << 16;
const CROSS_RESULT: u32 = 1 << 17;
const ADD_RAW: u32 = 1 << 18;
const BLEND: u32 = 1 << 21;
const CLAMP: u32 = 1 << 22;

/// The control word of a lane that turns, and lets the bits `first` to `last` pass.
pub(super) const fn lane(shift: u32, first: u32, last: u32) -> u32 {
    last << 10 | first << 5 | shift
}
pub(super) const WHOLE: u32 = lane(0, 0, 31);

impl Port {
    /// Hold a read by one processor from one side to one answer.
    fn sees(&mut self, from: From, offset: u64, wanted: u32, why: &str) -> Result<(), String> {
        let answer = self.block.ask(from, offset, W);
        held(answer == Ok(wanted.into()), || {
            format!("{why}: {from:?} reads {answer:x?} at {offset:#x}, not {wanted:#x}")
        })
    }

    fn says(&mut self, from: From, offset: u64, data: u32) -> Result<(), String> {
        let answer = self.block.tell(from, offset, W, data.into());
        answer.map_err(|failure| format!("a store at {offset:#x} is refused: {failure:?}"))
    }

    /// The same from the secure side.
    fn finds(
        &mut self,
        processor: usize,
        offset: u64,
        wanted: u32,
        why: &str,
    ) -> Result<(), String> {
        self.sees((processor, Secure), offset, wanted, why)
    }

    fn tells(&mut self, processor: usize, offset: u64, data: u32) -> Result<(), String> {
        self.says((processor, Secure), offset, data)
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

    /// Hold one interrupt line of a processor.
    fn line(&self, processor: usize, number: u32, wanted: bool, why: &str) -> Result<(), String> {
        let is_raised = self.block.interrupts(processor) >> number & 1 != 0;
        held(is_raised == wanted, || {
            format!("{why}: the line {number} of processor {processor} is {is_raised}")
        })
    }

    /// Hold the 64 bits of the time.
    fn time(&mut self, wanted: u64, why: &str) -> Result<(), String> {
        self.reads(MTIME, half(wanted, 0), why)?;
        self.reads(MTIME + 4, half(wanted, 1), why)
    }

    fn sets(&mut self, processor: usize, at: u64, number: u64) -> Result<(), String> {
        self.tells(processor, at, half(number, 0))?;
        self.tells(processor, at + 4, half(number, 1))
    }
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
    // By what they do, because two registers that are alike would read back what was written either way.
    port.writes(GPIO_OUT, 0x1234_5678)?;
    port.writes(GPIO_OUT + 4, 0x4200_0F0F)?;
    port.writes(GPIO_OE, 0x0FED_CBA9)?;
    port.writes(GPIO_OE + 4, 0x8100_F00F)?;
    let found = port.block.sio.outputs();
    let wanted = [[0x1234_5678, 0x4200_0F0F], [0x0FED_CBA9, 0x8100_F00F]];
    held(found == wanted, || format!("the pins are {found:x?}"))?;
    for at in [INTERP0, INTERP1] {
        port.lanes(at, [WHOLE, WHOLE], [1, 20], [300, 4_000, 50_000])?;
        port.results(at, [301, 4_020, 50_021], "three sums")?;
    }
    port.tells(1, FIFO_WR, 7)?;
    port.reads(FIFO_ST, 3, "a word is there")?;
    port.reads(FIFO_RD, 7, "it")?;
    port.reads(SPINLOCK0 + 0x7C, 1 << 31, "the last lock")?;
    port.reads(SPINLOCK_ST, 1 << 31, "it alone is taken")?;
    port.tells(1, DOORBELL_OUT, 0x81)?;
    port.reads(DOORBELL_IN + 4, 0x81, "two bells ring")?;
    port.writes(RISCV_SOFTIRQ, 2)?;
    held(port.block.sio.software_interrupt(1), || {
        "no software interrupt".into()
    })?;
    port.writes(MTIMECMP + 4, 0)?;
    port.writes(MTIMECMP, 3)?;
    port.block.advance(1, 3);
    port.reads(MTIME, 3, "three ticks")?;
    port.line(0, 29, true, "it is time")
}

fn write_only(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for at in [GPIO_OUT, GPIO_OUT + 4, GPIO_OE, GPIO_OE + 4] {
        port.writes(at, 0x35)?;
        for kind in [0x8, 0x10, 0x18] {
            port.reads(at + kind, 0, "it can only be written")?;
        }
    }
    port.reads(FIFO_WR, 0, "it takes a word")?;
    port.writes(INTERP0 + BOTH, 0x1_0002)?;
    port.reads(INTERP0 + BOTH, 0, "it takes two bases")
}

fn cpuid(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for side in [Secure, NonSecure] {
        port.sees((0, side), CPUID, 0, "itself")?;
        port.sees((1, side), CPUID, 1, "itself")?;
    }
    Ok(())
}

fn pins(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.sio.set_inputs([0x9555_AAAA, 0x5A00_1234]);
    for (at, data) in [
        (GPIO_OUT, u32::MAX),
        (GPIO_OE, 0xFFFF),
        (GPIO_OUT + 4, 0),
        (GPIO_OE + 4, 0x0F00_000F),
    ] {
        port.writes(at, data)?;
    }
    for processor in 0..2 {
        port.finds(
            processor,
            GPIO_IN,
            0x9555_AAAA,
            "the levels at the first 32 pins",
        )?;
        port.finds(processor, GPIO_IN + 4, 0x5A00_1234, "those at the others")?;
    }
    Ok(())
}

fn out(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.sio.set_inputs([u32::MAX; 2]);
    for (high, at) in [(0, GPIO_OUT), (1, GPIO_OUT + 4)] {
        port.writes(at, 0x2A00_002A)?;
        port.writes(at + 0x20, 0x0F00_000F)?;
        port.reads(at, 0x2A00_002A, "what was written, and not the pins")?;
        port.finds(1, at + 0x20, 0x0F00_000F, "both processors share it")?;
        let found = port.block.sio.outputs().map(|pair| pair[high]);
        held(found == [0x2A00_002A, 0x0F00_000F], || {
            format!("the pins are {found:x?}")
        })?;
    }
    Ok(())
}

fn change(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for at in [GPIO_OUT, GPIO_OUT + 4, GPIO_OE, GPIO_OE + 4] {
        port.writes(at, 0x13)?;
        port.writes(at + 0x8, 0x0D)?;
        port.reads(at, 0x1F, "three bits are set, and one of them was")?;
        port.writes(at + 0x10, 0x21)?;
        port.reads(at, 0x1E, "two are cleared, and one of them was")?;
        port.writes(at + 0x18, 0x36)?;
        port.reads(at, 0x28, "four are toggled")?;
    }
    Ok(())
}

/// Both sides see a pin that is open, and the secure one sees all.
fn nonsecure_pins(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.sio.set_inputs([u32::MAX; 2]);
    port.block.sio.set_open([0x0000_00F0, 0x0C00_0003]);
    let other = (1, NonSecure);
    port.sees(other, GPIO_IN, 0xF0, "four pins are open")?;
    port.sees(other, GPIO_IN + 4, 0x0C00_0003, "and four of the others")?;
    port.finds(1, GPIO_IN, u32::MAX, "the secure side sees all")?;
    for at in [GPIO_OUT, GPIO_OE] {
        port.writes(at, 0x1111)?;
        port.writes(at + 4, 0x1100_0011)?;
        port.sees(other, at, 0x10, "the others read 0")?;
        port.sees(other, at + 4, 1, "the others read 0")?;
        port.says(other, at, 0x2222)?;
        port.reads(at, 0x1121, "only the open ones are written")?;
        port.says(other, at + 0x8, 0x4444)?;
        port.reads(at, 0x1161, "set")?;
        port.says(other, at + 0x10, 0x3333)?;
        port.reads(at, 0x1141, "cleared")?;
        port.says(other, at + 0x1C, u32::MAX)?;
        port.reads(at + 4, 0x1D00_0012, "toggled")?;
    }
    Ok(())
}

fn same_cycle(wrong: Option<Wrong>) -> Result<(), String> {
    for before in [0, 1] {
        let mut port = Port::started(wrong);
        port.writes(GPIO_OUT, before)?;
        port.block.advance(1, 0);
        port.tells(0, GPIO_OUT + 0x8, 1)?;
        port.tells(1, GPIO_OUT + 0x18, 1)?;
        port.reads(GPIO_OUT, 0, "set and then toggled")?;
        port.finds(0, SPINLOCK0, 1, "the first one gets the lock")?;
        port.finds(1, SPINLOCK0, 0, "the second one does not")?;
        port.tells(0, MTIME, 5)?;
        port.tells(1, MTIME, 6)?;
        port.reads(MTIME, 6, "the time of the second one counts")?;
    }
    Ok(())
}

fn two_banks(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let (here, there) = ((0, NonSecure), (1, NonSecure));
    port.finds(0, SPINLOCK0 + 8, 4, "a lock of the secure side")?;
    port.sees(there, SPINLOCK_ST, 0, "the other side has its own")?;
    port.sees(there, SPINLOCK0 + 8, 4, "which is free")?;
    port.says(here, SPINLOCK0 + 8, 0)?;
    port.finds(0, SPINLOCK_ST, 4, "the first one is still taken")?;
    port.says(here, FIFO_WR, 0x77)?;
    port.finds(1, FIFO_ST, RDY, "no word for the secure side")?;
    port.line(1, 27, true, "the line of the other mailbox")?;
    port.line(1, 25, false, "and not that of this one")?;
    port.sees(there, FIFO_RD, 0x77, "the word")?;
    port.line(1, 27, false, "it is read")?;
    port.says(here, DOORBELL_OUT, 6)?;
    port.finds(1, DOORBELL_IN, 0, "no bell for the secure side")?;
    port.sees(there, DOORBELL_IN, 6, "two for the other one")?;
    port.line(1, 28, true, "the line of the other bells")?;
    port.line(1, 26, false, "and not that of these")
}

/// The choice: they are not there.
fn nonsecure_absent(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (count, at) in [
        PERI_NONSEC,
        RISCV_SOFTIRQ,
        MTIME_CTRL,
        MTIME,
        MTIME + 4,
        MTIMECMP,
        MTIMECMP + 4,
    ]
    .into_iter()
    .enumerate()
    {
        let before = port.block.ask((0, Secure), at, W);
        port.says((0, NonSecure), at, 2)?;
        port.sees((0, NonSecure), at, 0, "it is not there")?;
        let after = port.block.ask((0, Secure), at, W);
        held(before == after, || {
            format!("{at:#x} was {before:x?} and is {after:x?}")
        })?;
        let strays = port.block.sio.off_map();
        held(strays == 2 * (count as u64 + 1), || {
            format!("{strays} accesses are counted")
        })?;
    }
    Ok(())
}

fn attached(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    // The first register of each part, and the last one.
    let parts = [
        (1, 0x80),
        (1, 0xBC),
        (2, 0xC0),
        (2, 0xFC),
        (0x20, 0x1C0),
        (0x20, 0x1E4),
    ];
    for lent in [0, 1, 2, 0x20, 0x23] {
        port.writes(PERI_NONSEC, lent)?;
        port.reads(PERI_NONSEC, lent, "what is given away")?;
        for (bit, at) in parts {
            for side in [Secure, NonSecure] {
                let is_its = (lent & bit != 0) == (side == NonSecure);
                let answers = [
                    port.block.ask((0, side), at, W).map(|_| ()),
                    port.block.tell((0, side), at, W, 7),
                ];
                let wanted = if is_its {
                    Ok(())
                } else {
                    Err(Failure::AccessFault)
                };
                held(answers == [wanted; 2], || {
                    format!("{side:?} gets {answers:?} at {at:#x} while {lent:#x} is given away")
                })?;
            }
        }
    }
    Ok(())
}

fn attached_own(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.tells(1, PERI_NONSEC, 1)?;
    port.finds(0, PERI_NONSEC, 0, "the first one gave nothing away")?;
    port.finds(0, INTERP0 + BASE0, 0, "it still has its own")?;
    port.sees(
        (1, NonSecure),
        INTERP0 + BASE0,
        0,
        "that of the second one is on the other side",
    )
}

fn lock(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (first, at) in [(0, SPINLOCK0), (1, SPINLOCK0 + 4), (0, SPINLOCK0 + 0x7C)] {
        let answer = port.block.ask((first, Secure), at, W);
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

fn lock_alias(wrong: Option<Wrong>) -> Result<(), String> {
    for lock in 0..32 {
        let mut port = Port::started(wrong);
        let (at, bit) = (SPINLOCK0 + 4 * lock, 1_u32 << lock);
        for held_too in (0..32).filter(|other| *other != lock) {
            let _ = port.block.ask((0, Secure), SPINLOCK0 + 4 * held_too, W);
        }
        port.reads(at, bit, "it is free")?;
        let _ = port.block.ask((0, Secure), at + 0x80, W);
        port.reads(
            SPINLOCK_ST,
            u32::MAX,
            "a read 128 bytes further releases nothing",
        )?;
        port.writes(at + 0x80, 0)?;
        port.reads(SPINLOCK_ST, !bit, "and a write releases it")?;
    }
    Ok(())
}

fn fifo(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for from in 0..2 {
        for word in 1..=4 {
            port.tells(from, FIFO_WR, word * 0x0101_0101)?;
        }
        for word in 1..=4 {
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
    for word in 1..=4 {
        port.tells(0, FIFO_WR, word)?;
    }
    port.finds(0, FIFO_ST, 0, "it is full")?;
    port.tells(0, FIFO_WR, 5)?;
    port.finds(0, FIFO_ST, WOF, "a word too many")?;
    port.finds(1, FIFO_ST, RDY | VLD, "the other one sees nothing of it")?;
    for word in 1..=4 {
        port.finds(1, FIFO_RD, word, "as they were")?;
    }
    port.finds(1, FIFO_ST, RDY, "the fifth is lost")?;
    port.finds(0, FIFO_ST, WOF | RDY, "the flag stays")
}

fn fifo_empty(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.tells(1, FIFO_WR, 3)?;
    port.finds(0, FIFO_RD, 3, "the only word")?;
    port.finds(0, FIFO_ST, RDY, "nothing went wrong")?;
    let _ = port.block.ask((0, Secure), FIFO_RD, W);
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
    for word in 1..=4 {
        port.tells(0, FIFO_WR, word)?;
        port.finds(1, FIFO_ST, RDY | VLD, "there is a word")?;
        port.finds(0, FIFO_ST, if word < 4 { RDY } else { 0 }, "four fit")?;
    }
    port.finds(1, FIFO_RD, 1, "the first")?;
    port.finds(0, FIFO_ST, RDY, "there is room again")
}

/// Processor 0 with both flags.
fn with_flags(wrong: Option<Wrong>) -> Result<Port, String> {
    let mut port = Port::started(wrong);
    let _ = port.block.ask((0, Secure), FIFO_RD, W);
    for word in 0..5 {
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
    port.line(0, 25, false, "at first")?;
    port.tells(1, FIFO_WR, 1)?;
    port.line(0, 25, true, "a word")?;
    port.line(1, 25, false, "a word for the other one")?;
    port.finds(0, FIFO_RD, 1, "it")?;
    port.line(0, 25, false, "it is read")?;
    let _ = port.block.ask((0, Secure), FIFO_RD, W);
    port.line(0, 25, true, "a read too many")?;
    port.tells(0, FIFO_ST, ROE)?;
    port.line(0, 25, false, "it is cleared")?;
    for word in 0..5 {
        port.tells(1, FIFO_WR, word)?;
    }
    port.line(1, 25, true, "a word too many")
}

fn bell(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for who in 0..2 {
        port.tells(who, DOORBELL_OUT, 0x12)?;
        port.tells(who, DOORBELL_OUT, 0x81)?;
        port.finds(
            1 - who,
            DOORBELL_IN + 4,
            0x93,
            "the bells of the other one add up",
        )?;
        port.finds(who, DOORBELL_IN + 4, 0, "and its own are silent")?;
        port.tells(1 - who, DOORBELL_IN + 4, 0x81)?;
        port.finds(1 - who, DOORBELL_IN, 0x12, "a 1 stops a bell")?;
        port.tells(1 - who, DOORBELL_IN, 0x40)?;
        port.finds(1 - who, DOORBELL_IN, 0x52, "a processor can ring its own")?;
        port.block.advance(1, 0);
        port.tells(who, DOORBELL_OUT + 4, 0x42)?;
        port.finds(
            1 - who,
            DOORBELL_IN,
            0x10,
            "and stop those of the other one",
        )?;
        port.tells(who, DOORBELL_OUT + 4, 0xFF)?;
    }
    Ok(())
}

fn bell_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.tells(0, DOORBELL_OUT, 0x21)?;
    port.tells(1, DOORBELL_OUT, 0x84)?;
    for (who, own, other) in [(0, 0x84, 0x21), (1, 0x21, 0x84)] {
        for further in [0, 4] {
            port.finds(who, DOORBELL_IN + further, own, "its own bells")?;
            port.finds(who, DOORBELL_OUT + further, other, "those of the other one")?;
        }
    }
    Ok(())
}

fn bell_line(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.line(1, 26, false, "at first")?;
    for bell in 0..8 {
        port.tells(0, DOORBELL_OUT, 1 << bell)?;
        port.line(1, 26, true, "one bell rings")?;
        port.line(0, 26, false, "not for this one")?;
        port.tells(1, DOORBELL_IN + 4, 1 << bell)?;
        port.line(1, 26, false, "none rings")?;
    }
    port.tells(0, DOORBELL_OUT, 3)?;
    port.tells(1, DOORBELL_IN + 4, 1)?;
    port.line(1, 26, true, "one is left")
}

/// The choice: what processor 0 does comes first.
fn bell_race(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.tells(0, DOORBELL_OUT, 1)?;
    port.tells(1, DOORBELL_IN + 4, 1)?;
    port.finds(1, DOORBELL_IN, 0, "rung and then stopped")
}

fn softirq(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (data, wanted) in [
        (1, 1),
        (2, 3),
        (0, 3),
        (0x100, 2),
        (0x201, 1),
        (0x300, 0),
        (3, 3),
        (0xFCFC, 3),
    ] {
        port.tells(1, RISCV_SOFTIRQ, data)?;
        port.block.advance(1, 0);
        port.finds(
            0,
            RISCV_SOFTIRQ,
            wanted << 8 | wanted,
            "both halves tell who is interrupted",
        )?;
        let found = [0, 1].map(|who| port.block.sio.software_interrupt(who));
        held(found == [wanted & 1 != 0, wanted & 2 != 0], || {
            format!("{found:?} after {data:#x}")
        })?;
    }
    Ok(())
}

fn softirq_race(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for writes in [
        &[(0, 1), (1, 0x100)][..],
        &[(0, 0x100), (1, 1)],
        &[(0, 0x101)],
    ] {
        for (who, data) in writes {
            port.tells(*who, RISCV_SOFTIRQ, *data)?;
            port.block.advance(0, 0);
        }
        port.reads(
            RISCV_SOFTIRQ,
            0x101,
            "set and cleared in one cycle: it is set",
        )?;
        port.block.advance(1, 0);
        port.writes(RISCV_SOFTIRQ, 0x100)?;
        port.reads(RISCV_SOFTIRQ, 0, "cleared in a later one")?;
        port.block.advance(1, 0);
    }
    Ok(())
}

fn time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.advance(24, 2);
    port.time(2, "two ticks in 24 cycles")?;
    port.finds(1, MTIME, 2, "both processors have one time")?;
    port.sets(0, MTIME, 0xFFFF_FFFF)?;
    port.block.advance(11, 0);
    port.time(0xFFFF_FFFF, "no tick")?;
    port.block.advance(1, 1);
    port.time(0x1_0000_0000, "it has 64 bits")
}

fn fullspeed(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(MTIME_CTRL, 0xF)?;
    port.block.advance(24, 2);
    port.time(24, "24 cycles")?;
    port.writes(MTIME_CTRL, 0xD)?;
    port.block.advance(24, 2);
    port.time(26, "two ticks")
}

fn time_enable(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for control in [0xC, 0xE] {
        port.writes(MTIME_CTRL, control)?;
        port.sets(0, MTIME, 40)?;
        port.block.advance(24, 2);
        port.time(40, "it stands")?;
    }
    port.sets(0, MTIMECMP, 40)?;
    port.line(0, 29, true, "it is compared all the same")
}

fn time_debug(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let mut wanted = 0;
    for control in 0..4 {
        for halted in 0..4 {
            port.writes(MTIME_CTRL, control << 2 | 1)?;
            port.block
                .sio
                .set_halted([halted & 1 != 0, halted & 2 != 0]);
            port.block.advance(12, 1);
            wanted += u64::from(control & halted == 0);
            port.time(
                wanted,
                "it waits for a processor that a debugger holds, if it shall",
            )?;
        }
    }
    Ok(())
}

fn time_write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.tells(0, MTIME, 0x1111_2222)?;
    port.tells(1, MTIME + 4, 0x3333_4444)?;
    port.time(0x3333_4444_1111_2222, "each half by itself")?;
    port.tells(1, MTIME, 5)?;
    port.time(0x3333_4444_0000_0005, "the lower half")?;
    port.block.advance(12, 1);
    port.time(0x3333_4444_0000_0006, "it goes on from there")
}

fn time_line(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.sets(0, MTIMECMP, 0x1_0000_0002)?;
    for (time, is_due) in [
        (0, false),
        (0xFFFF_FFFF, false),
        (0x1_0000_0001, false),
        (0x1_0000_0002, true),
        (0x1_0000_0003, true),
        (0x2_0000_0000, true),
        (u64::MAX, true),
    ] {
        port.sets(0, MTIME, time)?;
        port.line(0, 29, is_due, "the time against that of the interrupt")?;
    }
    port.sets(0, MTIMECMP, u64::MAX - 1)?;
    port.line(0, 29, true, "neither has a sign")?;
    port.sets(0, MTIME, 7)?;
    port.line(0, 29, false, "neither has a sign")
}

fn compare_own(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.sets(0, MTIMECMP, 0x5_0000_0006)?;
    port.sets(1, MTIMECMP, 3)?;
    port.finds(0, MTIMECMP, 6, "its own")?;
    port.finds(0, MTIMECMP + 4, 5, "its own")?;
    port.finds(1, MTIMECMP + 4, 0, "its own")?;
    port.block.advance(36, 3);
    port.line(0, 29, false, "not yet for this one")?;
    port.line(1, 29, true, "for that one")
}

/// The choice: they are not there, and each access is counted.
fn encoder(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (count, at) in (0x1C0..0x1E8).step_by(4).enumerate() {
        port.writes(at, u32::MAX)?;
        port.reads(at, 0, "the encoder is not modelled")?;
        let strays = port.block.sio.off_map();
        held(strays == 2 * (count as u64 + 1), || {
            format!("{strays} accesses are counted")
        })?;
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
            (lane(4, 0, 27) | SIGNED, 0xFDEA_DBEE),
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

/// The choice: the bits that leave below come back above.
fn rotate(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for at in [INTERP0, INTERP1] {
        for (ctrl, wanted) in [
            (lane(8, 0, 31), 0xEFDE_ADBE),
            (lane(28, 4, 31), 0xEADB_EEF0),
            (lane(1, 31, 31), 0x8000_0000),
            (lane(8, 8, 31) | SIGNED, 0xEFDE_AD00),
        ] {
            port.lanes(at, [ctrl, ctrl], [0xDEAD_BEEF; 2], [0; 3])?;
            port.reads(at + ADD0, wanted, "turned to the right")?;
            port.reads(at + ADD1, wanted, "turned to the right")?;
        }
    }
    Ok(())
}

/// The choice: the bits that came back above are none that the mask left out.
fn overflow_rotate(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let ctrl = lane(4, 0, 7);
    port.lanes(INTERP0, [ctrl, ctrl], [0xFFF; 2], [0; 3])?;
    port.reads(INTERP0 + CTRL0, ctrl, "the lowest four bits do not count")
}

fn own(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (processor, number) in [(0, 50), (1, 90)] {
        port.tells(processor, INTERP0 + CTRL0, WHOLE)?;
        port.tells(processor, INTERP0 + ACCUM0, number)?;
    }
    for (processor, number) in [(0, 50), (1, 90)] {
        port.finds(processor, INTERP0 + PEEK, number, "its own interpolator")?;
        port.finds(processor, INTERP1 + PEEK, 0, "which is not the other one")?;
        port.tells(processor, INTERP1 + CTRL0, WHOLE)?;
        port.tells(processor, INTERP1 + ACCUM0, number + 1)?;
    }
    for (processor, number) in [(0, 51), (1, 91)] {
        port.finds(processor, INTERP1 + PEEK, number, "its own second one")?;
    }
    Ok(())
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for why in ["after a power-up", "after a reset"] {
        for processor in 0..2 {
            for at in [
                GPIO_OUT,
                GPIO_OUT + 4,
                GPIO_OE,
                GPIO_OE + 4,
                SPINLOCK_ST,
                DOORBELL_IN,
                PERI_NONSEC,
            ] {
                port.finds(processor, at, 0, why)?;
            }
            for (at, wanted) in [
                (RISCV_SOFTIRQ, 0),
                (MTIME_CTRL, 0xD),
                (MTIMECMP, u32::MAX),
                (MTIMECMP + 4, u32::MAX),
            ] {
                port.finds(processor, at, wanted, why)?;
            }
            for side in [Secure, NonSecure] {
                port.sees((processor, side), FIFO_ST, RDY, why)?;
            }
            for at in [INTERP0, INTERP1] {
                for register in (0..0x3C).step_by(4).filter(|at| !(POP..PEEK).contains(at)) {
                    port.finds(processor, at + register, 0, why)?;
                }
            }
            let lines = port.block.interrupts(processor);
            held(lines == 0, || format!("{why}: the lines are {lines:#x}"))?;
        }
        port.time(0, why)?;
        for at in (0x10..0x1C0).step_by(4).filter(|at| *at != PERI_NONSEC) {
            for from in [(0, Secure), (1, Secure), (0, NonSecure), (1, NonSecure)] {
                let _ = port.block.tell(from, at, W, 0x7FFF_FFFF);
                let _ = port.block.ask(from, at, W);
            }
        }
        port.writes(PERI_NONSEC, u32::MAX)?;
        port.block.advance(12, 1);
        port.block.reset();
    }
    Ok(())
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract = include_str!("../../../../profiles/rp2350-sio-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
