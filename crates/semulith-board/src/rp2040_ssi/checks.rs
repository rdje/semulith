//! The contract checks of the interface of the flash memory, realized (`MCU-RP2040.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::rp2040_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the interfaces that each break one of the contract's obligations.
//!
//! Most examinations take a divider of 2, and look at what went over the lines when a transfer is over.
//!
//! Where the data sheet leaves a point open, the examination holds the model to its own choice, which is not a
//! fact about the chip: the first line of each says so.
use super::tests::{controls, shape, Lines};
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::rp2040_bus::tests::Fault;

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-SSI-MAP-POS",
        obligation: "OB-SSI-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-SSI-MAP-NEG",
        obligation: "OB-SSI-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-SSI-ALIAS-POS",
        obligation: "OB-SSI-ALIAS",
        evidence: Evidence::Keeps(alias),
    },
    ContractCheck {
        id: "CHK-SSI-ALIAS-NEG",
        obligation: "OB-SSI-ALIAS",
        evidence: Evidence::Refuses(alias, Wrong::Bus(Fault::PlacesExchanged)),
    },
    ContractCheck {
        id: "CHK-SSI-ALIAS-READ-POS",
        obligation: "OB-SSI-ALIAS-READ",
        evidence: Evidence::Keeps(alias_read),
    },
    ContractCheck {
        id: "CHK-SSI-ALIAS-READ-NEG",
        obligation: "OB-SSI-ALIAS-READ",
        evidence: Evidence::Refuses(alias_read, Wrong::Bus(Fault::OtherPlacesReadZero)),
    },
    ContractCheck {
        id: "CHK-SSI-NARROW-WRITE-POS",
        obligation: "OB-SSI-NARROW-WRITE",
        evidence: Evidence::Keeps(narrow_write),
    },
    ContractCheck {
        id: "CHK-SSI-NARROW-WRITE-NEG",
        obligation: "OB-SSI-NARROW-WRITE",
        evidence: Evidence::Refuses(narrow_write, Wrong::Bus(Fault::NarrowWritesItsBytes)),
    },
    ContractCheck {
        id: "CHK-SSI-NARROW-READ-POS",
        obligation: "OB-SSI-NARROW-READ",
        evidence: Evidence::Keeps(narrow_read),
    },
    ContractCheck {
        id: "CHK-SSI-NARROW-READ-NEG",
        obligation: "OB-SSI-NARROW-READ",
        evidence: Evidence::Refuses(narrow_read, Wrong::Bus(Fault::NarrowReadsTheLowest)),
    },
    ContractCheck {
        id: "CHK-SSI-ACCESS-OTHER-POS",
        obligation: "OB-SSI-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-SSI-ACCESS-OTHER-NEG",
        obligation: "OB-SSI-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-SSI-RESERVED-POS",
        obligation: "OB-SSI-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-SSI-RESERVED-NEG",
        obligation: "OB-SSI-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-SSI-RESERVED-BITS-POS",
        obligation: "OB-SSI-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-SSI-RESERVED-BITS-NEG",
        obligation: "OB-SSI-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-SSI-READ-ONLY-POS",
        obligation: "OB-SSI-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-SSI-READ-ONLY-NEG",
        obligation: "OB-SSI-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-SSI-FRAME-POS",
        obligation: "OB-SSI-FRAME",
        evidence: Evidence::Keeps(frame),
    },
    ContractCheck {
        id: "CHK-SSI-FRAME-NEG",
        obligation: "OB-SSI-FRAME",
        evidence: Evidence::Refuses(frame, Wrong::LowestBitFirst),
    },
    ContractCheck {
        id: "CHK-SSI-FRAME-OLD-POS",
        obligation: "OB-SSI-FRAME-OLD",
        evidence: Evidence::Keeps(frame_old),
    },
    ContractCheck {
        id: "CHK-SSI-FRAME-OLD-NEG",
        obligation: "OB-SSI-FRAME-OLD",
        evidence: Evidence::Refuses(frame_old, Wrong::OldSizeCounts),
    },
    ContractCheck {
        id: "CHK-SSI-SHORT-FRAME-POS",
        obligation: "OB-SSI-SHORT-FRAME",
        evidence: Evidence::Keeps(short_frame),
    },
    ContractCheck {
        id: "CHK-SSI-SHORT-FRAME-NEG",
        obligation: "OB-SSI-SHORT-FRAME",
        evidence: Evidence::Refuses(short_frame, Wrong::ShortFramesHaveFour),
    },
    ContractCheck {
        id: "CHK-SSI-BAUD-POS",
        obligation: "OB-SSI-BAUD",
        evidence: Evidence::Keeps(baud),
    },
    ContractCheck {
        id: "CHK-SSI-BAUD-NEG",
        obligation: "OB-SSI-BAUD",
        evidence: Evidence::Refuses(baud, Wrong::DividerIsHalved),
    },
    ContractCheck {
        id: "CHK-SSI-BAUD-ODD-POS",
        obligation: "OB-SSI-BAUD-ODD",
        evidence: Evidence::Keeps(baud_odd),
    },
    ContractCheck {
        id: "CHK-SSI-BAUD-ODD-NEG",
        obligation: "OB-SSI-BAUD-ODD",
        evidence: Evidence::Refuses(baud_odd, Wrong::OddCounts),
    },
    ContractCheck {
        id: "CHK-SSI-BAUD-ZERO-POS",
        obligation: "OB-SSI-BAUD-ZERO",
        evidence: Evidence::Keeps(baud_zero),
    },
    ContractCheck {
        id: "CHK-SSI-BAUD-ZERO-NEG",
        obligation: "OB-SSI-BAUD-ZERO",
        evidence: Evidence::Refuses(baud_zero, Wrong::ZeroIsTwo),
    },
    ContractCheck {
        id: "CHK-SSI-MODE-POS",
        obligation: "OB-SSI-MODE",
        evidence: Evidence::Keeps(mode),
    },
    ContractCheck {
        id: "CHK-SSI-MODE-NEG",
        obligation: "OB-SSI-MODE",
        evidence: Evidence::Refuses(mode, Wrong::ModesExchanged),
    },
    ContractCheck {
        id: "CHK-SSI-START-NEEDS-POS",
        obligation: "OB-SSI-START-NEEDS",
        evidence: Evidence::Keeps(start_needs),
    },
    ContractCheck {
        id: "CHK-SSI-START-NEEDS-NEG",
        obligation: "OB-SSI-START-NEEDS",
        evidence: Evidence::Refuses(start_needs, Wrong::StartsUnselected),
    },
    ContractCheck {
        id: "CHK-SSI-START-POS",
        obligation: "OB-SSI-START",
        evidence: Evidence::Keeps(start),
    },
    ContractCheck {
        id: "CHK-SSI-START-NEG",
        obligation: "OB-SSI-START",
        evidence: Evidence::Refuses(start, Wrong::StartsAtOnce),
    },
    ContractCheck {
        id: "CHK-SSI-BUSY-POS",
        obligation: "OB-SSI-BUSY",
        evidence: Evidence::Keeps(busy),
    },
    ContractCheck {
        id: "CHK-SSI-BUSY-NEG",
        obligation: "OB-SSI-BUSY",
        evidence: Evidence::Refuses(busy, Wrong::BusyAtOnce),
    },
    ContractCheck {
        id: "CHK-SSI-BOTH-POS",
        obligation: "OB-SSI-BOTH",
        evidence: Evidence::Keeps(both),
    },
    ContractCheck {
        id: "CHK-SSI-BOTH-NEG",
        obligation: "OB-SSI-BOTH",
        evidence: Evidence::Refuses(both, Wrong::FirstModeHearsNothing),
    },
    ContractCheck {
        id: "CHK-SSI-SEND-ONLY-POS",
        obligation: "OB-SSI-SEND-ONLY",
        evidence: Evidence::Keeps(send_only),
    },
    ContractCheck {
        id: "CHK-SSI-SEND-ONLY-NEG",
        obligation: "OB-SSI-SEND-ONLY",
        evidence: Evidence::Refuses(send_only, Wrong::SecondModeHears),
    },
    ContractCheck {
        id: "CHK-SSI-RECEIVE-ONLY-POS",
        obligation: "OB-SSI-RECEIVE-ONLY",
        evidence: Evidence::Keeps(receive_only),
    },
    ContractCheck {
        id: "CHK-SSI-RECEIVE-ONLY-NEG",
        obligation: "OB-SSI-RECEIVE-ONLY",
        evidence: Evidence::Refuses(receive_only, Wrong::CountIsExact),
    },
    ContractCheck {
        id: "CHK-SSI-RECEIVE-DUMMY-POS",
        obligation: "OB-SSI-RECEIVE-DUMMY",
        evidence: Evidence::Keeps(receive_dummy),
    },
    ContractCheck {
        id: "CHK-SSI-RECEIVE-DUMMY-NEG",
        obligation: "OB-SSI-RECEIVE-DUMMY",
        evidence: Evidence::Refuses(receive_dummy, Wrong::TakesAWordForEach),
    },
    ContractCheck {
        id: "CHK-SSI-COMMAND-POS",
        obligation: "OB-SSI-COMMAND",
        evidence: Evidence::Keeps(command),
    },
    ContractCheck {
        id: "CHK-SSI-COMMAND-NEG",
        obligation: "OB-SSI-COMMAND",
        evidence: Evidence::Refuses(command, Wrong::HearsWhileItSends),
    },
    ContractCheck {
        id: "CHK-SSI-END-POS",
        obligation: "OB-SSI-END",
        evidence: Evidence::Keeps(end),
    },
    ContractCheck {
        id: "CHK-SSI-END-NEG",
        obligation: "OB-SSI-END",
        evidence: Evidence::Refuses(end, Wrong::EndsAfterOne),
    },
    ContractCheck {
        id: "CHK-SSI-SELECT-POS",
        obligation: "OB-SSI-SELECT",
        evidence: Evidence::Keeps(select),
    },
    ContractCheck {
        id: "CHK-SSI-SELECT-NEG",
        obligation: "OB-SSI-SELECT",
        evidence: Evidence::Refuses(select, Wrong::SelectsEachFrame),
    },
    ContractCheck {
        id: "CHK-SSI-TOGGLE-POS",
        obligation: "OB-SSI-TOGGLE",
        evidence: Evidence::Keeps(toggle),
    },
    ContractCheck {
        id: "CHK-SSI-TOGGLE-NEG",
        obligation: "OB-SSI-TOGGLE",
        evidence: Evidence::Refuses(toggle, Wrong::NeverToggles),
    },
    ContractCheck {
        id: "CHK-SSI-TOGGLE-TIME-POS",
        obligation: "OB-SSI-TOGGLE-TIME",
        evidence: Evidence::Keeps(toggle_time),
    },
    ContractCheck {
        id: "CHK-SSI-TOGGLE-TIME-NEG",
        obligation: "OB-SSI-TOGGLE-TIME",
        evidence: Evidence::Refuses(toggle_time, Wrong::ToggleTakesAClock),
    },
    ContractCheck {
        id: "CHK-SSI-IDLE-LEVEL-POS",
        obligation: "OB-SSI-IDLE-LEVEL",
        evidence: Evidence::Keeps(idle_level),
    },
    ContractCheck {
        id: "CHK-SSI-IDLE-LEVEL-NEG",
        obligation: "OB-SSI-IDLE-LEVEL",
        evidence: Evidence::Refuses(idle_level, Wrong::IdleIsHigh),
    },
    ContractCheck {
        id: "CHK-SSI-OFF-POS",
        obligation: "OB-SSI-OFF",
        evidence: Evidence::Keeps(off),
    },
    ContractCheck {
        id: "CHK-SSI-OFF-NEG",
        obligation: "OB-SSI-OFF",
        evidence: Evidence::Refuses(off, Wrong::OffKeepsTheQueues),
    },
    ContractCheck {
        id: "CHK-SSI-STOP-EARLY-POS",
        obligation: "OB-SSI-STOP-EARLY",
        evidence: Evidence::Keeps(stop_early),
    },
    ContractCheck {
        id: "CHK-SSI-STOP-EARLY-NEG",
        obligation: "OB-SSI-STOP-EARLY",
        evidence: Evidence::Refuses(stop_early, Wrong::OffWaitsForTheEnd),
    },
    ContractCheck {
        id: "CHK-SSI-SELECT-LATER-POS",
        obligation: "OB-SSI-SELECT-LATER",
        evidence: Evidence::Keeps(select_later),
    },
    ContractCheck {
        id: "CHK-SSI-SELECT-LATER-NEG",
        obligation: "OB-SSI-SELECT-LATER",
        evidence: Evidence::Refuses(select_later, Wrong::DeselectStops),
    },
    ContractCheck {
        id: "CHK-SSI-LOCKED-POS",
        obligation: "OB-SSI-LOCKED",
        evidence: Evidence::Keeps(locked),
    },
    ContractCheck {
        id: "CHK-SSI-LOCKED-NEG",
        obligation: "OB-SSI-LOCKED",
        evidence: Evidence::Refuses(locked, Wrong::WritesWhileOn),
    },
    ContractCheck {
        id: "CHK-SSI-DEPTH-POS",
        obligation: "OB-SSI-DEPTH",
        evidence: Evidence::Keeps(depth),
    },
    ContractCheck {
        id: "CHK-SSI-DEPTH-NEG",
        obligation: "OB-SSI-DEPTH",
        evidence: Evidence::Refuses(depth, Wrong::EightPlaces),
    },
    ContractCheck {
        id: "CHK-SSI-LEVELS-POS",
        obligation: "OB-SSI-LEVELS",
        evidence: Evidence::Keeps(levels),
    },
    ContractCheck {
        id: "CHK-SSI-LEVELS-NEG",
        obligation: "OB-SSI-LEVELS",
        evidence: Evidence::Refuses(levels, Wrong::LevelsExchanged),
    },
    ContractCheck {
        id: "CHK-SSI-STATUS-POS",
        obligation: "OB-SSI-STATUS",
        evidence: Evidence::Keeps(status),
    },
    ContractCheck {
        id: "CHK-SSI-STATUS-NEG",
        obligation: "OB-SSI-STATUS",
        evidence: Evidence::Refuses(status, Wrong::FlagsExchanged),
    },
    ContractCheck {
        id: "CHK-SSI-STATUS-RESET-POS",
        obligation: "OB-SSI-STATUS-RESET",
        evidence: Evidence::Keeps(status_reset),
    },
    ContractCheck {
        id: "CHK-SSI-STATUS-RESET-NEG",
        obligation: "OB-SSI-STATUS-RESET",
        evidence: Evidence::Refuses(status_reset, Wrong::StatusIsZeroWhileOff),
    },
    ContractCheck {
        id: "CHK-SSI-STATUS-ERRORS-POS",
        obligation: "OB-SSI-STATUS-ERRORS",
        evidence: Evidence::Keeps(status_errors),
    },
    ContractCheck {
        id: "CHK-SSI-STATUS-ERRORS-NEG",
        obligation: "OB-SSI-STATUS-ERRORS",
        evidence: Evidence::Refuses(status_errors, Wrong::ErrorsAreSet),
    },
    ContractCheck {
        id: "CHK-SSI-DATA-PLACES-POS",
        obligation: "OB-SSI-DATA-PLACES",
        evidence: Evidence::Keeps(data_places),
    },
    ContractCheck {
        id: "CHK-SSI-DATA-PLACES-NEG",
        obligation: "OB-SSI-DATA-PLACES",
        evidence: Evidence::Refuses(data_places, Wrong::OnePlaceAlone),
    },
    ContractCheck {
        id: "CHK-SSI-OFF-WRITE-POS",
        obligation: "OB-SSI-OFF-WRITE",
        evidence: Evidence::Keeps(off_write),
    },
    ContractCheck {
        id: "CHK-SSI-OFF-WRITE-NEG",
        obligation: "OB-SSI-OFF-WRITE",
        evidence: Evidence::Refuses(off_write, Wrong::OffWriteStays),
    },
    ContractCheck {
        id: "CHK-SSI-OFF-READ-POS",
        obligation: "OB-SSI-OFF-READ",
        evidence: Evidence::Keeps(off_read),
    },
    ContractCheck {
        id: "CHK-SSI-OFF-READ-NEG",
        obligation: "OB-SSI-OFF-READ",
        evidence: Evidence::Refuses(off_read, Wrong::OffReadIsQuiet),
    },
    ContractCheck {
        id: "CHK-SSI-FULL-POS",
        obligation: "OB-SSI-FULL",
        evidence: Evidence::Keeps(full),
    },
    ContractCheck {
        id: "CHK-SSI-FULL-NEG",
        obligation: "OB-SSI-FULL",
        evidence: Evidence::Refuses(full, Wrong::LastOneIsReplaced),
    },
    ContractCheck {
        id: "CHK-SSI-EMPTY-POS",
        obligation: "OB-SSI-EMPTY",
        evidence: Evidence::Keeps(empty),
    },
    ContractCheck {
        id: "CHK-SSI-EMPTY-NEG",
        obligation: "OB-SSI-EMPTY",
        evidence: Evidence::Refuses(empty, Wrong::LastOneAgain),
    },
    ContractCheck {
        id: "CHK-SSI-OVERRUN-POS",
        obligation: "OB-SSI-OVERRUN",
        evidence: Evidence::Keeps(overrun),
    },
    ContractCheck {
        id: "CHK-SSI-OVERRUN-NEG",
        obligation: "OB-SSI-OVERRUN",
        evidence: Evidence::Refuses(overrun, Wrong::OverrunReplaces),
    },
    ContractCheck {
        id: "CHK-SSI-SEND-LEVEL-POS",
        obligation: "OB-SSI-SEND-LEVEL",
        evidence: Evidence::Keeps(send_level),
    },
    ContractCheck {
        id: "CHK-SSI-SEND-LEVEL-NEG",
        obligation: "OB-SSI-SEND-LEVEL",
        evidence: Evidence::Refuses(send_level, Wrong::SendLevelIsBelow),
    },
    ContractCheck {
        id: "CHK-SSI-EMPTY-OFF-POS",
        obligation: "OB-SSI-EMPTY-OFF",
        evidence: Evidence::Keeps(empty_off),
    },
    ContractCheck {
        id: "CHK-SSI-EMPTY-OFF-NEG",
        obligation: "OB-SSI-EMPTY-OFF",
        evidence: Evidence::Refuses(empty_off, Wrong::InterruptsWhileOff),
    },
    ContractCheck {
        id: "CHK-SSI-RECEIVE-LEVEL-POS",
        obligation: "OB-SSI-RECEIVE-LEVEL",
        evidence: Evidence::Keeps(receive_level),
    },
    ContractCheck {
        id: "CHK-SSI-RECEIVE-LEVEL-NEG",
        obligation: "OB-SSI-RECEIVE-LEVEL",
        evidence: Evidence::Refuses(receive_level, Wrong::ReceiveLevelIsExact),
    },
    ContractCheck {
        id: "CHK-SSI-LEVEL-HIGH-POS",
        obligation: "OB-SSI-LEVEL-HIGH",
        evidence: Evidence::Keeps(level_high),
    },
    ContractCheck {
        id: "CHK-SSI-LEVEL-HIGH-NEG",
        obligation: "OB-SSI-LEVEL-HIGH",
        evidence: Evidence::Refuses(level_high, Wrong::LevelsHaveFourBits),
    },
    ContractCheck {
        id: "CHK-SSI-STAY-POS",
        obligation: "OB-SSI-STAY",
        evidence: Evidence::Keeps(stay),
    },
    ContractCheck {
        id: "CHK-SSI-STAY-NEG",
        obligation: "OB-SSI-STAY",
        evidence: Evidence::Refuses(stay, Wrong::OverrunGoesWithARead),
    },
    ContractCheck {
        id: "CHK-SSI-CLEAR-ONE-POS",
        obligation: "OB-SSI-CLEAR-ONE",
        evidence: Evidence::Keeps(clear_one),
    },
    ContractCheck {
        id: "CHK-SSI-CLEAR-ONE-NEG",
        obligation: "OB-SSI-CLEAR-ONE",
        evidence: Evidence::Refuses(clear_one, Wrong::EachClearsAll),
    },
    ContractCheck {
        id: "CHK-SSI-CLEAR-LEVELS-POS",
        obligation: "OB-SSI-CLEAR-LEVELS",
        evidence: Evidence::Keeps(clear_levels),
    },
    ContractCheck {
        id: "CHK-SSI-CLEAR-LEVELS-NEG",
        obligation: "OB-SSI-CLEAR-LEVELS",
        evidence: Evidence::Refuses(clear_levels, Wrong::ClearEmptiesTheQueue),
    },
    ContractCheck {
        id: "CHK-SSI-CLEAR-VALUE-POS",
        obligation: "OB-SSI-CLEAR-VALUE",
        evidence: Evidence::Keeps(clear_value),
    },
    ContractCheck {
        id: "CHK-SSI-CLEAR-VALUE-NEG",
        obligation: "OB-SSI-CLEAR-VALUE",
        evidence: Evidence::Refuses(clear_value, Wrong::ClearReadsZero),
    },
    ContractCheck {
        id: "CHK-SSI-MASK-POS",
        obligation: "OB-SSI-MASK",
        evidence: Evidence::Keeps(mask),
    },
    ContractCheck {
        id: "CHK-SSI-MASK-NEG",
        obligation: "OB-SSI-MASK",
        evidence: Evidence::Refuses(mask, Wrong::MaskIsIgnored),
    },
    ContractCheck {
        id: "CHK-SSI-CONTENTION-POS",
        obligation: "OB-SSI-CONTENTION",
        evidence: Evidence::Keeps(contention),
    },
    ContractCheck {
        id: "CHK-SSI-CONTENTION-NEG",
        obligation: "OB-SSI-CONTENTION",
        evidence: Evidence::Refuses(contention, Wrong::ContentionIsThere),
    },
    ContractCheck {
        id: "CHK-SSI-LANES-POS",
        obligation: "OB-SSI-LANES",
        evidence: Evidence::Keeps(lanes),
    },
    ContractCheck {
        id: "CHK-SSI-LANES-NEG",
        obligation: "OB-SSI-LANES",
        evidence: Evidence::Refuses(lanes, Wrong::TwoAndFourExchanged),
    },
    ContractCheck {
        id: "CHK-SSI-HEADER-POS",
        obligation: "OB-SSI-HEADER",
        evidence: Evidence::Keeps(header),
    },
    ContractCheck {
        id: "CHK-SSI-HEADER-NEG",
        obligation: "OB-SSI-HEADER",
        evidence: Evidence::Refuses(header, Wrong::InstructionHasEightBits),
    },
    ContractCheck {
        id: "CHK-SSI-HEADER-WAIT-POS",
        obligation: "OB-SSI-HEADER-WAIT",
        evidence: Evidence::Keeps(header_wait),
    },
    ContractCheck {
        id: "CHK-SSI-HEADER-WAIT-NEG",
        obligation: "OB-SSI-HEADER-WAIT",
        evidence: Evidence::Refuses(header_wait, Wrong::StartsWithTheFirstWord),
    },
    ContractCheck {
        id: "CHK-SSI-HEADER-LANES-POS",
        obligation: "OB-SSI-HEADER-LANES",
        evidence: Evidence::Keeps(header_lanes),
    },
    ContractCheck {
        id: "CHK-SSI-HEADER-LANES-NEG",
        obligation: "OB-SSI-HEADER-LANES",
        evidence: Evidence::Refuses(header_lanes, Wrong::AddressStaysOnOneLine),
    },
    ContractCheck {
        id: "CHK-SSI-LANES-RESERVED-POS",
        obligation: "OB-SSI-LANES-RESERVED",
        evidence: Evidence::Keeps(lanes_reserved),
    },
    ContractCheck {
        id: "CHK-SSI-LANES-RESERVED-NEG",
        obligation: "OB-SSI-LANES-RESERVED",
        evidence: Evidence::Refuses(lanes_reserved, Wrong::ReservedIsOneLine),
    },
    ContractCheck {
        id: "CHK-SSI-ADDRESS-WORDS-POS",
        obligation: "OB-SSI-ADDRESS-WORDS",
        evidence: Evidence::Keeps(address_words),
    },
    ContractCheck {
        id: "CHK-SSI-ADDRESS-WORDS-NEG",
        obligation: "OB-SSI-ADDRESS-WORDS",
        evidence: Evidence::Refuses(address_words, Wrong::LowWordFirst),
    },
    ContractCheck {
        id: "CHK-SSI-PAUSE-POS",
        obligation: "OB-SSI-PAUSE",
        evidence: Evidence::Keeps(pause),
    },
    ContractCheck {
        id: "CHK-SSI-PAUSE-NEG",
        obligation: "OB-SSI-PAUSE",
        evidence: Evidence::Refuses(pause, Wrong::PauseIsLonger),
    },
    ContractCheck {
        id: "CHK-SSI-FAST-READ-POS",
        obligation: "OB-SSI-FAST-READ",
        evidence: Evidence::Keeps(fast_read),
    },
    ContractCheck {
        id: "CHK-SSI-FAST-READ-NEG",
        obligation: "OB-SSI-FAST-READ",
        evidence: Evidence::Refuses(fast_read, Wrong::FastCountIsExact),
    },
    ContractCheck {
        id: "CHK-SSI-FAST-WRITE-POS",
        obligation: "OB-SSI-FAST-WRITE",
        evidence: Evidence::Keeps(fast_write),
    },
    ContractCheck {
        id: "CHK-SSI-FAST-WRITE-NEG",
        obligation: "OB-SSI-FAST-WRITE",
        evidence: Evidence::Refuses(fast_write, Wrong::WritePausesToo),
    },
    ContractCheck {
        id: "CHK-SSI-NO-HEADER-POS",
        obligation: "OB-SSI-NO-HEADER",
        evidence: Evidence::Keeps(no_header),
    },
    ContractCheck {
        id: "CHK-SSI-NO-HEADER-NEG",
        obligation: "OB-SSI-NO-HEADER",
        evidence: Evidence::Refuses(no_header, Wrong::DummyIsSent),
    },
    ContractCheck {
        id: "CHK-SSI-FULL-DUPLEX-POS",
        obligation: "OB-SSI-FULL-DUPLEX",
        evidence: Evidence::Keeps(full_duplex),
    },
    ContractCheck {
        id: "CHK-SSI-FULL-DUPLEX-NEG",
        obligation: "OB-SSI-FULL-DUPLEX",
        evidence: Evidence::Refuses(full_duplex, Wrong::FourthModeWrites),
    },
    ContractCheck {
        id: "CHK-SSI-OTHER-FORMATS-POS",
        obligation: "OB-SSI-OTHER-FORMATS",
        evidence: Evidence::Keeps(other_formats),
    },
    ContractCheck {
        id: "CHK-SSI-OTHER-FORMATS-NEG",
        obligation: "OB-SSI-OTHER-FORMATS",
        evidence: Evidence::Refuses(other_formats, Wrong::OtherFormatsRun),
    },
    ContractCheck {
        id: "CHK-SSI-FETCH-POS",
        obligation: "OB-SSI-FETCH",
        evidence: Evidence::Keeps(fetch),
    },
    ContractCheck {
        id: "CHK-SSI-FETCH-NEG",
        obligation: "OB-SSI-FETCH",
        evidence: Evidence::Refuses(fetch, Wrong::FetchForgetsTheAddress),
    },
    ContractCheck {
        id: "CHK-SSI-FETCH-APPEND-POS",
        obligation: "OB-SSI-FETCH-APPEND",
        evidence: Evidence::Keeps(fetch_append),
    },
    ContractCheck {
        id: "CHK-SSI-FETCH-APPEND-NEG",
        obligation: "OB-SSI-FETCH-APPEND",
        evidence: Evidence::Refuses(fetch_append, Wrong::CommandComesFirst),
    },
    ContractCheck {
        id: "CHK-SSI-FETCH-SWAP-POS",
        obligation: "OB-SSI-FETCH-SWAP",
        evidence: Evidence::Keeps(fetch_swap),
    },
    ContractCheck {
        id: "CHK-SSI-FETCH-SWAP-NEG",
        obligation: "OB-SSI-FETCH-SWAP",
        evidence: Evidence::Refuses(fetch_swap, Wrong::BytesAreNotSwapped),
    },
    ContractCheck {
        id: "CHK-SSI-FETCH-ONE-LINE-POS",
        obligation: "OB-SSI-FETCH-ONE-LINE",
        evidence: Evidence::Keeps(fetch_one_line),
    },
    ContractCheck {
        id: "CHK-SSI-FETCH-ONE-LINE-NEG",
        obligation: "OB-SSI-FETCH-ONE-LINE",
        evidence: Evidence::Refuses(fetch_one_line, Wrong::OneLineIsRefused),
    },
    ContractCheck {
        id: "CHK-SSI-FETCH-TIME-POS",
        obligation: "OB-SSI-FETCH-TIME",
        evidence: Evidence::Keeps(fetch_time),
    },
    ContractCheck {
        id: "CHK-SSI-FETCH-TIME-NEG",
        obligation: "OB-SSI-FETCH-TIME",
        evidence: Evidence::Refuses(fetch_time, Wrong::FetchIsAClockShort),
    },
    ContractCheck {
        id: "CHK-SSI-FETCH-OFF-POS",
        obligation: "OB-SSI-FETCH-OFF",
        evidence: Evidence::Keeps(fetch_off),
    },
    ContractCheck {
        id: "CHK-SSI-FETCH-OFF-NEG",
        obligation: "OB-SSI-FETCH-OFF",
        evidence: Evidence::Refuses(fetch_off, Wrong::OffFetchReadsOnes),
    },
    ContractCheck {
        id: "CHK-SSI-FETCH-COMMAND-POS",
        obligation: "OB-SSI-FETCH-COMMAND",
        evidence: Evidence::Keeps(fetch_command),
    },
    ContractCheck {
        id: "CHK-SSI-FETCH-COMMAND-NEG",
        obligation: "OB-SSI-FETCH-COMMAND",
        evidence: Evidence::Refuses(fetch_command, Wrong::ShortCommandIsTheHighHalf),
    },
    ContractCheck {
        id: "CHK-SSI-FETCH-FRAME-POS",
        obligation: "OB-SSI-FETCH-FRAME",
        evidence: Evidence::Keeps(fetch_frame),
    },
    ContractCheck {
        id: "CHK-SSI-FETCH-FRAME-NEG",
        obligation: "OB-SSI-FETCH-FRAME",
        evidence: Evidence::Refuses(fetch_frame, Wrong::ShortFramesStandLow),
    },
    ContractCheck {
        id: "CHK-SSI-DMA-POS",
        obligation: "OB-SSI-DMA",
        evidence: Evidence::Keeps(dma),
    },
    ContractCheck {
        id: "CHK-SSI-DMA-NEG",
        obligation: "OB-SSI-DMA",
        evidence: Evidence::Refuses(dma, Wrong::BurstsNeedAnEmptyQueue),
    },
    ContractCheck {
        id: "CHK-SSI-DMA-ENABLE-POS",
        obligation: "OB-SSI-DMA-ENABLE",
        evidence: Evidence::Keeps(dma_enable),
    },
    ContractCheck {
        id: "CHK-SSI-DMA-ENABLE-NEG",
        obligation: "OB-SSI-DMA-ENABLE",
        evidence: Evidence::Refuses(dma_enable, Wrong::AsksAlways),
    },
    ContractCheck {
        id: "CHK-SSI-DMA-LEVEL-POS",
        obligation: "OB-SSI-DMA-LEVEL",
        evidence: Evidence::Keeps(dma_level),
    },
    ContractCheck {
        id: "CHK-SSI-DMA-LEVEL-NEG",
        obligation: "OB-SSI-DMA-LEVEL",
        evidence: Evidence::Refuses(dma_level, Wrong::BurstIsOneLater),
    },
    ContractCheck {
        id: "CHK-SSI-DOUBLE-RATE-POS",
        obligation: "OB-SSI-DOUBLE-RATE",
        evidence: Evidence::Keeps(double_rate),
    },
    ContractCheck {
        id: "CHK-SSI-DOUBLE-RATE-NEG",
        obligation: "OB-SSI-DOUBLE-RATE",
        evidence: Evidence::Refuses(double_rate, Wrong::DoubleRateHalvesTheClocks),
    },
    ContractCheck {
        id: "CHK-SSI-SAMPLE-DELAY-POS",
        obligation: "OB-SSI-SAMPLE-DELAY",
        evidence: Evidence::Keeps(sample_delay),
    },
    ContractCheck {
        id: "CHK-SSI-SAMPLE-DELAY-NEG",
        obligation: "OB-SSI-SAMPLE-DELAY",
        evidence: Evidence::Refuses(sample_delay, Wrong::DelayTakesCycles),
    },
    ContractCheck {
        id: "CHK-SSI-LOOPBACK-POS",
        obligation: "OB-SSI-LOOPBACK",
        evidence: Evidence::Keeps(loopback),
    },
    ContractCheck {
        id: "CHK-SSI-LOOPBACK-NEG",
        obligation: "OB-SSI-LOOPBACK",
        evidence: Evidence::Refuses(loopback, Wrong::LoopIsIgnored),
    },
    ContractCheck {
        id: "CHK-SSI-IDENTITY-POS",
        obligation: "OB-SSI-IDENTITY",
        evidence: Evidence::Keeps(identity),
    },
    ContractCheck {
        id: "CHK-SSI-IDENTITY-NEG",
        obligation: "OB-SSI-IDENTITY",
        evidence: Evidence::Refuses(identity, Wrong::AnOlderVersion),
    },
    ContractCheck {
        id: "CHK-SSI-RESET-POS",
        obligation: "OB-SSI-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-SSI-RESET-NEG",
        obligation: "OB-SSI-RESET",
        evidence: Evidence::Refuses(reset, Wrong::LevelIsZeroAfterAReset),
    },
];

/// Bytes over one line, in the four transfer modes.
const BOTH: u32 = controls(8, 0, 0);
const SENDS: u32 = controls(8, 0, 1);
const RECEIVES: u32 = controls(8, 0, 2);
const COMMANDS: u32 = controls(8, 0, 3);
/// An instruction of eight bits and an address of 24 over one line.
const HEADER: u32 = shape(0, 0, 2, 24, 0);

impl Port {
    /// A block that is on, with the memory selected and a divider of 2.
    fn opened(wrong: Option<Wrong>, controls: u32, count: u32, shape: u32) -> Result<Self, String> {
        let mut port = Self::started(wrong);
        port.writes(CTRLR0, controls)?;
        port.writes(CTRLR1, count)?;
        port.writes(SPI_CTRLR0, shape)?;
        port.writes(BAUDR, 2)?;
        port.writes(SER, 1)?;
        port.writes(SSIENR, 1)?;
        Ok(port)
    }

    fn cycles(&mut self, count: u64) {
        (0..count).for_each(|_| self.block.cycle());
    }

    fn gives(&mut self, words: &[u32]) -> Result<(), String> {
        words.iter().try_for_each(|word| self.writes(DR0, *word))
    }

    /// Until no transfer is under way, and how many clocks it took.
    fn finishes(&mut self) -> Result<u32, String> {
        for clocks in 0..3_000 {
            self.cycles(2);
            if self.block.transfer.is_none() {
                return Ok(clocks);
            }
        }
        Err("the transfer does not end".to_owned())
    }

    /// Give words, and wait for the end.
    fn sends(&mut self, words: &[u32]) -> Result<u32, String> {
        self.gives(words)?;
        self.finishes()
    }

    /// What went over the lines from the bit `from` on: `count` bits over `lanes` lines.
    fn sent(
        &self,
        from: usize,
        count: usize,
        lanes: u32,
        wanted: Option<u64>,
    ) -> Result<(), String> {
        let bits = &self.block.lines.bits;
        held(bits.len() >= from + count, || {
            format!("only {} bits have passed", bits.len())
        })?;
        let part = &bits[from..from + count];
        let is_there = part.iter().all(|(lines, _)| *lines == lanes);
        held(is_there, || {
            format!("the bits from {from} on are not over {lanes} lines")
        })?;
        let number = Lines::number(part);
        held(number == wanted, || {
            format!("the bits from {from} on are {number:x?}, not {wanted:x?}")
        })
    }

    fn passed(&self, count: usize) -> Result<(), String> {
        let bits = self.block.lines.bits.len();
        held(bits == count, || {
            format!("{bits} bits have passed, not {count}")
        })
    }

    /// The memory answers with these bytes from now on.
    fn says(&mut self, bytes: &[u8]) {
        self.block.lines.says = Lines::saying(bytes).says;
    }

    fn is_level(&self, level: bool, why: &str) -> Result<(), String> {
        let last = self
            .block
            .lines
            .selects
            .last()
            .is_none_or(|(level, _)| *level);
        held(last == level, || format!("{why}: the select pin is {last}"))
    }

    fn requests(&self, wanted: [bool; 4], why: &str) -> Result<(), String> {
        let asks = self.block.requests();
        let found = [
            asks.receive,
            asks.receive_burst,
            asks.transmit,
            asks.transmit_burst,
        ];
        held(found == wanted, || {
            format!("{why}: it asks for {found:?}, not {wanted:?}")
        })
    }
}

fn takes(clocks: u32, wanted: u32) -> Result<(), String> {
    held(clocks == wanted, || {
        format!("it took {clocks} clocks, not {wanted}")
    })
}

fn is_fetched(answer: Option<(u32, u64)>, wanted: Option<(u32, u64)>) -> Result<(), String> {
    held(answer == wanted, || {
        format!("the fetch gives {answer:x?}, not {wanted:x?}")
    })
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let words = [
        (0x00, 0x0107_0043),
        (0x04, 0x1234),
        (0x0C, 5),
        (0x10, 1),
        (0x14, 0x4322),
        (0x18, 0x11),
        (0x1C, 0x22),
        (0x2C, 0x33),
        (0x4C, 2),
        (0x50, 0x44),
        (0x54, 0x55),
        (0xF0, 0x66),
        (0xF4, 0x7700_0218),
        (0xF8, 0x88),
    ];
    for (at, word) in words {
        port.writes(at, word)?;
    }
    for (at, word) in words {
        port.reads(at, word, "its own word")?;
    }
    port.writes(0x08, 1)?;
    port.reads(0x08, 1, "it is on")?;
    port.gives(&[7])?;
    port.reads(0x20, 1, "a word waits")?;
    port.reads(0x24, 0, "none has come")?;
    port.reads(0x28, 2, "the flags")?;
    port.reads(0x30, 1, "a cause that interrupts")?;
    port.reads(0x34, 1, "the causes")?;
    port.reads(0x60, 0, "no data")?;
    port.reads(0x44, 0, "no contention")?;
    port.reads(0x40, 1, "it clears one")?;
    port.reads(0x38, 0, "no overflow")?;
    port.reads(0x3C, 0, "no overrun")?;
    port.reads(0x48, 0, "nothing is left")?;
    port.reads(0x58, 0x5153_5049, "what it is")?;
    port.reads(0x5C, 0x3430_312A, "its version")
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

fn frame(wrong: Option<Wrong>) -> Result<(), String> {
    for (size, word) in [(4, 0xB), (8, 0xA3), (12, 0x5C3), (32, 0x8123_4567)] {
        let mut port = Port::opened(wrong, controls(size, 0, 0), 0, 0)?;
        port.says(&[0x9A, 0xBC, 0xDE, 0xF1]);
        takes(
            port.sends(&[word | u32::MAX.checked_shl(size).unwrap_or(0)])?,
            size,
        )?;
        port.sent(0, size as usize, 1, Some(word.into()))?;
        port.passed(size as usize)?;
        port.reads(
            DR0,
            0x9ABC_DEF1 >> (32 - size),
            "what came stands in the lowest bits",
        )?;
    }
    Ok(())
}

fn frame_old(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, BOTH | 0xF, 0, 0)?;
    takes(port.sends(&[0xA5])?, 8)
}

/// The choice: a frame has so many bits as it is told.
fn short_frame(wrong: Option<Wrong>) -> Result<(), String> {
    for size in 1..=3 {
        let mut port = Port::opened(wrong, controls(size, 0, 0), 0, 0)?;
        takes(port.sends(&[1])?, size)?;
        port.sent(0, size as usize, 1, Some(1))?;
    }
    Ok(())
}

fn baud(wrong: Option<Wrong>) -> Result<(), String> {
    for divider in [2, 4, 10, 1_000] {
        let mut port = Port::opened(wrong, BOTH, 0, 0)?;
        port.writes(SSIENR, 0)?;
        port.writes(BAUDR, divider)?;
        port.writes(SSIENR, 1)?;
        port.gives(&[1])?;
        port.cycles(9 * u64::from(divider) - 1);
        port.is_level(false, "a cycle before the last clock")?;
        port.cycles(1);
        port.is_level(true, "after it")?;
    }
    Ok(())
}

/// The choice: it counts as the even one below it.
fn baud_odd(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, BOTH, 0, 0)?;
    port.writes(SSIENR, 0)?;
    port.writes(BAUDR, 5)?;
    port.reads(BAUDR, 5, "it is kept")?;
    port.writes(SSIENR, 1)?;
    port.gives(&[1])?;
    port.cycles(9 * 4);
    port.is_level(true, "nine clocks of four cycles")
}

fn baud_zero(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, BOTH, 0, 0)?;
    port.writes(SSIENR, 0)?;
    port.writes(BAUDR, 0)?;
    port.writes(SSIENR, 1)?;
    port.gives(&[1])?;
    port.cycles(1_000);
    port.is_level(true, "without a clock")?;
    port.reads(TXFLR, 1, "the word waits")
}

fn mode(wrong: Option<Wrong>) -> Result<(), String> {
    for (bits, wanted) in [(0, 0), (SCPH, 1), (1 << 7, 2), (SCPH | 1 << 7, 3)] {
        let mut port = Port::opened(wrong, BOTH | bits, 0, 0)?;
        port.sends(&[1, 2])?;
        let modes = &port.block.lines.modes;
        held(*modes == [wanted], || {
            format!("{bits:#x} makes the modes {modes:?}")
        })?;
    }
    Ok(())
}

fn start_needs(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, BOTH, 0, 0)?;
    port.writes(SER, 0)?;
    port.cycles(10);
    port.is_level(true, "without a word")?;
    port.gives(&[0xA5])?;
    port.cycles(10);
    port.is_level(true, "without a memory")?;
    port.writes(SER, 1)?;
    port.cycles(2);
    port.is_level(false, "with both")
}

/// The choice: with the next edge of a clock that has run since the block was turned on.
fn start(wrong: Option<Wrong>) -> Result<(), String> {
    for waits in 0..4 {
        let mut port = Port::opened(wrong, BOTH, 0, 0)?;
        port.writes(SSIENR, 0)?;
        port.writes(BAUDR, 4)?;
        port.writes(SSIENR, 1)?;
        port.cycles(waits);
        port.gives(&[1])?;
        port.cycles(3 - waits);
        port.is_level(true, "before the edge")?;
        port.cycles(1);
        port.is_level(false, "with it")?;
    }
    Ok(())
}

fn busy(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, BOTH, 0, 0)?;
    port.gives(&[1])?;
    port.reads(SR, TFNF, "a word waits")?;
    port.cycles(2);
    port.reads(SR, TFNF | TFE | BUSY, "it goes out")?;
    port.cycles(15);
    port.reads(SR, TFNF | TFE | BUSY, "a cycle before the end")?;
    port.cycles(1);
    port.reads(SR, TFNF | TFE | RFNE, "it is over")
}

fn both(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, BOTH, 7, 0)?;
    port.says(&[0x11, 0x22, 0x33]);
    port.sends(&[0xAA, 0xBB, 0xCC])?;
    port.sent(0, 24, 1, Some(0xAA_BBCC))?;
    port.passed(24)?;
    port.reads(RXFLR, 3, "one for each")?;
    port.reads(DR0, 0x11, "the first one")?;
    port.reads(DR0, 0x22, "the second one")?;
    port.reads(DR0, 0x33, "the third one")
}

fn send_only(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, SENDS, 7, 0)?;
    port.sends(&[0xAA, 0xBB])?;
    port.sent(0, 16, 1, Some(0xAABB))?;
    port.passed(16)?;
    port.reads(RXFLR, 0, "nothing is kept")
}

fn receive_only(wrong: Option<Wrong>) -> Result<(), String> {
    for count in [0, 1, 6] {
        let mut port = Port::opened(wrong, RECEIVES, count, 0)?;
        port.says(&[0x11, 0x22]);
        takes(port.sends(&[0xFF])?, 8 * (count + 1))?;
        port.reads(RXFLR, count + 1, "one more than CTRLR1")?;
        port.reads(DR0, 0x11, "the first one")?;
    }
    Ok(())
}

fn receive_dummy(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, RECEIVES, 3, 0)?;
    port.gives(&[0xFF, 0xFF, 0xFF])?;
    port.finishes()?;
    port.reads(TXFLR, 2, "one word is gone")?;
    port.reads(RXFLR, 4, "four frames have come")?;
    let bits = &port.block.lines.bits;
    held(bits.iter().all(|(_, level)| *level == Some(false)), || {
        "the word goes out".to_owned()
    })
}

fn command(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, COMMANDS, 1, 0)?;
    port.says(&[1, 2, 3, 0x44, 0x55]);
    takes(port.sends(&[0x9F, 0, 0xFF])?, 40)?;
    port.sent(0, 24, 1, Some(0x9F_00FF))?;
    port.reads(RXFLR, 2, "one more than CTRLR1")?;
    port.reads(DR0, 0x44, "the first byte behind the command")?;
    port.reads(DR0, 0x55, "the second one")
}

fn end(wrong: Option<Wrong>) -> Result<(), String> {
    for how in [BOTH, SENDS] {
        let mut port = Port::opened(wrong, how, 0, 0)?;
        port.gives(&[1, 2, 3])?;
        port.cycles(2 * 9);
        port.is_level(false, "words are left")?;
        port.gives(&[4])?;
        port.finishes()?;
        port.passed(32)?;
        let changes = port.block.lines.selects.len();
        held(changes == 2, || {
            format!("the select pin moved {changes} times")
        })?;
    }
    Ok(())
}

fn select(wrong: Option<Wrong>) -> Result<(), String> {
    for how in [BOTH, BOTH | SCPH, COMMANDS, controls(8, 2, 1)] {
        let mut port = Port::opened(wrong, how, 1, HEADER)?;
        port.is_level(true, "at rest")?;
        port.sends(&[1, 2, 3, 4, 5])?;
        let lines = &port.block.lines;
        let wanted = [(false, 0), (true, lines.bits.len())];
        held(lines.selects == wanted, || {
            format!("the select pin: {:?}", lines.selects)
        })?;
    }
    Ok(())
}

fn toggle(wrong: Option<Wrong>) -> Result<(), String> {
    for (how, moves) in [
        (BOTH | SSTE, 6),
        (BOTH | SSTE | SCPH, 2),
        (COMMANDS | SSTE, 8),
    ] {
        let mut port = Port::opened(wrong, how, 0, 0)?;
        port.sends(&[1, 2, 3])?;
        let selects = &port.block.lines.selects;
        held(selects.len() == moves, || {
            format!("{how:#x}: the select pin: {selects:?}")
        })?;
        held(selects.iter().all(|(_, bits)| bits % 8 == 0), || {
            "within a frame".to_owned()
        })?;
    }
    Ok(())
}

/// The choice: no time passes.
fn toggle_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, BOTH | SSTE, 0, 0)?;
    takes(port.sends(&[1, 2, 3])?, 24)
}

/// The choice: it is low.
fn idle_level(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, COMMANDS, 1, 0)?;
    port.sends(&[0xFF])?;
    port.sent(0, 8, 1, Some(0xFF))?;
    port.sent(8, 16, 1, Some(0))
}

fn off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, BOTH, 0, 0)?;
    port.sends(&[1])?;
    port.writes(SER, 0)?;
    port.gives(&[2, 3])?;
    port.reads(TXFLR, 2, "two words wait")?;
    port.reads(RXFLR, 1, "one has come")?;
    port.writes(SSIENR, 0)?;
    port.reads(TXFLR, 0, "the words are gone")?;
    port.reads(RXFLR, 0, "what came is gone")?;
    port.writes(SER, 1)?;
    port.writes(SSIENR, 1)?;
    port.cycles(100);
    port.passed(8)
}

/// The choice: it ends at once.
fn stop_early(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, BOTH, 0, 0)?;
    port.gives(&[1, 2])?;
    port.cycles(20);
    port.writes(SSIENR, 0)?;
    port.reads(SR, TFE | TFNF, "nothing is under way")?;
    port.cycles(1);
    port.is_level(true, "the memory is let go")?;
    port.cycles(40);
    port.passed(8)
}

/// The choice: it goes on to its end.
fn select_later(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, BOTH, 0, 0)?;
    port.gives(&[1, 2])?;
    port.cycles(8);
    port.writes(SER, 0)?;
    port.finishes()?;
    port.passed(16)?;
    port.gives(&[3])?;
    port.cycles(100);
    port.passed(16)
}

/// The choice: it is ignored and counted, but for the registers that the data sheet's flow writes later.
fn locked(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(SSIENR, 1)?;
    let describes = [CTRLR0, CTRLR1, MWCR, BAUDR, RX_SAMPLE_DLY, TXD_DRIVE_EDGE];
    for at in describes {
        port.writes(at, 1)?;
        port.reads(at, 0, "it is locked")?;
    }
    port.writes(SPI_CTRLR0, 1)?;
    port.reads(SPI_CTRLR0, 0x0300_0000, "it is locked too")?;
    let locked = port.block.notes().locked;
    held(locked == 7, || format!("{locked} writes are counted"))?;
    for at in [SER, TXFTLR, RXFTLR, IMR, DMACR, DMATDLR, DMARDLR] {
        port.writes(at, 1)?;
        port.reads(at, 1, "it is not")?;
    }
    Ok(())
}

fn depth(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, BOTH, 0, 0)?;
    port.writes(SER, 0)?;
    port.gives(&[7; 16])?;
    port.reads(TXFLR, 16, "all have room")?;
    port.reads(RISR, 0, "none is lost")?;
    port.writes(SER, 1)?;
    port.finishes()?;
    port.reads(RXFLR, 16, "and all answers")?;
    port.reads(RISR, RXF | TXE, "no answer is lost")
}

fn levels(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, BOTH, 0, 0)?;
    port.sends(&[1, 2])?;
    port.writes(SER, 0)?;
    port.gives(&[3])?;
    port.reads(TXFLR, 1, "one waits")?;
    port.reads(RXFLR, 2, "two have come")?;
    port.reads(DR0, 0xFF, "one of them")?;
    port.reads(RXFLR, 1, "one is left")
}

fn status(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, BOTH, 0, 0)?;
    port.reads(SR, TFE | TFNF, "both are empty")?;
    port.writes(SER, 0)?;
    port.gives(&[1; 15])?;
    port.reads(SR, TFNF, "room for one")?;
    port.gives(&[1])?;
    port.reads(SR, 0, "no room")?;
    port.writes(SER, 1)?;
    port.finishes()?;
    port.reads(SR, TFE | TFNF | RFNE | RFF, "all have come")?;
    port.reads(DR0, 0xFF, "one of them")?;
    port.reads(SR, TFE | TFNF | RFNE, "some are left")
}

/// The choice: they are set.
fn status_reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(SR, TFE | TFNF, "after a reset")
}

/// The choice: they read 0.
fn status_errors(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, BOTH, 0, 0)?;
    port.sends(&[1; 16])?;
    port.sends(&[1])?;
    port.reads(SR, TFE | TFNF | RFNE | RFF, "after an overrun")
}

fn data_places(wrong: Option<Wrong>) -> Result<(), String> {
    for place in 0..36 {
        let mut port = Port::opened(wrong, BOTH, 0, 0)?;
        port.says(&[0x5A]);
        port.writes(0x60 + 4 * place, 0xA5)?;
        port.finishes()?;
        port.sent(0, 8, 1, Some(0xA5))?;
        port.reads(0x60 + 4 * place, 0x5A, "the answer")?;
        port.reads(RXFLR, 0, "it is taken")?;
    }
    Ok(())
}

/// The choice: it is lost, and counted.
fn off_write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, BOTH, 0, 0)?;
    port.writes(SSIENR, 0)?;
    port.gives(&[1])?;
    port.reads(TXFLR, 0, "while it is off")?;
    port.writes(SSIENR, 1)?;
    port.reads(TXFLR, 0, "when it is on again")?;
    port.reads(RISR, TXE, "no overflow")?;
    let lost = port.block.notes().lost;
    held(lost == 1, || format!("{lost} words are counted"))
}

/// The choice: it is one of an empty queue.
fn off_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(DR0, 0, "there is nothing")?;
    port.reads(RISR, RXU, "and that is a cause")
}

fn full(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, BOTH, 0, 0)?;
    port.writes(SER, 0)?;
    let words: Vec<u32> = (0..18).collect();
    port.gives(&words)?;
    port.reads(TXFLR, 16, "sixteen have room")?;
    port.reads(RISR, TXO, "two are lost")?;
    let lost = port.block.notes().lost;
    held(lost == 2, || format!("{lost} words are counted"))?;
    port.writes(SER, 1)?;
    port.finishes()?;
    port.sent(120, 8, 1, Some(15))
}

fn empty(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, BOTH, 0, 0)?;
    port.says(&[0x77]);
    port.sends(&[1])?;
    port.reads(DR0, 0x77, "what came")?;
    port.reads(RISR, TXE, "no cause")?;
    port.reads(DR0, 0, "nothing is left")?;
    port.reads(RISR, TXE | RXU, "and that is a cause")
}

fn overrun(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, RECEIVES, 16, 0)?;
    let bytes: Vec<u8> = (1..=17).collect();
    port.says(&bytes);
    port.sends(&[1])?;
    port.reads(RXFLR, 16, "sixteen have room")?;
    port.reads(RISR, TXE | RXF | RXO, "one is lost")?;
    for byte in 1..=16 {
        port.reads(DR0, byte, "those that came first")?;
    }
    Ok(())
}

fn send_level(wrong: Option<Wrong>) -> Result<(), String> {
    for level in [0, 1, 7, 15] {
        let mut port = Port::opened(wrong, BOTH, 0, 0)?;
        port.writes(SER, 0)?;
        port.writes(TXFTLR, level)?;
        for count in 0..=16 {
            let wanted = if count <= level { TXE } else { 0 };
            port.reads(RISR, wanted, "so many words wait")?;
            port.gives(&[1])?;
        }
    }
    Ok(())
}

/// The choice: it is not.
fn empty_off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(RISR, 0, "after a reset")?;
    port.writes(SSIENR, 1)?;
    port.reads(RISR, TXE, "while it is on")?;
    port.writes(SSIENR, 0)?;
    port.reads(RISR, 0, "when it is off again")
}

fn receive_level(wrong: Option<Wrong>) -> Result<(), String> {
    for level in [0, 1, 7, 15] {
        let mut port = Port::opened(wrong, BOTH, 0, 0)?;
        port.writes(RXFTLR, level)?;
        for count in 0..=16 {
            let wanted = if count > level { TXE | RXF } else { TXE };
            port.reads(RISR, wanted, "so many words have come")?;
            if count < 16 {
                port.sends(&[1])?;
            }
        }
        for count in (0..16).rev() {
            port.reads(DR0, 0xFF, "one of them")?;
            let wanted = if count > level { TXE | RXF } else { TXE };
            port.reads(RISR, wanted, "so many are left")?;
        }
    }
    Ok(())
}

/// The choice: it is compared like the others.
fn level_high(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, BOTH, 0, 0)?;
    port.writes(SER, 0)?;
    port.writes(TXFTLR, 16)?;
    port.writes(RXFTLR, 16)?;
    port.gives(&[1; 16])?;
    port.reads(RISR, TXE, "a full queue is not above 16")?;
    port.writes(SER, 1)?;
    port.finishes()?;
    port.reads(RISR, TXE, "and nothing is above 16 here")
}

/// A block with all three causes that stay.
fn with_causes(wrong: Option<Wrong>) -> Result<Port, String> {
    let mut port = Port::opened(wrong, RECEIVES, 16, 0)?;
    port.reads(DR0, 0, "nothing has come")?;
    port.sends(&[1])?;
    port.writes(SER, 0)?;
    port.gives(&[1; 17])?;
    port.reads(RISR, RXF | RXO | RXU | TXO, "all of them")?;
    Ok(port)
}

fn stay(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = with_causes(wrong)?;
    port.writes(RISR, 0)?;
    for _ in 0..16 {
        port.reads(DR0, 0xFF, "what came")?;
    }
    port.reads(RISR, RXO | RXU | TXO, "the queue is empty")?;
    port.writes(SER, 1)?;
    port.finishes()?;
    port.reads(RISR, RXO | RXU | TXO | RXF, "and the other one has room")
}

fn clear_one(wrong: Option<Wrong>) -> Result<(), String> {
    let all = RXO | RXU | TXO;
    for (at, clears) in [
        (TXOICR, TXO),
        (RXOICR, RXO),
        (RXUICR, RXU),
        (MSTICR, 0),
        (ICR, all),
    ] {
        let mut port = with_causes(wrong)?;
        port.block.read(at);
        port.reads(RISR, RXF | all & !clears, "what is left")?;
    }
    Ok(())
}

/// The choice: it leaves them.
fn clear_levels(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, BOTH, 0, 0)?;
    port.sends(&[1])?;
    port.reads(RISR, TXE | RXF, "both of them")?;
    port.block.read(ICR);
    port.reads(RISR, TXE | RXF, "both are still there")
}

/// The choice: 1 if there was a cause to clear.
fn clear_value(wrong: Option<Wrong>) -> Result<(), String> {
    for at in [TXOICR, RXOICR, RXUICR, ICR] {
        let mut port = with_causes(wrong)?;
        port.reads(at, 1, "there was one")?;
        port.reads(at, 0, "it is cleared")?;
    }
    Ok(())
}

fn mask(wrong: Option<Wrong>) -> Result<(), String> {
    for enabled in [TXO, RXU, RXO, RXF] {
        let mut port = with_causes(wrong)?;
        let asks = |port: &Port, wanted: bool| {
            held(port.block.is_requested() == wanted, || {
                format!("{enabled:#x}: not {wanted}")
            })
        };
        port.reads(ISR, 0, "none is enabled")?;
        asks(&port, false)?;
        port.writes(IMR, enabled)?;
        port.reads(ISR, enabled, "one is")?;
        asks(&port, true)?;
        port.writes(IMR, TXE)?;
        port.reads(ISR, 0, "one that is not there")?;
        asks(&port, false)?;
    }
    Ok(())
}

fn contention(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, BOTH, 0, 0)?;
    port.writes(IMR, 0x3F)?;
    port.sends(&[1])?;
    port.reads(RISR, TXE | RXF, "no other master")?;
    port.reads(MSTICR, 0, "nothing to clear")
}

fn lanes(wrong: Option<Wrong>) -> Result<(), String> {
    for (fast, lines) in [(1, 2), (2, 4)] {
        let mut port = Port::opened(wrong, controls(8, fast, 1), 0, shape(0, 0, 0, 0, 2))?;
        takes(port.sends(&[0xA5, 0x3C])?, 16 / lines)?;
        port.sent(0, 16, lines, Some(0xA53C))?;
        port.reads(RXFLR, 0, "nothing comes meanwhile")?;
        let mut port = Port::opened(wrong, controls(8, fast, 2), 1, shape(0, 1, 0, 0, 2))?;
        port.says(&[0, 0x96, 0x5A]);
        port.block.lines.says.drain(..(8 - lines) as usize);
        port.sends(&[0])?;
        port.sent(lines as usize, 16, lines, None)?;
        port.reads(DR0, 0x96, "the first frame")?;
        port.reads(DR0, 0x5A, "the second one")?;
    }
    Ok(())
}

fn header(wrong: Option<Wrong>) -> Result<(), String> {
    for (code, bits, word) in [(1, 4, 0xB), (2, 8, 0x9B), (3, 16, 0x789B)] {
        for address in [4, 24, 32, 60] {
            let how = shape(0, 0, code, address, 0);
            let mut port = Port::opened(wrong, controls(32, 2, 1), 0, how)?;
            let high = u32::from(address > 32);
            let words = [0x1234_789B, 0x0FED_CBA9, 0x8765_4321, 0x5555_AAAA];
            let count = if high == 1 { 4 } else { 3 };
            port.sends(&words[..count])?;
            port.sent(0, bits, 1, Some(word))?;
            let whole = if high == 1 {
                0x0FED_CBA9_8765_4321
            } else {
                0x0FED_CBA9
            };
            let address = address as usize;
            port.sent(bits, address, 1, Some(whole & (u64::MAX >> (64 - address))))?;
            port.sent(bits + address, 32, 4, Some(words[count - 1].into()))?;
            port.passed(bits + address + 32)?;
        }
    }
    Ok(())
}

fn header_wait(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, controls(8, 2, 2), 0, HEADER)?;
    for word in [0x6B, 1, 2] {
        port.gives(&[word])?;
        port.cycles(10);
        port.is_level(true, "a part of the address is missing")?;
        port.reads(SR, TFNF, "nothing is under way")?;
    }
    port.gives(&[3])?;
    port.cycles(2);
    port.is_level(false, "it is whole")
}

fn header_lanes(wrong: Option<Wrong>) -> Result<(), String> {
    for (fast, lines) in [(1, 2), (2, 4)] {
        for (code, first, second) in [(0, 1, 1), (1, 1, lines), (2, lines, lines)] {
            let mut port = Port::opened(wrong, controls(8, fast, 1), 0, shape(0, 0, 2, 24, code))?;
            port.sends(&[0x32, 1, 2, 3, 4])?;
            port.sent(0, 8, first, Some(0x32))?;
            port.sent(8, 24, second, Some(0x01_0203))?;
            port.sent(32, 8, lines, Some(4))?;
        }
    }
    Ok(())
}

/// The choice: it is the value 2.
fn lanes_reserved(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, controls(8, 2, 1), 0, shape(0, 0, 2, 8, 3))?;
    port.sends(&[0x32, 1])?;
    port.sent(0, 16, 4, Some(0x3201))
}

/// The choice: the first word has the highest bits, and only the lowest bits of all of them count.
fn address_words(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, controls(8, 1, 1), 0, HEADER)?;
    port.sends(&[0x32, 0x12, 0x34, 0x56])?;
    port.sent(8, 24, 1, Some(0x12_3456))?;
    let mut port = Port::opened(wrong, controls(8, 1, 1), 0, shape(0, 0, 2, 20, 0))?;
    port.sends(&[0x32, 0x12, 0x34, 0x56])?;
    port.sent(8, 20, 1, Some(0x2_3456))
}

fn pause(wrong: Option<Wrong>) -> Result<(), String> {
    for (fast, lines) in [(1, 2), (2, 4)] {
        for waits in [0, 1, 6, 31] {
            let how = shape(0, waits, 2, 24, 0);
            let mut port = Port::opened(wrong, controls(8, fast, 2), 0, how)?;
            takes(port.sends(&[0x6B, 0, 0, 0])?, 32 + waits + 8 / lines)?;
            port.sent(32, (waits * lines + 8) as usize, lines, None)?;
        }
    }
    Ok(())
}

fn fast_read(wrong: Option<Wrong>) -> Result<(), String> {
    for count in [0, 1, 9] {
        let mut port = Port::opened(wrong, controls(32, 2, 2), count, shape(0, 4, 2, 24, 1))?;
        takes(port.sends(&[0xEB, 0x100])?, 8 + 6 + 4 + 8 * (count + 1))?;
        port.reads(RXFLR, count + 1, "one more than CTRLR1")?;
    }
    Ok(())
}

fn fast_write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, controls(8, 2, 1), 0, shape(0, 9, 2, 24, 0))?;
    takes(port.sends(&[0x32, 0, 1, 0, 0xAB, 0xCD, 0xEF])?, 32 + 6)?;
    port.sent(32, 24, 4, Some(0xAB_CDEF))?;
    port.passed(56)?;
    // an instruction alone
    let mut port = Port::opened(wrong, controls(8, 2, 1), 0, shape(0, 9, 2, 0, 2))?;
    takes(port.sends(&[0x06])?, 2)?;
    port.passed(8)
}

fn no_header(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, controls(8, 2, 2), 1, shape(0, 3, 0, 0, 0))?;
    port.sends(&[0xA5])?;
    port.sent(0, 12 + 16, 4, None)?;
    port.passed(12 + 16)?;
    port.reads(TXFLR, 0, "the word is gone")
}

/// The choice: the first mode is the second, and the fourth is the third.
fn full_duplex(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, controls(8, 2, 3), 1, shape(0, 2, 2, 24, 1))?;
    takes(port.sends(&[0xEB, 0, 0, 0])?, 8 + 6 + 2 + 4)?;
    port.reads(RXFLR, 2, "it reads")?;
    let mut port = Port::opened(wrong, controls(8, 2, 0), 1, shape(0, 2, 2, 24, 1))?;
    takes(port.sends(&[0x32, 0, 0, 0, 1])?, 8 + 6 + 2)?;
    port.reads(RXFLR, 0, "it writes")
}

/// The choice: nothing begins, the queue is emptied, and it is counted.
fn other_formats(wrong: Option<Wrong>) -> Result<(), String> {
    for how in [
        BOTH | 1 << FRF,
        BOTH | 2 << FRF,
        COMMANDS | 1 << FRF,
        controls(8, 3, 2),
    ] {
        let mut port = Port::opened(wrong, how, 0, 0)?;
        port.gives(&[1, 2])?;
        port.cycles(100);
        port.passed(0)?;
        port.is_level(true, "nothing begins")?;
        port.reads(SR, TFE | TFNF, "the queue is empty")?;
        let formats = port.block.notes().formats;
        held(formats == 1, || format!("{formats} transfers are counted"))?;
        held(port.block.fetch(0).is_none(), || {
            "a fetch is answered".to_owned()
        })?;
    }
    Ok(())
}

fn fetch(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, controls(32, 2, 3), 5, shape(0xEB, 6, 2, 24, 1))?;
    port.block.fetch(0x10AB_CDEC);
    port.sent(0, 8, 1, Some(0xEB))?;
    port.sent(8, 24, 4, Some(0xAB_CDEC))?;
    port.sent(32, 24 + 32, 4, None)?;
    port.passed(32 + 24 + 32)?;
    port.is_level(true, "it is over")?;
    port.reads(RXFLR, 0, "the queue has nothing of it")?;
    port.reads(TXFLR, 0, "nor the other one")
}

fn fetch_append(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, controls(32, 2, 3), 0, shape(0xA0, 4, 0, 32, 2))?;
    port.block.fetch(0x10AB_CDEC);
    port.sent(0, 32, 4, Some(0xABCD_ECA0))?;
    port.passed(32 + 16 + 32)
}

fn fetch_swap(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, controls(32, 2, 2), 0, shape(0xEB, 0, 2, 24, 1))?;
    port.says(&[0, 0, 0, 0, 0x11, 0x22, 0x33, 0x44]);
    let word = port.block.fetch(0).map(|(word, _)| word);
    held(word == Some(0x4433_2211), || {
        format!("the window gives {word:x?}")
    })?;
    port.says(&[0, 0, 0, 0, 0x11, 0x22, 0x33, 0x44]);
    port.sends(&[0xEB, 0])?;
    port.reads(DR0, 0x1122_3344, "the queue has it as it came")
}

/// The choice: it works.
fn fetch_one_line(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, controls(32, 0, 3), 0, shape(3, 0, 2, 24, 0))?;
    port.says(&[0, 0, 0, 0, 1, 2, 3, 4]);
    is_fetched(port.block.fetch(0x1234), Some((0x0403_0201, 2 * 65)))?;
    port.sent(0, 32, 1, Some(0x0300_1234))
}

/// The choice: a clock and its own, after a transfer that is under way.
fn fetch_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, controls(32, 2, 3), 0, shape(0xEB, 6, 2, 24, 1))?;
    is_fetched(
        port.block.fetch(0),
        Some((u32::MAX, 2 * (1 + 8 + 6 + 6 + 8))),
    )?;
    port.gives(&[0xEB, 0])?;
    // the first clock, and three cycles of 28 clocks
    port.cycles(5);
    is_fetched(port.block.fetch(0), Some((u32::MAX, 53 + 2 * 29)))?;
    port.reads(RXFLR, 1, "the other one is whole")
}

/// The choice: it has no answer.
fn fetch_off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, controls(32, 2, 3), 0, shape(0xEB, 6, 2, 24, 1))?;
    port.writes(SSIENR, 0)?;
    is_fetched(port.block.fetch(0), None)?;
    port.writes(BAUDR, 1)?;
    port.writes(SSIENR, 1)?;
    is_fetched(port.block.fetch(0), None)?;
    port.passed(0)
}

/// The choice: the lowest four bits, or eight zeros before all of them.
fn fetch_command(wrong: Option<Wrong>) -> Result<(), String> {
    for (code, bits, wanted) in [(1, 4, 0xB), (3, 16, 0x00EB)] {
        let mut port = Port::opened(wrong, controls(32, 2, 3), 0, shape(0xEB, 0, code, 24, 0))?;
        port.block.fetch(0x12_3456);
        port.sent(0, bits, 1, Some(wanted))?;
        port.sent(bits, 24, 1, Some(0x12_3456))?;
    }
    Ok(())
}

/// The choice: at the upper end, and zeros below.
fn fetch_frame(wrong: Option<Wrong>) -> Result<(), String> {
    for (size, wanted) in [(8, 0x1100_0000), (16, 0x2211_0000), (32, 0x4433_2211)] {
        let mut port = Port::opened(wrong, controls(size, 2, 3), 0, shape(0xEB, 0, 2, 24, 0))?;
        port.says(&[0, 0, 0, 0, 0x11, 0x22, 0x33, 0x44]);
        let word = port.block.fetch(0x12_3456).map(|(word, _)| word);
        held(word == Some(wanted), || {
            format!("a frame of {size} bits gives {word:x?}, not {wanted:#x}")
        })?;
        port.sent(32, size as usize, 4, None)?;
    }
    Ok(())
}

fn dma(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, RECEIVES, 0, 0)?;
    port.writes(DMACR, 3)?;
    port.writes(DMATDLR, 12)?;
    for count in 0..6 {
        port.requests([count > 0, count > 3, true, true], "so many have come")?;
        port.sends(&[1])?;
    }
    port.writes(SER, 0)?;
    for count in 0..=16 {
        port.requests([true, true, count < 16, count <= 12], "so many wait")?;
        port.gives(&[1])?;
    }
    Ok(())
}

fn dma_enable(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, RECEIVES, 7, 0)?;
    port.sends(&[1])?;
    for (bits, receives, transmits) in [(0, false, false), (1, true, false), (2, false, true)] {
        port.writes(DMACR, bits)?;
        port.requests(
            [receives, receives, transmits, transmits],
            "with these bits",
        )?;
    }
    port.writes(DMACR, 3)?;
    port.writes(SSIENR, 0)?;
    port.requests([false; 4], "while it is off")
}

/// The choice: from `DMARDLR` words on.
fn dma_level(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, RECEIVES, 2, 0)?;
    port.writes(DMACR, 1)?;
    port.sends(&[1])?;
    port.requests([true, false, false, false], "three words")?;
    port.writes(SER, 0)?;
    port.writes(DMARDLR, 3)?;
    port.requests([true, true, false, false], "three are the level")
}

/// The choice: the bits hold what is written, and do nothing.
fn double_rate(wrong: Option<Wrong>) -> Result<(), String> {
    let how = shape(0xEB, 6, 2, 24, 1) | 7 << 16;
    let mut port = Port::opened(wrong, controls(32, 2, 3), 0, how)?;
    port.reads(SPI_CTRLR0, how, "they are kept")?;
    port.writes(SSIENR, 0)?;
    port.writes(BAUDR, 4)?;
    port.writes(TXD_DRIVE_EDGE, 1)?;
    port.writes(SSIENR, 1)?;
    is_fetched(port.block.fetch(0), Some((u32::MAX, 4 * 29)))
}

/// The choice: the bits hold what is written, and do nothing.
fn sample_delay(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, controls(32, 2, 3), 0, shape(0xEB, 6, 2, 24, 1))?;
    port.writes(SSIENR, 0)?;
    port.writes(RX_SAMPLE_DLY, 3)?;
    port.writes(SSIENR, 1)?;
    is_fetched(port.block.fetch(0), Some((u32::MAX, 2 * 29)))
}

/// The choice: the receiver hears what is sent.
fn loopback(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, BOTH | SRL, 0, 0)?;
    port.says(&[0, 0]);
    port.sends(&[0xA5, 0x3C])?;
    port.reads(DR0, 0xA5, "the first one")?;
    port.reads(DR0, 0x3C, "the second one")
}

fn identity(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(IDR, 0x5153_5049, "what it is")?;
    port.reads(SSI_VERSION_ID, 0x3430_312A, "its version")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for again in 0..2 {
        for at in (0..0x100).step_by(4) {
            let wanted = match at {
                DMARDLR => 4,
                SPI_CTRLR0 => 0x0300_0000,
                IDR => 0x5153_5049,
                SSI_VERSION_ID => 0x3430_312A,
                // the two whose reads are other rules, and the gap
                SR | DR0..=DR35 | 0xFC => continue,
                _ => 0,
            };
            port.reads(at, wanted, "after a reset")?;
        }
        held(again == 0 || !port.block.is_requested(), || {
            "it interrupts".to_owned()
        })?;
        for at in [
            CTRLR0, CTRLR1, BAUDR, SER, TXFTLR, IMR, DMACR, DMARDLR, SPI_CTRLR0, SSIENR,
        ] {
            port.writes(at, u32::MAX)?;
        }
        port.gives(&[1])?;
        port.block.reset();
    }
    Ok(())
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract = include_str!("../../../../profiles/rp2040-ssi-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
