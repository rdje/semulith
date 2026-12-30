//! The serial port's contract checks, realized (`MCU-RP2040.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::rp2040_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the ports that each break one of the contract's obligations.
//!
//! Most examinations take a divisor of 1, with which each cycle is a pulse and each bit has 16 of them.
//!
//! Where the two manuals leave a point open, the examination holds the model to its own choice, which is not a
//! fact about the chip: the first line of each says so.
use super::tests::frame as bits_of;
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::rp2040_bus::tests::Fault;
use crate::rp2040_bus::PLACE;

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-UART-MAP-POS",
        obligation: "OB-UART-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-UART-MAP-NEG",
        obligation: "OB-UART-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-UART-ALIAS-POS",
        obligation: "OB-UART-ALIAS",
        evidence: Evidence::Keeps(alias),
    },
    ContractCheck {
        id: "CHK-UART-ALIAS-NEG",
        obligation: "OB-UART-ALIAS",
        evidence: Evidence::Refuses(alias, Wrong::Bus(Fault::PlacesExchanged)),
    },
    ContractCheck {
        id: "CHK-UART-ALIAS-READ-POS",
        obligation: "OB-UART-ALIAS-READ",
        evidence: Evidence::Keeps(alias_read),
    },
    ContractCheck {
        id: "CHK-UART-ALIAS-READ-NEG",
        obligation: "OB-UART-ALIAS-READ",
        evidence: Evidence::Refuses(alias_read, Wrong::Bus(Fault::OtherPlacesReadZero)),
    },
    ContractCheck {
        id: "CHK-UART-NARROW-WRITE-POS",
        obligation: "OB-UART-NARROW-WRITE",
        evidence: Evidence::Keeps(narrow_write),
    },
    ContractCheck {
        id: "CHK-UART-NARROW-WRITE-NEG",
        obligation: "OB-UART-NARROW-WRITE",
        evidence: Evidence::Refuses(narrow_write, Wrong::Bus(Fault::NarrowWritesItsBytes)),
    },
    ContractCheck {
        id: "CHK-UART-NARROW-READ-POS",
        obligation: "OB-UART-NARROW-READ",
        evidence: Evidence::Keeps(narrow_read),
    },
    ContractCheck {
        id: "CHK-UART-NARROW-READ-NEG",
        obligation: "OB-UART-NARROW-READ",
        evidence: Evidence::Refuses(narrow_read, Wrong::Bus(Fault::NarrowReadsTheLowest)),
    },
    ContractCheck {
        id: "CHK-UART-ACCESS-OTHER-POS",
        obligation: "OB-UART-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-UART-ACCESS-OTHER-NEG",
        obligation: "OB-UART-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-UART-RESERVED-POS",
        obligation: "OB-UART-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-UART-RESERVED-NEG",
        obligation: "OB-UART-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-UART-RESERVED-BITS-POS",
        obligation: "OB-UART-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-UART-RESERVED-BITS-NEG",
        obligation: "OB-UART-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-UART-READ-ONLY-POS",
        obligation: "OB-UART-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-UART-READ-ONLY-NEG",
        obligation: "OB-UART-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-UART-BAUD-POS",
        obligation: "OB-UART-BAUD",
        evidence: Evidence::Keeps(baud),
    },
    ContractCheck {
        id: "CHK-UART-BAUD-NEG",
        obligation: "OB-UART-BAUD",
        evidence: Evidence::Refuses(baud, Wrong::PartIsIgnored),
    },
    ContractCheck {
        id: "CHK-UART-BAUD-PATTERN-POS",
        obligation: "OB-UART-BAUD-PATTERN",
        evidence: Evidence::Keeps(baud_pattern),
    },
    ContractCheck {
        id: "CHK-UART-BAUD-PATTERN-NEG",
        obligation: "OB-UART-BAUD-PATTERN",
        evidence: Evidence::Refuses(baud_pattern, Wrong::PulsesComeEarly),
    },
    ContractCheck {
        id: "CHK-UART-BAUD-RANGE-POS",
        obligation: "OB-UART-BAUD-RANGE",
        evidence: Evidence::Keeps(baud_range),
    },
    ContractCheck {
        id: "CHK-UART-BAUD-RANGE-NEG",
        obligation: "OB-UART-BAUD-RANGE",
        evidence: Evidence::Refuses(baud_range, Wrong::ZeroIsOne),
    },
    ContractCheck {
        id: "CHK-UART-BAUD-LATCH-POS",
        obligation: "OB-UART-BAUD-LATCH",
        evidence: Evidence::Keeps(baud_latch),
    },
    ContractCheck {
        id: "CHK-UART-BAUD-LATCH-NEG",
        obligation: "OB-UART-BAUD-LATCH",
        evidence: Evidence::Refuses(baud_latch, Wrong::DivisorCountsAtOnce),
    },
    ContractCheck {
        id: "CHK-UART-BAUD-LATER-POS",
        obligation: "OB-UART-BAUD-LATER",
        evidence: Evidence::Keeps(baud_later),
    },
    ContractCheck {
        id: "CHK-UART-BAUD-LATER-NEG",
        obligation: "OB-UART-BAUD-LATER",
        evidence: Evidence::Refuses(baud_later, Wrong::DivisorCutsIn),
    },
    ContractCheck {
        id: "CHK-UART-BAUD-BOTH-POS",
        obligation: "OB-UART-BAUD-BOTH",
        evidence: Evidence::Keeps(baud_both),
    },
    ContractCheck {
        id: "CHK-UART-BAUD-BOTH-NEG",
        obligation: "OB-UART-BAUD-BOTH",
        evidence: Evidence::Refuses(baud_both, Wrong::DivisorWaitsForOne),
    },
    ContractCheck {
        id: "CHK-UART-FRAME-POS",
        obligation: "OB-UART-FRAME",
        evidence: Evidence::Keeps(frame),
    },
    ContractCheck {
        id: "CHK-UART-FRAME-NEG",
        obligation: "OB-UART-FRAME",
        evidence: Evidence::Refuses(frame, Wrong::HighestBitFirst),
    },
    ContractCheck {
        id: "CHK-UART-PARITY-POS",
        obligation: "OB-UART-PARITY",
        evidence: Evidence::Keeps(parity),
    },
    ContractCheck {
        id: "CHK-UART-PARITY-NEG",
        obligation: "OB-UART-PARITY",
        evidence: Evidence::Refuses(parity, Wrong::ParityExchanged),
    },
    ContractCheck {
        id: "CHK-UART-CHANGE-POS",
        obligation: "OB-UART-CHANGE",
        evidence: Evidence::Keeps(change),
    },
    ContractCheck {
        id: "CHK-UART-CHANGE-NEG",
        obligation: "OB-UART-CHANGE",
        evidence: Evidence::Refuses(change, Wrong::FormatCutsIn),
    },
    ContractCheck {
        id: "CHK-UART-SEND-POS",
        obligation: "OB-UART-SEND",
        evidence: Evidence::Keeps(send),
    },
    ContractCheck {
        id: "CHK-UART-SEND-NEG",
        obligation: "OB-UART-SEND",
        evidence: Evidence::Refuses(send, Wrong::SendsWhileOff),
    },
    ContractCheck {
        id: "CHK-UART-SEND-START-POS",
        obligation: "OB-UART-SEND-START",
        evidence: Evidence::Keeps(send_start),
    },
    ContractCheck {
        id: "CHK-UART-SEND-START-NEG",
        obligation: "OB-UART-SEND-START",
        evidence: Evidence::Refuses(send_start, Wrong::StartsLate),
    },
    ContractCheck {
        id: "CHK-UART-SEND-OFF-POS",
        obligation: "OB-UART-SEND-OFF",
        evidence: Evidence::Keeps(send_off),
    },
    ContractCheck {
        id: "CHK-UART-SEND-OFF-NEG",
        obligation: "OB-UART-SEND-OFF",
        evidence: Evidence::Refuses(send_off, Wrong::OffCutsOff),
    },
    ContractCheck {
        id: "CHK-UART-QUEUES-POS",
        obligation: "OB-UART-QUEUES",
        evidence: Evidence::Keeps(queues),
    },
    ContractCheck {
        id: "CHK-UART-QUEUES-NEG",
        obligation: "OB-UART-QUEUES",
        evidence: Evidence::Refuses(queues, Wrong::SixteenPlaces),
    },
    ContractCheck {
        id: "CHK-UART-SINGLE-POS",
        obligation: "OB-UART-SINGLE",
        evidence: Evidence::Keeps(single),
    },
    ContractCheck {
        id: "CHK-UART-SINGLE-NEG",
        obligation: "OB-UART-SINGLE",
        evidence: Evidence::Refuses(single, Wrong::KeepsItsQueues),
    },
    ContractCheck {
        id: "CHK-UART-FULL-POS",
        obligation: "OB-UART-FULL",
        evidence: Evidence::Keeps(full),
    },
    ContractCheck {
        id: "CHK-UART-FULL-NEG",
        obligation: "OB-UART-FULL",
        evidence: Evidence::Refuses(full, Wrong::LastOneIsReplaced),
    },
    ContractCheck {
        id: "CHK-UART-FLUSH-POS",
        obligation: "OB-UART-FLUSH",
        evidence: Evidence::Keeps(flush),
    },
    ContractCheck {
        id: "CHK-UART-FLUSH-NEG",
        obligation: "OB-UART-FLUSH",
        evidence: Evidence::Refuses(flush, Wrong::FlushKeepsAll),
    },
    ContractCheck {
        id: "CHK-UART-FLUSH-OTHER-POS",
        obligation: "OB-UART-FLUSH-OTHER",
        evidence: Evidence::Keeps(flush_other),
    },
    ContractCheck {
        id: "CHK-UART-FLUSH-OTHER-NEG",
        obligation: "OB-UART-FLUSH-OTHER",
        evidence: Evidence::Refuses(flush_other, Wrong::FlushKeepsReceived),
    },
    ContractCheck {
        id: "CHK-UART-BREAK-SEND-POS",
        obligation: "OB-UART-BREAK-SEND",
        evidence: Evidence::Keeps(break_send),
    },
    ContractCheck {
        id: "CHK-UART-BREAK-SEND-NEG",
        obligation: "OB-UART-BREAK-SEND",
        evidence: Evidence::Refuses(break_send, Wrong::BreakIsIgnored),
    },
    ContractCheck {
        id: "CHK-UART-BREAK-QUEUE-POS",
        obligation: "OB-UART-BREAK-QUEUE",
        evidence: Evidence::Keeps(break_queue),
    },
    ContractCheck {
        id: "CHK-UART-BREAK-QUEUE-NEG",
        obligation: "OB-UART-BREAK-QUEUE",
        evidence: Evidence::Refuses(break_queue, Wrong::BreakTakesCharacters),
    },
    ContractCheck {
        id: "CHK-UART-START-POS",
        obligation: "OB-UART-START",
        evidence: Evidence::Keeps(start),
    },
    ContractCheck {
        id: "CHK-UART-START-NEG",
        obligation: "OB-UART-START",
        evidence: Evidence::Refuses(start, Wrong::EveryFallStarts),
    },
    ContractCheck {
        id: "CHK-UART-SAMPLE-POS",
        obligation: "OB-UART-SAMPLE",
        evidence: Evidence::Keeps(sample),
    },
    ContractCheck {
        id: "CHK-UART-SAMPLE-NEG",
        obligation: "OB-UART-SAMPLE",
        evidence: Evidence::Refuses(sample, Wrong::MiddleAlone),
    },
    ContractCheck {
        id: "CHK-UART-RECEIVE-TIME-POS",
        obligation: "OB-UART-RECEIVE-TIME",
        evidence: Evidence::Keeps(receive_time),
    },
    ContractCheck {
        id: "CHK-UART-RECEIVE-TIME-NEG",
        obligation: "OB-UART-RECEIVE-TIME",
        evidence: Evidence::Refuses(receive_time, Wrong::WaitsForTheEnd),
    },
    ContractCheck {
        id: "CHK-UART-RECEIVE-POS",
        obligation: "OB-UART-RECEIVE",
        evidence: Evidence::Keeps(receive),
    },
    ContractCheck {
        id: "CHK-UART-RECEIVE-NEG",
        obligation: "OB-UART-RECEIVE",
        evidence: Evidence::Refuses(receive, Wrong::HearsWhileOff),
    },
    ContractCheck {
        id: "CHK-UART-RECEIVE-OFF-POS",
        obligation: "OB-UART-RECEIVE-OFF",
        evidence: Evidence::Keeps(receive_off),
    },
    ContractCheck {
        id: "CHK-UART-RECEIVE-OFF-NEG",
        obligation: "OB-UART-RECEIVE-OFF",
        evidence: Evidence::Refuses(receive_off, Wrong::OffForgets),
    },
    ContractCheck {
        id: "CHK-UART-RECEIVE-EMPTY-POS",
        obligation: "OB-UART-RECEIVE-EMPTY",
        evidence: Evidence::Keeps(receive_empty),
    },
    ContractCheck {
        id: "CHK-UART-RECEIVE-EMPTY-NEG",
        obligation: "OB-UART-RECEIVE-EMPTY",
        evidence: Evidence::Refuses(receive_empty, Wrong::LastOneAgain),
    },
    ContractCheck {
        id: "CHK-UART-PARITY-ERROR-POS",
        obligation: "OB-UART-PARITY-ERROR",
        evidence: Evidence::Keeps(parity_error),
    },
    ContractCheck {
        id: "CHK-UART-PARITY-ERROR-NEG",
        obligation: "OB-UART-PARITY-ERROR",
        evidence: Evidence::Refuses(parity_error, Wrong::ParityIsNotChecked),
    },
    ContractCheck {
        id: "CHK-UART-FRAME-ERROR-POS",
        obligation: "OB-UART-FRAME-ERROR",
        evidence: Evidence::Keeps(frame_error),
    },
    ContractCheck {
        id: "CHK-UART-FRAME-ERROR-NEG",
        obligation: "OB-UART-FRAME-ERROR",
        evidence: Evidence::Refuses(frame_error, Wrong::FramingIsNotChecked),
    },
    ContractCheck {
        id: "CHK-UART-RECEIVE-AFTER-POS",
        obligation: "OB-UART-RECEIVE-AFTER",
        evidence: Evidence::Keeps(receive_after),
    },
    ContractCheck {
        id: "CHK-UART-RECEIVE-AFTER-NEG",
        obligation: "OB-UART-RECEIVE-AFTER",
        evidence: Evidence::Refuses(receive_after, Wrong::LowStartsAgain),
    },
    ContractCheck {
        id: "CHK-UART-BREAK-HEARD-POS",
        obligation: "OB-UART-BREAK-HEARD",
        evidence: Evidence::Keeps(break_heard),
    },
    ContractCheck {
        id: "CHK-UART-BREAK-HEARD-NEG",
        obligation: "OB-UART-BREAK-HEARD",
        evidence: Evidence::Refuses(break_heard, Wrong::BreakIsManyCharacters),
    },
    ContractCheck {
        id: "CHK-UART-BREAK-OTHER-POS",
        obligation: "OB-UART-BREAK-OTHER",
        evidence: Evidence::Keeps(break_other),
    },
    ContractCheck {
        id: "CHK-UART-BREAK-OTHER-NEG",
        obligation: "OB-UART-BREAK-OTHER",
        evidence: Evidence::Refuses(break_other, Wrong::BreakIsAlone),
    },
    ContractCheck {
        id: "CHK-UART-OVERRUN-POS",
        obligation: "OB-UART-OVERRUN",
        evidence: Evidence::Keeps(overrun),
    },
    ContractCheck {
        id: "CHK-UART-OVERRUN-NEG",
        obligation: "OB-UART-OVERRUN",
        evidence: Evidence::Refuses(overrun, Wrong::OverrunReplaces),
    },
    ContractCheck {
        id: "CHK-UART-LOST-ERRORS-POS",
        obligation: "OB-UART-LOST-ERRORS",
        evidence: Evidence::Keeps(lost_errors),
    },
    ContractCheck {
        id: "CHK-UART-LOST-ERRORS-NEG",
        obligation: "OB-UART-LOST-ERRORS",
        evidence: Evidence::Refuses(lost_errors, Wrong::LostOnesInterrupt),
    },
    ContractCheck {
        id: "CHK-UART-STATUS-POS",
        obligation: "OB-UART-STATUS",
        evidence: Evidence::Keeps(status),
    },
    ContractCheck {
        id: "CHK-UART-STATUS-NEG",
        obligation: "OB-UART-STATUS",
        evidence: Evidence::Refuses(status, Wrong::StatusOfTheNext),
    },
    ContractCheck {
        id: "CHK-UART-STATUS-CLEAR-POS",
        obligation: "OB-UART-STATUS-CLEAR",
        evidence: Evidence::Keeps(status_clear),
    },
    ContractCheck {
        id: "CHK-UART-STATUS-CLEAR-NEG",
        obligation: "OB-UART-STATUS-CLEAR",
        evidence: Evidence::Refuses(status_clear, Wrong::StatusNeedsOnes),
    },
    ContractCheck {
        id: "CHK-UART-OVERRUN-CLEAR-POS",
        obligation: "OB-UART-OVERRUN-CLEAR",
        evidence: Evidence::Keeps(overrun_clear),
    },
    ContractCheck {
        id: "CHK-UART-OVERRUN-CLEAR-NEG",
        obligation: "OB-UART-OVERRUN-CLEAR",
        evidence: Evidence::Refuses(overrun_clear, Wrong::ClearsTheNextOverrun),
    },
    ContractCheck {
        id: "CHK-UART-FLAGS-POS",
        obligation: "OB-UART-FLAGS",
        evidence: Evidence::Keeps(flags),
    },
    ContractCheck {
        id: "CHK-UART-FLAGS-NEG",
        obligation: "OB-UART-FLAGS",
        evidence: Evidence::Refuses(flags, Wrong::FlagsExchanged),
    },
    ContractCheck {
        id: "CHK-UART-BUSY-POS",
        obligation: "OB-UART-BUSY",
        evidence: Evidence::Keeps(busy),
    },
    ContractCheck {
        id: "CHK-UART-BUSY-NEG",
        obligation: "OB-UART-BUSY",
        evidence: Evidence::Refuses(busy, Wrong::IdleBeforeTheEnd),
    },
    ContractCheck {
        id: "CHK-UART-CTS-POS",
        obligation: "OB-UART-CTS",
        evidence: Evidence::Keeps(cts),
    },
    ContractCheck {
        id: "CHK-UART-CTS-NEG",
        obligation: "OB-UART-CTS",
        evidence: Evidence::Refuses(cts, Wrong::CtsIsTheLevel),
    },
    ContractCheck {
        id: "CHK-UART-CTS-FLOW-POS",
        obligation: "OB-UART-CTS-FLOW",
        evidence: Evidence::Keeps(cts_flow),
    },
    ContractCheck {
        id: "CHK-UART-CTS-FLOW-NEG",
        obligation: "OB-UART-CTS-FLOW",
        evidence: Evidence::Refuses(cts_flow, Wrong::CtsIsIgnored),
    },
    ContractCheck {
        id: "CHK-UART-RTS-POS",
        obligation: "OB-UART-RTS",
        evidence: Evidence::Keeps(rts),
    },
    ContractCheck {
        id: "CHK-UART-RTS-NEG",
        obligation: "OB-UART-RTS",
        evidence: Evidence::Refuses(rts, Wrong::RtsIsTheLevel),
    },
    ContractCheck {
        id: "CHK-UART-RTS-FLOW-POS",
        obligation: "OB-UART-RTS-FLOW",
        evidence: Evidence::Keeps(rts_flow),
    },
    ContractCheck {
        id: "CHK-UART-RTS-FLOW-NEG",
        obligation: "OB-UART-RTS-FLOW",
        evidence: Evidence::Refuses(rts_flow, Wrong::RtsAtTheEnd),
    },
    ContractCheck {
        id: "CHK-UART-RTS-SINGLE-POS",
        obligation: "OB-UART-RTS-SINGLE",
        evidence: Evidence::Keeps(rts_single),
    },
    ContractCheck {
        id: "CHK-UART-RTS-SINGLE-NEG",
        obligation: "OB-UART-RTS-SINGLE",
        evidence: Evidence::Refuses(rts_single, Wrong::RtsStaysLow),
    },
    ContractCheck {
        id: "CHK-UART-LEVEL-POS",
        obligation: "OB-UART-LEVEL",
        evidence: Evidence::Keeps(level),
    },
    ContractCheck {
        id: "CHK-UART-LEVEL-NEG",
        obligation: "OB-UART-LEVEL",
        evidence: Evidence::Refuses(level, Wrong::LevelsExchanged),
    },
    ContractCheck {
        id: "CHK-UART-LEVEL-RESERVED-POS",
        obligation: "OB-UART-LEVEL-RESERVED",
        evidence: Evidence::Keeps(level_reserved),
    },
    ContractCheck {
        id: "CHK-UART-LEVEL-RESERVED-NEG",
        obligation: "OB-UART-LEVEL-RESERVED",
        evidence: Evidence::Refuses(level_reserved, Wrong::ReservedLevelIsZero),
    },
    ContractCheck {
        id: "CHK-UART-LEVEL-CHANGE-POS",
        obligation: "OB-UART-LEVEL-CHANGE",
        evidence: Evidence::Keeps(level_change),
    },
    ContractCheck {
        id: "CHK-UART-LEVEL-CHANGE-NEG",
        obligation: "OB-UART-LEVEL-CHANGE",
        evidence: Evidence::Refuses(level_change, Wrong::LevelInterrupts),
    },
    ContractCheck {
        id: "CHK-UART-RECEIVE-INTERRUPT-POS",
        obligation: "OB-UART-RECEIVE-INTERRUPT",
        evidence: Evidence::Keeps(receive_interrupt),
    },
    ContractCheck {
        id: "CHK-UART-RECEIVE-INTERRUPT-NEG",
        obligation: "OB-UART-RECEIVE-INTERRUPT",
        evidence: Evidence::Refuses(receive_interrupt, Wrong::InterruptIsOneLate),
    },
    ContractCheck {
        id: "CHK-UART-RECEIVE-AGAIN-POS",
        obligation: "OB-UART-RECEIVE-AGAIN",
        evidence: Evidence::Keeps(receive_again),
    },
    ContractCheck {
        id: "CHK-UART-RECEIVE-AGAIN-NEG",
        obligation: "OB-UART-RECEIVE-AGAIN",
        evidence: Evidence::Refuses(receive_again, Wrong::EveryCharacterInterrupts),
    },
    ContractCheck {
        id: "CHK-UART-SEND-INTERRUPT-POS",
        obligation: "OB-UART-SEND-INTERRUPT",
        evidence: Evidence::Keeps(send_interrupt),
    },
    ContractCheck {
        id: "CHK-UART-SEND-INTERRUPT-NEG",
        obligation: "OB-UART-SEND-INTERRUPT",
        evidence: Evidence::Refuses(send_interrupt, Wrong::EmptyInterrupts),
    },
    ContractCheck {
        id: "CHK-UART-SINGLE-INTERRUPT-POS",
        obligation: "OB-UART-SINGLE-INTERRUPT",
        evidence: Evidence::Keeps(single_interrupt),
    },
    ContractCheck {
        id: "CHK-UART-SINGLE-INTERRUPT-NEG",
        obligation: "OB-UART-SINGLE-INTERRUPT",
        evidence: Evidence::Refuses(single_interrupt, Wrong::PassingIsQuiet),
    },
    ContractCheck {
        id: "CHK-UART-TIMEOUT-POS",
        obligation: "OB-UART-TIMEOUT",
        evidence: Evidence::Keeps(timeout),
    },
    ContractCheck {
        id: "CHK-UART-TIMEOUT-NEG",
        obligation: "OB-UART-TIMEOUT",
        evidence: Evidence::Refuses(timeout, Wrong::TimeoutIsShort),
    },
    ContractCheck {
        id: "CHK-UART-TIMEOUT-MASK-POS",
        obligation: "OB-UART-TIMEOUT-MASK",
        evidence: Evidence::Keeps(timeout_mask),
    },
    ContractCheck {
        id: "CHK-UART-TIMEOUT-MASK-NEG",
        obligation: "OB-UART-TIMEOUT-MASK",
        evidence: Evidence::Refuses(timeout_mask, Wrong::TimeoutWithoutMask),
    },
    ContractCheck {
        id: "CHK-UART-TIMEOUT-LATE-POS",
        obligation: "OB-UART-TIMEOUT-LATE",
        evidence: Evidence::Keeps(timeout_late),
    },
    ContractCheck {
        id: "CHK-UART-TIMEOUT-LATE-NEG",
        obligation: "OB-UART-TIMEOUT-LATE",
        evidence: Evidence::Refuses(timeout_late, Wrong::MaskHidesForEver),
    },
    ContractCheck {
        id: "CHK-UART-TIMEOUT-AGAIN-POS",
        obligation: "OB-UART-TIMEOUT-AGAIN",
        evidence: Evidence::Keeps(timeout_again),
    },
    ContractCheck {
        id: "CHK-UART-TIMEOUT-AGAIN-NEG",
        obligation: "OB-UART-TIMEOUT-AGAIN",
        evidence: Evidence::Refuses(timeout_again, Wrong::ReadingBeginsAgain),
    },
    ContractCheck {
        id: "CHK-UART-ERROR-INTERRUPT-POS",
        obligation: "OB-UART-ERROR-INTERRUPT",
        evidence: Evidence::Keeps(error_interrupt),
    },
    ContractCheck {
        id: "CHK-UART-ERROR-INTERRUPT-NEG",
        obligation: "OB-UART-ERROR-INTERRUPT",
        evidence: Evidence::Refuses(error_interrupt, Wrong::ErrorsExchanged),
    },
    ContractCheck {
        id: "CHK-UART-CTS-INTERRUPT-POS",
        obligation: "OB-UART-CTS-INTERRUPT",
        evidence: Evidence::Keeps(cts_interrupt),
    },
    ContractCheck {
        id: "CHK-UART-CTS-INTERRUPT-NEG",
        obligation: "OB-UART-CTS-INTERRUPT",
        evidence: Evidence::Refuses(cts_interrupt, Wrong::CtsFallsAlone),
    },
    ContractCheck {
        id: "CHK-UART-INTERRUPT-POS",
        obligation: "OB-UART-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-UART-INTERRUPT-NEG",
        obligation: "OB-UART-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::MaskIsIgnored),
    },
    ContractCheck {
        id: "CHK-UART-CLEAR-POS",
        obligation: "OB-UART-CLEAR",
        evidence: Evidence::Keeps(clear),
    },
    ContractCheck {
        id: "CHK-UART-CLEAR-NEG",
        obligation: "OB-UART-CLEAR",
        evidence: Evidence::Refuses(clear, Wrong::ClearsAll),
    },
    ContractCheck {
        id: "CHK-UART-CLEAR-READ-POS",
        obligation: "OB-UART-CLEAR-READ",
        evidence: Evidence::Keeps(clear_read),
    },
    ContractCheck {
        id: "CHK-UART-CLEAR-READ-NEG",
        obligation: "OB-UART-CLEAR-READ",
        evidence: Evidence::Refuses(clear_read, Wrong::ClearReadsTheCauses),
    },
    ContractCheck {
        id: "CHK-UART-WRITE-PLACE-POS",
        obligation: "OB-UART-WRITE-PLACE",
        evidence: Evidence::Keeps(write_place),
    },
    ContractCheck {
        id: "CHK-UART-WRITE-PLACE-NEG",
        obligation: "OB-UART-WRITE-PLACE",
        evidence: Evidence::Refuses(write_place, Wrong::OtherPlacesIgnored),
    },
    ContractCheck {
        id: "CHK-UART-LOOPBACK-POS",
        obligation: "OB-UART-LOOPBACK",
        evidence: Evidence::Keeps(loopback),
    },
    ContractCheck {
        id: "CHK-UART-LOOPBACK-NEG",
        obligation: "OB-UART-LOOPBACK",
        evidence: Evidence::Refuses(loopback, Wrong::LoopbackIsIgnored),
    },
    ContractCheck {
        id: "CHK-UART-LOOPBACK-PIN-POS",
        obligation: "OB-UART-LOOPBACK-PIN",
        evidence: Evidence::Keeps(loopback_pin),
    },
    ContractCheck {
        id: "CHK-UART-LOOPBACK-PIN-NEG",
        obligation: "OB-UART-LOOPBACK-PIN",
        evidence: Evidence::Refuses(loopback_pin, Wrong::LoopbackHidesThePin),
    },
    ContractCheck {
        id: "CHK-UART-MODEM-POS",
        obligation: "OB-UART-MODEM",
        evidence: Evidence::Keeps(modem),
    },
    ContractCheck {
        id: "CHK-UART-MODEM-NEG",
        obligation: "OB-UART-MODEM",
        evidence: Evidence::Refuses(modem, Wrong::ModemInputsAreLow),
    },
    ContractCheck {
        id: "CHK-UART-IRDA-POS",
        obligation: "OB-UART-IRDA",
        evidence: Evidence::Keeps(irda),
    },
    ContractCheck {
        id: "CHK-UART-IRDA-NEG",
        obligation: "OB-UART-IRDA",
        evidence: Evidence::Refuses(irda, Wrong::InfraredTakesTheLine),
    },
    ContractCheck {
        id: "CHK-UART-DMA-RECEIVE-POS",
        obligation: "OB-UART-DMA-RECEIVE",
        evidence: Evidence::Keeps(dma_receive),
    },
    ContractCheck {
        id: "CHK-UART-DMA-RECEIVE-NEG",
        obligation: "OB-UART-DMA-RECEIVE",
        evidence: Evidence::Refuses(dma_receive, Wrong::ReceiveRequestAtTheLevel),
    },
    ContractCheck {
        id: "CHK-UART-DMA-SEND-POS",
        obligation: "OB-UART-DMA-SEND",
        evidence: Evidence::Keeps(dma_send),
    },
    ContractCheck {
        id: "CHK-UART-DMA-SEND-NEG",
        obligation: "OB-UART-DMA-SEND",
        evidence: Evidence::Refuses(dma_send, Wrong::SendRequestWhenEmpty),
    },
    ContractCheck {
        id: "CHK-UART-DMA-LEVEL-POS",
        obligation: "OB-UART-DMA-LEVEL",
        evidence: Evidence::Keeps(dma_level),
    },
    ContractCheck {
        id: "CHK-UART-DMA-LEVEL-NEG",
        obligation: "OB-UART-DMA-LEVEL",
        evidence: Evidence::Refuses(dma_level, Wrong::BurstBeyondTheLevel),
    },
    ContractCheck {
        id: "CHK-UART-DMA-OFF-POS",
        obligation: "OB-UART-DMA-OFF",
        evidence: Evidence::Keeps(dma_off),
    },
    ContractCheck {
        id: "CHK-UART-DMA-OFF-NEG",
        obligation: "OB-UART-DMA-OFF",
        evidence: Evidence::Refuses(dma_off, Wrong::AsksWhileOff),
    },
    ContractCheck {
        id: "CHK-UART-DMA-ERROR-POS",
        obligation: "OB-UART-DMA-ERROR",
        evidence: Evidence::Keeps(dma_error),
    },
    ContractCheck {
        id: "CHK-UART-DMA-ERROR-NEG",
        obligation: "OB-UART-DMA-ERROR",
        evidence: Evidence::Refuses(dma_error, Wrong::ErrorsDoNotHold),
    },
    ContractCheck {
        id: "CHK-UART-IDENTITY-POS",
        obligation: "OB-UART-IDENTITY",
        evidence: Evidence::Keeps(identity),
    },
    ContractCheck {
        id: "CHK-UART-IDENTITY-NEG",
        obligation: "OB-UART-IDENTITY",
        evidence: Evidence::Refuses(identity, Wrong::AnOlderRevision),
    },
    ContractCheck {
        id: "CHK-UART-RESET-POS",
        obligation: "OB-UART-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-UART-RESET-NEG",
        obligation: "OB-UART-RESET",
        evidence: Evidence::Refuses(reset, Wrong::ResetEnables),
    },
];

/// What sets single bits.
const SET: u64 = 2 * PLACE;
/// And what clears them.
const CLEAR: u64 = 3 * PLACE;

const ON: u32 = UARTEN | TXE | RXE;
/// Eight bits without parity and with one stop bit, without the queues and with them.
const PLAIN: u32 = 3 << WLEN;
const QUEUED: u32 = PLAIN | FEN;
/// So many cycles take a bit and a character of these with a divisor of 1.
const BIT_LONG: u64 = 16;
const CHARACTER: u64 = 10 * BIT_LONG;

impl Port {
    /// A port with a divisor of 1.
    fn opened(wrong: Option<Wrong>, line: u32, control: u32) -> Result<Self, String> {
        let mut port = Self::started(wrong);
        port.writes(UARTIBRD, 1)?;
        port.writes(UARTLCR_H, line)?;
        port.writes(UARTCR, control)?;
        Ok(port)
    }

    fn passes(&mut self, cycles: u64) {
        (0..cycles).for_each(|_| self.block.cycle());
    }

    /// Give characters to send.
    fn gives(&mut self, count: u32) -> Result<(), String> {
        (0..count).try_for_each(|data| self.writes(UARTDR, data))
    }

    fn hears_bits(&mut self, bits: &[bool]) {
        for bit in bits {
            self.block.set_rx(*bit);
            self.passes(BIT_LONG);
        }
    }

    /// Characters of the format `line` come in, and then a bit of silence.
    fn hears(&mut self, line: u32, characters: &[u32]) {
        for data in characters {
            self.hears_bits(&bits_of(line, *data));
        }
        self.hears_bits(&[true]);
    }

    /// The next bits on the transmit pin, each in its middle.
    fn sends(&mut self, count: usize) -> Vec<bool> {
        let mut seen = Vec::new();
        for _ in 0..count {
            self.passes(BIT_LONG / 2);
            seen.push(self.block.tx());
            self.passes(BIT_LONG / 2);
        }
        seen
    }

    /// Hold the pin to a character that begins now.
    fn sends_a(&mut self, line: u32, data: u32) -> Result<(), String> {
        let wanted = bits_of(line, data);
        let found = self.sends(wanted.len());
        held(found == wanted, || {
            format!("format {line:#x}, {data:#x}: {found:?}, not {wanted:?}")
        })
    }

    /// Hold some bits of a register to a value.
    fn has(&mut self, offset: u64, mask: u32, wanted: u32, why: &str) -> Result<(), String> {
        let found = self.block.read(offset).unwrap_or(0) & mask;
        held(found == wanted, || {
            format!("{why}: {offset:#x} has {found:#x}, not {wanted:#x}")
        })
    }

    fn is_level(&self, pin: &str, wanted: bool, why: &str) -> Result<(), String> {
        let level = if pin == "tx" {
            self.block.tx()
        } else {
            self.block.rts()
        };
        held(level == wanted, || format!("{why}: {pin} is {level}"))
    }

    /// Hold the four requests to the DMA controller to what is wanted: take, take a burst, give, give a burst.
    fn requests(&self, wanted: [bool; 4], why: &str) -> Result<(), String> {
        let asks = self.block.requests();
        let found = [
            asks.receive,
            asks.receive_burst,
            asks.transmit,
            asks.transmit_burst,
        ];
        held(found == wanted, || {
            format!("{why}: {found:?}, not {wanted:?}")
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
    let registers = [
        (UARTILPR, 0x11),
        (UARTIBRD, 0x22),
        (UARTFBRD, 0x33),
        (UARTLCR_H, 0x44),
        (UARTCR, 0x105),
        (UARTIFLS, 0x26),
        (UARTIMSC, 0x77),
        (UARTDMACR, 0x5),
    ];
    for (offset, word) in registers {
        port.writes(offset, word)?;
    }
    for (offset, word) in registers {
        port.reads(offset, word, "its own word")?;
    }
    port.reads(UARTFR, 0x90, "the flags")?;
    port.reads(UARTPERIPHID0 + 8, 0x34, "the revision")
}

fn baud(wrong: Option<Wrong>) -> Result<(), String> {
    for (whole, part) in [(1, 0), (1, 63), (2, 32), (67, 52)] {
        let mut port = Port::started(wrong);
        port.writes(UARTIBRD, whole)?;
        port.writes(UARTFBRD, part)?;
        port.writes(UARTLCR_H, QUEUED)?;
        port.writes(UARTCR, ON)?;
        port.gives(4)?;
        let mut cycles = 0;
        while port.block.read(UARTFR).unwrap_or(0) & BUSY != 0 && cycles < 100_000 {
            port.passes(1);
            cycles += 1;
        }
        // the first pulse begins the first character, and one after the last bit ends the last one
        let wanted = (4 * 10 * 16 + 1) * (64 * u64::from(whole) + u64::from(part));
        held(cycles == wanted.div_ceil(64), || {
            format!("{whole} + {part}/64: 40 bits took {cycles} cycles, and not {wanted}/64")
        })?;
    }
    Ok(())
}

/// The choice: each pulse comes with the first cycle that is not earlier than its multiple of the divisor.
fn baud_pattern(wrong: Option<Wrong>) -> Result<(), String> {
    for (part, first) in [(1, 2), (32, 2), (63, 2), (0, 1)] {
        let mut port = Port::started(wrong);
        port.writes(UARTIBRD, 1)?;
        port.writes(UARTFBRD, part)?;
        port.writes(UARTCR, ON)?;
        port.writes(UARTLCR_H, PLAIN)?;
        port.writes(UARTDR, 0xFF)?;
        port.passes(first - 1);
        port.is_level("tx", true, "before the first pulse")?;
        port.passes(1);
        port.is_level("tx", false, "with the first pulse")?;
        let pulse = 17 * (64 + u64::from(part));
        port.passes(pulse.div_ceil(64) - first - 1);
        port.is_level("tx", false, "before pulse 17")?;
        port.passes(1);
        port.is_level("tx", true, "with pulse 17")?;
    }
    Ok(())
}

/// The choice: without a whole cycle there are no pulses, and a divisor above 65535 counts as it is.
fn baud_range(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(UARTFBRD, 63)?;
    port.writes(UARTLCR_H, PLAIN)?;
    port.writes(UARTCR, ON)?;
    port.writes(UARTDR, 0)?;
    port.passes(1_000);
    port.is_level("tx", true, "without a pulse")?;
    port.writes(UARTIBRD, 0xFFFF)?;
    port.writes(UARTLCR_H, PLAIN)?;
    port.passes(65_535);
    port.is_level("tx", true, "after 65535 cycles")?;
    port.passes(1);
    port.is_level("tx", false, "after one more")
}

fn baud_latch(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, PLAIN, ON)?;
    port.writes(UARTIBRD, 3)?;
    port.writes(UARTFBRD, 7)?;
    port.reads(UARTIBRD, 3, "written")?;
    port.writes(UARTDR, 0xFF)?;
    port.passes(1);
    port.is_level("tx", false, "the old divisor")?;
    port.passes(16);
    port.is_level("tx", true, "a bit of the old divisor")?;
    port.passes(CHARACTER);
    port.writes(UARTFBRD, 0)?;
    port.writes(UARTLCR_H, PLAIN)?;
    port.writes(UARTDR, 0xFF)?;
    port.passes(2);
    port.is_level("tx", true, "the new divisor")?;
    port.passes(1);
    port.is_level("tx", false, "its first pulse")
}

fn baud_later(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, QUEUED, ON)?;
    port.gives(2)?;
    port.passes(1 + 40);
    port.writes(UARTIBRD, 2)?;
    port.writes(UARTLCR_H, QUEUED)?;
    port.passes(8 * BIT_LONG - 40);
    port.is_level("tx", false, "the last data bit")?;
    port.passes(BIT_LONG);
    port.is_level("tx", true, "the stop bit, at the old speed")?;
    port.passes(BIT_LONG - 1);
    port.is_level("tx", true, "its end")?;
    port.passes(1);
    port.is_level("tx", false, "the second character")?;
    port.passes(2 * BIT_LONG - 1);
    // the data of the second one is 1
    port.is_level("tx", false, "its start bit is twice as long")?;
    port.passes(1);
    port.is_level("tx", true, "its first data bit")
}

/// The choice: a new divisor waits until no character is on its way in either direction.
fn baud_both(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, QUEUED, ON)?;
    port.gives(2)?;
    port.passes(5 * BIT_LONG);
    port.block.set_rx(false);
    port.passes(1);
    port.writes(UARTIBRD, 2)?;
    port.writes(UARTLCR_H, QUEUED)?;
    port.passes(5 * BIT_LONG);
    port.is_level("tx", false, "the second character has begun")?;
    // the other one is still coming in, at the old speed
    port.passes(BIT_LONG);
    port.is_level("tx", true, "a bit of the old speed")?;
    port.has(UARTFR, RXFE, RXFE, "it has not come yet")?;
    port.passes(9 * BIT_LONG + 9 - 6 * BIT_LONG);
    port.has(UARTFR, RXFE, 0, "it has come")?;
    let counts = |port: &Port, wanted: u64, why: &str| {
        let divisor = port.block.divisor / ONE;
        held(divisor == wanted, || {
            format!("{why}: the divisor is {divisor}")
        })
    };
    counts(&port, 1, "the second one still goes out")?;
    port.passes(2 * CHARACTER + 1 - 5 * BIT_LONG - 9 * BIT_LONG - 10);
    counts(&port, 2, "none is on its way")
}

fn frame(wrong: Option<Wrong>) -> Result<(), String> {
    for width in 0..4 {
        for line in [0, PEN, STP2, PEN | STP2].map(|bits| width << WLEN | bits | FEN) {
            let mut port = Port::opened(wrong, line, ON)?;
            port.is_level("tx", true, "nothing is sent")?;
            for data in [0x13, 0xE1] {
                port.writes(UARTDR, data)?;
            }
            port.passes(1);
            let mask = (1 << (5 + width)) - 1;
            port.sends_a(line, 0x13)?;
            port.sends_a(line, 0xE1 & mask)?;
            port.is_level("tx", true, "nothing more is sent")?;
        }
    }
    Ok(())
}

fn parity(wrong: Option<Wrong>) -> Result<(), String> {
    for (bits, of_one, of_two) in [
        (0, false, true),
        (EPS, true, false),
        (SPS, true, true),
        (SPS | EPS, false, false),
    ] {
        let line = PLAIN | PEN | bits;
        for (data, wanted) in [(1, of_one), (3, of_two)] {
            let mut port = Port::opened(wrong, line, ON)?;
            port.writes(UARTDR, data)?;
            port.passes(1);
            let found = port.sends(11)[9];
            held(found == wanted, || {
                format!("format {line:#x}: the parity bit of {data} is {found}")
            })?;
        }
    }
    Ok(())
}

/// The choice: a character that is on its way keeps its format.
fn change(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, PLAIN, ON)?;
    port.writes(UARTDR, 0)?;
    port.passes(1);
    port.block.set_rx(false);
    port.passes(2 * BIT_LONG);
    port.writes(UARTLCR_H, 0)?;
    port.passes(6 * BIT_LONG);
    port.is_level("tx", false, "the last data bit")?;
    port.passes(BIT_LONG);
    port.is_level("tx", true, "the stop bit")?;
    port.block.set_rx(true);
    port.passes(BIT_LONG);
    port.reads(UARTFR, TXFE | RXFF, "both are complete")?;
    port.reads(UARTDR, 0, "without an error")?;
    port.writes(UARTDR, 0)?;
    port.passes(1);
    port.sends_a(0, 0)
}

fn send(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, QUEUED, 0)?;
    for data in [0x31, 0x32, 0x33] {
        port.writes(UARTDR, data)?;
    }
    for control in [TXE, UARTEN] {
        port.writes(UARTCR, control)?;
        port.passes(CHARACTER);
        port.is_level("tx", true, "it is not on")?;
        port.reads(UARTFR, RXFE | BUSY, "three wait")?;
    }
    port.writes(UARTCR, UARTEN | TXE)?;
    port.passes(1);
    for data in [0x31, 0x32, 0x33] {
        port.sends_a(QUEUED, data)?;
    }
    Ok(())
}

/// The choice: a character that finds the port free begins with the next pulse.
fn send_start(wrong: Option<Wrong>) -> Result<(), String> {
    for line in [PLAIN, QUEUED] {
        let mut port = Port::opened(wrong, line, ON)?;
        port.passes(5);
        port.writes(UARTDR, 0)?;
        port.is_level("tx", true, "it is written")?;
        port.passes(1);
        port.is_level("tx", false, "the next pulse")?;
    }
    Ok(())
}

fn send_off(wrong: Option<Wrong>) -> Result<(), String> {
    for off in [UARTEN, TXE] {
        let mut port = Port::opened(wrong, QUEUED, ON)?;
        port.gives(2)?;
        port.passes(1 + 3 * BIT_LONG);
        port.writes(UARTCR + CLEAR, off)?;
        port.is_level("tx", false, "it goes on")?;
        port.passes(6 * BIT_LONG - 1);
        port.is_level("tx", false, "its last data bit")?;
        port.passes(1);
        port.is_level("tx", true, "its stop bit")?;
        port.passes(3 * CHARACTER);
        port.is_level("tx", true, "no other one begins")?;
        port.reads(UARTFR, RXFE | BUSY, "one waits")?;
    }
    Ok(())
}

fn queues(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, QUEUED, UARTEN | RXE)?;
    port.gives(31)?;
    port.reads(UARTFR, RXFE | BUSY, "31 wait to go out")?;
    port.writes(UARTDR, 31)?;
    port.reads(UARTFR, TXFF | RXFE | BUSY, "32")?;
    for data in 0..31 {
        port.hears(QUEUED, &[data]);
    }
    port.reads(UARTFR, TXFF | BUSY, "31 have come in")?;
    port.hears(QUEUED, &[31]);
    port.reads(UARTFR, TXFF | RXFF | BUSY, "32")?;
    for data in 0..32 {
        port.reads(UARTDR, data, "in their order")?;
    }
    port.writes(UARTCR, UARTEN | TXE)?;
    port.passes(1);
    (0..32).try_for_each(|data| port.sends_a(QUEUED, data))
}

fn single(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, PLAIN, ON)?;
    port.writes(UARTDR, 0x21)?;
    port.reads(UARTFR, TXFE | RXFE | BUSY, "past the empty room")?;
    port.writes(UARTDR, 0x22)?;
    port.reads(UARTFR, TXFF | RXFE | BUSY, "in the room")?;
    port.passes(1);
    port.reads(UARTFR, TXFF | RXFE | BUSY, "the first one goes out")?;
    port.sends_a(PLAIN, 0x21)?;
    port.reads(UARTFR, TXFE | RXFE | BUSY, "the second one goes out")?;
    port.sends_a(PLAIN, 0x22)?;
    port.hears(PLAIN, &[0x23]);
    port.reads(UARTFR, TXFE | RXFF, "one has come in")
}

/// The choice: the character is lost, and counted.
fn full(wrong: Option<Wrong>) -> Result<(), String> {
    for (line, room) in [(QUEUED, 32), (PLAIN, 2)] {
        let mut port = Port::opened(wrong, line, UARTEN)?;
        port.gives(room + 3)?;
        let lost = port.block.lost();
        held(lost == 3, || format!("{lost} are lost"))?;
        port.writes(UARTCR, ON)?;
        port.passes(1);
        (0..room).try_for_each(|data| port.sends_a(line, data))?;
        port.is_level("tx", true, "nothing else was kept")?;
    }
    Ok(())
}

fn flush(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, QUEUED, 0)?;
    port.gives(5)?;
    port.writes(UARTLCR_H, PLAIN)?;
    port.reads(UARTFR, TXFE | RXFE, "nothing waits")?;
    port.writes(UARTLCR_H, QUEUED)?;
    port.writes(UARTCR, ON)?;
    port.passes(CHARACTER);
    port.is_level("tx", true, "nothing is sent")
}

/// The choice: the receive queue is emptied too, and no interrupt changes.
fn flush_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, QUEUED, ON)?;
    port.writes(UARTIFLS, 0)?;
    port.hears(QUEUED, &[1, 2, 3, 4]);
    port.reads(UARTRIS, RX, "at the level")?;
    port.writes(UARTLCR_H, PLAIN)?;
    port.reads(UARTFR, TXFE | RXFE, "nothing waits")?;
    port.reads(UARTRIS, RX, "the interrupt is still there")
}

fn break_send(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, QUEUED, ON)?;
    port.writes(UARTDR, 0xFF)?;
    port.passes(1 + BIT_LONG);
    port.writes(UARTLCR_H + SET, BRK)?;
    port.passes(9 * BIT_LONG - 1);
    port.is_level("tx", true, "the character ends first")?;
    port.passes(1);
    port.is_level("tx", false, "the break")?;
    port.passes(3 * CHARACTER);
    port.is_level("tx", false, "still")?;
    port.writes(UARTLCR_H + CLEAR, BRK)?;
    port.is_level("tx", true, "its end")
}

/// The choice: the characters wait.
fn break_queue(wrong: Option<Wrong>) -> Result<(), String> {
    for line in [QUEUED, PLAIN] {
        let mut port = Port::opened(wrong, line | BRK, ON)?;
        port.gives(2)?;
        port.passes(2 * CHARACTER);
        port.is_level("tx", false, "the break")?;
        port.has(UARTFR, BUSY, BUSY, "they wait")?;
        port.writes(UARTLCR_H, line)?;
        port.passes(1);
        port.sends_a(line, 0)?;
        port.sends_a(line, 1)?;
    }
    Ok(())
}

fn start(wrong: Option<Wrong>) -> Result<(), String> {
    for low in [1, 5, 7, 8] {
        let mut port = Port::opened(wrong, PLAIN, ON)?;
        port.block.set_rx(false);
        port.passes(low);
        port.block.set_rx(true);
        port.passes(CHARACTER);
        port.reads(UARTFR, TXFE | RXFE, "that was no start")?;
        port.hears(PLAIN, &[0x5A]);
        port.reads(UARTDR, 0x5A, "a character")?;
    }
    let mut port = Port::opened(wrong, PLAIN, ON)?;
    port.block.set_rx(false);
    port.passes(9);
    port.block.set_rx(true);
    port.passes(CHARACTER);
    port.reads(UARTDR, 0xFF, "a short start is one")
}

fn sample(wrong: Option<Wrong>) -> Result<(), String> {
    for wrong_at in 0..16 {
        let mut port = Port::opened(wrong, PLAIN, ON)?;
        for bit in bits_of(PLAIN, 0x35) {
            for pulse in 0..BIT_LONG {
                let is_wrong = pulse == wrong_at && (bit || pulse > 0);
                port.block.set_rx(bit != is_wrong);
                port.passes(1);
            }
        }
        port.reads(UARTDR, 0x35, "one wrong pulse in each bit")?;
    }
    let mut port = Port::opened(wrong, PLAIN, ON)?;
    for bit in bits_of(PLAIN, 0x35) {
        for pulse in 0..BIT_LONG {
            let is_right = matches!(pulse, 7..=9) || !bit && pulse == 0;
            port.block.set_rx(bit == is_right);
            port.passes(1);
        }
    }
    port.reads(UARTDR, 0x35, "three right ones")
}

/// The choice: it is there with the last sample of its first stop bit.
fn receive_time(wrong: Option<Wrong>) -> Result<(), String> {
    for (line, bits) in [(PLAIN, 10), (PLAIN | PEN, 11), (PLAIN | STP2, 10), (0, 7)] {
        let mut port = Port::opened(wrong, line, ON)?;
        let mut levels = bits_of(line, 0);
        levels.truncate(bits - 1);
        port.hears_bits(&levels);
        port.block.set_rx(true);
        port.passes(9);
        port.reads(UARTFR, TXFE | RXFE, "a sample is missing")?;
        port.passes(1);
        port.reads(UARTFR, TXFE | RXFF, "it is there")?;
    }
    Ok(())
}

fn receive(wrong: Option<Wrong>) -> Result<(), String> {
    for control in [0, RXE, UARTEN, UARTEN | TXE] {
        let mut port = Port::opened(wrong, QUEUED, control)?;
        port.hears(QUEUED, &[0x41]);
        port.reads(UARTFR, TXFE | RXFE, "it is not on")?;
    }
    let mut port = Port::opened(wrong, QUEUED | PEN, UARTEN | RXE)?;
    port.hears(QUEUED | PEN, &[0x41]);
    let mut bits = bits_of(QUEUED | PEN, 0x42);
    bits[9] ^= true;
    port.hears_bits(&bits);
    port.hears(QUEUED | PEN, &[0x43]);
    for (word, why) in [
        (0x41, "the first"),
        (0x242, "the second, with its error"),
        (0x43, "the third"),
    ] {
        port.reads(UARTDR, word, why)?;
    }
    port.reads(UARTFR, TXFE | RXFE, "that is all")
}

fn receive_off(wrong: Option<Wrong>) -> Result<(), String> {
    for off in [UARTEN, RXE] {
        let mut port = Port::opened(wrong, QUEUED, ON)?;
        let bits = bits_of(QUEUED, 0x77);
        port.hears_bits(&bits[..4]);
        port.writes(UARTCR + CLEAR, off)?;
        port.hears_bits(&bits[4..]);
        port.hears(QUEUED, &[0x78]);
        port.reads(UARTDR, 0x77, "it was completed")?;
        port.reads(UARTFR, TXFE | RXFE, "no other one has come")?;
    }
    Ok(())
}

/// The choice: it gives 0.
fn receive_empty(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, QUEUED, ON)?;
    port.reads(UARTDR, 0, "nothing has come")?;
    port.hears(QUEUED, &[0x99]);
    port.reads(UARTDR, 0x99, "a character")?;
    port.reads(UARTDR, 0, "it is gone")
}

fn parity_error(wrong: Option<Wrong>) -> Result<(), String> {
    for bits in [0, EPS, SPS, SPS | EPS] {
        let line = PLAIN | PEN | bits;
        for (data, is_wrong) in [(0x10, false), (0x11, false), (0x10, true), (0x11, true)] {
            let mut port = Port::opened(wrong, line, ON)?;
            let mut levels = bits_of(line, data);
            levels[9] ^= is_wrong;
            port.hears_bits(&levels);
            let error = if is_wrong { 0x200 } else { 0 };
            port.reads(UARTDR, data | error, "its parity")?;
        }
    }
    Ok(())
}

fn frame_error(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, PLAIN | STP2, ON)?;
    let mut bits = bits_of(PLAIN | STP2, 0x35);
    bits[9] = false;
    port.hears_bits(&bits);
    port.reads(UARTDR, 0x135, "no first stop bit")?;
    port.hears_bits(&[true]);
    (bits[9], bits[10]) = (true, false);
    port.hears_bits(&bits[..10]);
    port.reads(UARTDR, 0x35, "nobody looks at the second one")
}

/// The choice: the line has to be 1 before a character begins.
fn receive_after(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, QUEUED, ON)?;
    let mut bits = bits_of(QUEUED, 0x35);
    bits[9] = false;
    port.hears_bits(&bits);
    port.hears_bits(&[false; 4]);
    port.hears(QUEUED, &[]);
    port.hears_bits(&[true; 10]);
    port.hears(QUEUED, &[0x36]);
    port.reads(UARTDR, 0x135, "without a stop bit")?;
    port.reads(UARTDR, 0x36, "the next one")?;
    port.reads(UARTFR, TXFE | RXFE, "and nothing between them")?;
    // turned on while the line is low
    port.writes(UARTCR, 0)?;
    port.block.set_rx(false);
    port.writes(UARTCR, ON)?;
    port.hears_bits(&[false; 4]);
    port.hears_bits(&[true; 10]);
    port.reads(UARTFR, TXFE | RXFE, "nothing has begun")
}

fn break_heard(wrong: Option<Wrong>) -> Result<(), String> {
    for line in [QUEUED, QUEUED | PEN | EPS, FEN] {
        let mut port = Port::opened(wrong, line, ON)?;
        port.hears_bits(&[false; 60]);
        port.has(UARTDR, 0x4FF, 0x400, "one break")?;
        port.reads(UARTFR, TXFE | RXFE, "and no more")?;
        port.hears_bits(&[true]);
        port.hears(line, &[0x11]);
        port.reads(UARTDR, 0x11, "the next character")?;
        // all data bits are 0, and the stop bit is not
        port.hears(line, &[0]);
        port.reads(UARTDR, 0, "a character of 0 is no break")?;
    }
    let mut port = Port::opened(wrong, QUEUED | PEN, ON)?;
    let mut bits = bits_of(QUEUED | PEN, 0);
    bits[10] = false;
    port.hears_bits(&bits);
    port.reads(UARTDR, 0x100, "its parity bit was 1")
}

/// The choice: it has a framing error too, and a parity error if its parity bit is wrong.
fn break_other(wrong: Option<Wrong>) -> Result<(), String> {
    for (bits, wanted) in [
        (0, 0x500),
        (PEN, 0x700),
        (PEN | EPS, 0x500),
        (PEN | SPS, 0x700),
    ] {
        let mut port = Port::opened(wrong, PLAIN | bits, ON)?;
        port.hears_bits(&[false; 12]);
        port.reads(UARTDR, wanted, "a break")?;
    }
    Ok(())
}

fn overrun(wrong: Option<Wrong>) -> Result<(), String> {
    for (line, room) in [(QUEUED, 32), (PLAIN, 1)] {
        let mut port = Port::opened(wrong, line, ON)?;
        for data in 0..room {
            port.hears(line, &[data]);
        }
        port.reads(UARTRSR, 0, "nothing is lost")?;
        port.hears(line, &[0xE0]);
        port.reads(UARTRSR, 8, "one is lost")?;
        port.hears(line, &[0xE1]);
        for data in 0..room {
            port.reads(UARTDR, data, "those that waited")?;
        }
        port.reads(UARTFR, TXFE | RXFE, "the lost ones are not there")?;
        port.hears(line, &[0xE2]);
        port.reads(UARTDR, 0x8E2, "the next one tells of it")?;
        port.hears(line, &[0xE3]);
        port.reads(UARTDR, 0xE3, "and the one after it does not")?;
    }
    Ok(())
}

/// The choice: they are lost with it.
fn lost_errors(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, PLAIN, ON)?;
    port.hears(PLAIN, &[0x40]);
    port.hears_bits(&[false; 12]);
    port.hears_bits(&[true]);
    port.reads(UARTRIS, 0x410, "an overrun, and no break")?;
    port.reads(UARTRSR, 8, "the same")
}

fn status(wrong: Option<Wrong>) -> Result<(), String> {
    let line = QUEUED | PEN;
    let mut port = Port::opened(wrong, line, ON)?;
    let mut bits = bits_of(line, 0x10);
    bits[9] ^= true;
    port.hears_bits(&bits);
    port.hears(line, &[0x11]);
    port.hears_bits(&[false; 12]);
    port.reads(UARTRSR, 0, "none was read")?;
    for (word, errors) in [(0x210, 2), (0x11, 0), (0x700, 7)] {
        port.reads(UARTDR, word, "a character")?;
        port.reads(UARTRSR, errors, "its errors")?;
    }
    Ok(())
}

fn status_clear(wrong: Option<Wrong>) -> Result<(), String> {
    for data in [0, 0x5, 0xF, u32::MAX] {
        let mut port = Port::opened(wrong, PLAIN | PEN, ON)?;
        port.hears_bits(&[false; 12]);
        port.hears_bits(&[true]);
        port.hears(PLAIN | PEN, &[1]);
        port.reads(UARTDR, 0x700, "a break")?;
        port.reads(UARTRSR, 0xF, "all four")?;
        port.writes(UARTRSR, data)?;
        port.reads(UARTRSR, 0, "cleared")?;
    }
    Ok(())
}

/// The choice: that stays.
fn overrun_clear(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, PLAIN, ON)?;
    port.hears(PLAIN, &[1, 2]);
    port.writes(UARTRSR, 0)?;
    port.reads(UARTDR, 1, "the first")?;
    port.hears(PLAIN, &[3]);
    port.reads(UARTDR, 0x803, "the next one tells of the loss")?;
    port.reads(UARTRSR, 0, "and that register does not")
}

fn flags(wrong: Option<Wrong>) -> Result<(), String> {
    for (line, room) in [(QUEUED, 32), (PLAIN, 1)] {
        let mut port = Port::opened(wrong, line, ON)?;
        let mask = TXFE | RXFF | TXFF | RXFE;
        port.has(UARTFR, mask, TXFE | RXFE, "all is empty")?;
        port.hears(line, &[1]);
        let one = if room == 1 { TXFE | RXFF } else { TXFE };
        port.has(UARTFR, mask, one, "one has come in")?;
        (1..room).for_each(|data| port.hears(line, &[data]));
        port.has(UARTFR, mask, TXFE | RXFF, "all that there is room for")?;
        // the first one goes on its way at once
        port.gives(1)?;
        port.passes(1);
        port.gives(room)?;
        port.has(UARTFR, mask, RXFF | TXFF, "the other direction too")?;
        port.passes(CHARACTER);
        let next = if room == 1 { RXFF | TXFE } else { RXFF };
        port.has(UARTFR, mask, next, "one has left")?;
    }
    Ok(())
}

fn busy(wrong: Option<Wrong>) -> Result<(), String> {
    for line in [QUEUED, PLAIN] {
        let mut port = Port::opened(wrong, line, 0)?;
        port.has(UARTFR, BUSY, 0, "nothing to do")?;
        port.writes(UARTDR, 0x55)?;
        port.has(UARTFR, BUSY, BUSY, "at once, and off")?;
        port.writes(UARTCR, ON)?;
        port.passes(CHARACTER);
        port.has(UARTFR, BUSY, BUSY, "the end of the stop bit")?;
        port.passes(1);
        port.has(UARTFR, BUSY, 0, "it is over")?;
    }
    Ok(())
}

fn cts(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for level in [true, false, true] {
        port.block.set_cts(level);
        port.has(UARTFR, CTS, u32::from(!level), "the pin")?;
    }
    Ok(())
}

fn cts_flow(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, QUEUED, ON | CTSEN)?;
    port.gives(3)?;
    port.passes(50);
    port.is_level("tx", true, "the other side is not ready")?;
    port.block.set_cts(false);
    port.passes(1);
    port.is_level("tx", false, "it is")?;
    port.block.set_cts(true);
    port.passes(9 * BIT_LONG - 1);
    port.is_level("tx", false, "the last data bit")?;
    port.passes(4 * CHARACTER);
    port.is_level("tx", true, "it is not ready again")?;
    port.writes(UARTCR + CLEAR, CTSEN)?;
    port.passes(1);
    port.is_level("tx", false, "nobody looks at the pin")
}

fn rts(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, QUEUED, ON)?;
    port.is_level("rts", true, "after a reset")?;
    port.writes(UARTCR + SET, RTS)?;
    port.is_level("rts", false, "ready")?;
    (0..32).for_each(|data| port.hears(QUEUED, &[data]));
    port.is_level("rts", false, "a program says when it is not")?;
    port.writes(UARTCR + CLEAR, RTS)?;
    port.is_level("rts", true, "now")
}

fn rts_flow(wrong: Option<Wrong>) -> Result<(), String> {
    for (code, level) in [(0, 4), (2, 16), (4, 28)] {
        let mut port = Port::opened(wrong, QUEUED, ON | RTSEN)?;
        port.writes(UARTIFLS, code << 3)?;
        for data in 1..=level {
            port.is_level("rts", false, "there is room")?;
            port.hears(QUEUED, &[data]);
        }
        port.is_level("rts", true, "the level is reached")?;
        port.reads(UARTDR, 1, "one is taken")?;
        port.is_level("rts", false, "there is room again")?;
    }
    Ok(())
}

/// The choice: while the single room is empty.
fn rts_single(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, PLAIN, ON | RTSEN)?;
    port.is_level("rts", false, "it is empty")?;
    port.hears(PLAIN, &[1]);
    port.is_level("rts", true, "it is not")?;
    port.reads(UARTDR, 1, "taken")?;
    port.is_level("rts", false, "it is empty again")
}

/// Hold both levels for the codes `send` and `receive` to so many characters.
fn has_levels(port: &mut Port, code: (u32, u32), wanted: (u32, u32)) -> Result<(), String> {
    port.writes(UARTIFLS, code.1 << 3 | code.0)?;
    port.reads(UARTIFLS, code.1 << 3 | code.0, "the codes")?;
    for data in 1..=wanted.1 {
        port.has(UARTRIS, RX, 0, "below the receive level")?;
        port.hears(QUEUED, &[data]);
    }
    port.has(UARTRIS, RX, RX, "the receive level")?;
    port.gives(32)?;
    let mut left = 32;
    while port.block.read(UARTRIS).unwrap_or(0) & TX == 0 && left > 0 {
        port.passes(if left == 32 { 1 } else { CHARACTER });
        left -= 1;
    }
    held(left == wanted.0, || {
        format!("codes {code:?}: the transmit interrupt comes at {left}")
    })
}

fn level(wrong: Option<Wrong>) -> Result<(), String> {
    let levels = [4, 8, 16, 24, 28];
    for send in 0..5 {
        let receive = (send + 2) % 5;
        let mut port = Port::opened(wrong, QUEUED, ON)?;
        let wanted = (levels[send], levels[receive]);
        has_levels(&mut port, (send as u32, receive as u32), wanted)?;
    }
    Ok(())
}

/// The choice: they stand for 7/8.
fn level_reserved(wrong: Option<Wrong>) -> Result<(), String> {
    for code in 5..8 {
        let mut port = Port::opened(wrong, QUEUED, ON)?;
        has_levels(&mut port, (code, code), (28, 28))?;
    }
    Ok(())
}

/// The choice: a new level alone sets and clears nothing.
fn level_change(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, QUEUED, ON)?;
    (0..10).for_each(|data| port.hears(QUEUED, &[data]));
    port.writes(UARTIFLS, 0)?;
    port.reads(UARTRIS, 0, "ten wait, and the level is four now")?;
    (0..18).for_each(|data| port.hears(QUEUED, &[data]));
    port.writes(UARTIFLS, 2 << 3)?;
    port.has(UARTRIS, RX, 0, "it never was reached")?;
    port.writes(UARTIFLS, 4 << 3)?;
    port.hears(QUEUED, &[1]);
    port.has(UARTRIS, RX, 0, "29 is above it")
}

fn receive_interrupt(wrong: Option<Wrong>) -> Result<(), String> {
    for (line, level) in [(QUEUED, 16), (PLAIN, 1)] {
        let mut port = Port::opened(wrong, line, ON)?;
        for data in 1..level {
            port.hears(line, &[data]);
            port.reads(UARTRIS, 0, "below the level")?;
        }
        port.hears(line, &[0]);
        port.reads(UARTRIS, RX, "at the level")?;
        if level > 1 {
            port.hears(line, &[0]);
            port.reads(UARTDR, 1, "one is taken")?;
            port.reads(UARTRIS, RX, "still at the level")?;
        }
        port.block.take();
        port.reads(UARTRIS, 0, "below it")?;
    }
    Ok(())
}

/// The choice: only the character that reaches the level does.
fn receive_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, QUEUED, ON)?;
    port.writes(UARTIFLS, 0)?;
    (0..4).for_each(|data| port.hears(QUEUED, &[data]));
    port.reads(UARTRIS, RX, "at the level")?;
    port.writes(UARTICR, RX)?;
    port.hears(QUEUED, &[4]);
    port.reads(UARTRIS, 0, "above it")?;
    port.reads(UARTDR, 0, "one is taken")?;
    port.reads(UARTDR, 1, "and one more")?;
    port.hears(QUEUED, &[5]);
    port.reads(UARTRIS, RX, "at the level again")
}

fn send_interrupt(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, QUEUED, ON)?;
    port.passes(100);
    port.reads(UARTRIS, 0, "an empty queue alone")?;
    port.gives(3)?;
    port.passes(4 * CHARACTER);
    port.reads(UARTRIS, 0, "it never was above the level")?;
    port.gives(17)?;
    port.reads(UARTRIS, 0, "it is")?;
    port.passes(1);
    port.reads(UARTRIS, TX, "it has come down to 16")?;
    port.gives(1)?;
    port.reads(UARTRIS, 0, "it is above the level")?;
    // without the queues
    let mut port = Port::opened(wrong, PLAIN, ON)?;
    port.gives(2)?;
    port.writes(UARTICR, TX)?;
    port.passes(CHARACTER);
    port.reads(UARTRIS, 0, "the room is full")?;
    port.passes(1);
    port.reads(UARTRIS, TX, "it is empty")?;
    port.gives(1)?;
    port.reads(UARTRIS, 0, "it is full again")
}

/// The choice: it does.
fn single_interrupt(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, PLAIN, ON)?;
    port.gives(1)?;
    port.reads(UARTRIS, TX, "there is room for the next one")
}

fn timeout(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, QUEUED, ON)?;
    port.writes(UARTIMSC, RT)?;
    port.hears_bits(&bits_of(QUEUED, 0x61)[..9]);
    port.block.set_rx(true);
    port.passes(10 + 32 * BIT_LONG - 1);
    port.reads(UARTRIS, 0, "a pulse before the end")?;
    port.passes(1);
    port.reads(UARTRIS, RT, "32 bits after it came")?;
    port.reads(UARTDR, 0x61, "it is taken")?;
    port.reads(UARTRIS, 0, "nothing waits")?;
    // characters that follow each other keep it away, and the last one of them ends it
    port.hears(QUEUED, &[1, 2, 3, 4, 5]);
    port.reads(UARTRIS, 0, "one after the other")?;
    port.passes(32 * BIT_LONG);
    port.reads(UARTRIS, RT, "the time has passed")?;
    port.reads(UARTDR, 1, "one is taken")?;
    port.reads(UARTRIS, RT, "others wait")?;
    (0..4).for_each(|_| _ = port.block.take());
    port.reads(UARTRIS, 0, "none waits")?;
    port.passes(64 * BIT_LONG);
    port.reads(UARTRIS, 0, "and none comes")
}

fn timeout_mask(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, QUEUED, ON)?;
    port.hears(QUEUED, &[1]);
    port.passes(33 * BIT_LONG);
    port.reads(UARTRIS, 0, "without its mask")?;
    port.writes(UARTIMSC, RT)?;
    port.hears(QUEUED, &[2]);
    port.passes(33 * BIT_LONG);
    port.reads(UARTRIS, RT, "with it")?;
    port.reads(UARTMIS, RT, "the same")?;
    port.writes(UARTIMSC, 0)?;
    port.reads(UARTRIS, 0, "without it")
}

/// The choice: the time passes, and shows as soon as the mask is set.
fn timeout_late(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, QUEUED, ON)?;
    port.hears(QUEUED, &[1]);
    port.passes(33 * BIT_LONG);
    port.writes(UARTIMSC, RT)?;
    port.reads(UARTRIS, RT, "at once")
}

/// The choice: only a character that is received.
fn timeout_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, QUEUED, ON)?;
    port.writes(UARTIMSC, RT)?;
    port.hears(QUEUED, &[1, 2, 3]);
    port.passes(20 * BIT_LONG);
    port.reads(UARTDR, 1, "one is taken")?;
    port.passes(12 * BIT_LONG);
    port.reads(UARTRIS, RT, "that began nothing")?;
    port.writes(UARTICR, RT)?;
    port.passes(100 * BIT_LONG);
    port.reads(UARTRIS, 0, "nor does this")?;
    port.hears(QUEUED, &[4]);
    port.passes(32 * BIT_LONG);
    port.reads(UARTRIS, RT, "a character does")
}

fn error_interrupt(wrong: Option<Wrong>) -> Result<(), String> {
    let line = QUEUED | PEN;
    for (bit, wanted) in [(9, PE), (10, FE)] {
        let mut port = Port::opened(wrong, line, ON)?;
        let mut bits = bits_of(line, 0x35);
        bits[bit] ^= true;
        port.hears_bits(&bits);
        port.reads(UARTRIS, wanted << 7, "one error")?;
        port.hears_bits(&[true]);
        port.hears(line, &[0x35]);
        port.reads(UARTRIS, wanted << 7, "the next one has none, and it stays")?;
    }
    let mut port = Port::opened(wrong, PLAIN, ON)?;
    port.hears_bits(&[false; 12]);
    port.has(UARTRIS, 1 << 9, 1 << 9, "a break")?;
    port.has(UARTRIS, 1 << 10, 0, "nothing is lost")?;
    port.hears_bits(&[true]);
    port.hears(PLAIN, &[1]);
    port.has(UARTRIS, 1 << 10, 1 << 10, "one is")
}

fn cts_interrupt(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(UARTRIS, 0, "after a reset")?;
    for level in [false, true] {
        port.block.set_cts(level);
        port.reads(UARTRIS, CTSM, "it changes")?;
        port.writes(UARTICR, CTSM)?;
        port.block.set_cts(level);
        port.reads(UARTRIS, 0, "it does not")?;
    }
    Ok(())
}

fn interrupt(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, PLAIN, ON)?;
    port.gives(1)?;
    port.block.set_cts(false);
    port.reads(UARTRIS, TX | CTSM, "two causes")?;
    for (mask, wanted) in [
        (0, 0),
        (RX, 0),
        (TX, TX),
        (CTSM | RX, CTSM),
        (CAUSES, TX | CTSM),
    ] {
        port.writes(UARTIMSC, mask)?;
        port.reads(UARTMIS, wanted, "both")?;
        let found = port.block.is_requested();
        held(found == (wanted != 0), || {
            format!("mask {mask:#x}: the request is {found}")
        })?;
    }
    Ok(())
}

fn clear(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, PLAIN, ON)?;
    port.gives(1)?;
    port.block.set_cts(false);
    port.hears(PLAIN, &[1]);
    for (data, left) in [(0, 0x32), (CTSM, 0x30), (RX | CTSM, TX), (TX, 0)] {
        port.writes(UARTICR, data)?;
        port.reads(UARTRIS, left, "what is left")?;
    }
    port.passes(100);
    port.reads(UARTRIS, 0, "and they stay away")
}

/// The choice: 0.
fn clear_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, PLAIN, ON)?;
    port.gives(1)?;
    port.reads(UARTICR, 0, "with a cause")?;
    port.reads(UARTRIS, TX, "that stays")
}

/// The choice: the data is taken as it is.
fn write_place(wrong: Option<Wrong>) -> Result<(), String> {
    for place in 0..4 {
        let mut port = Port::opened(wrong, PLAIN, ON)?;
        port.hears_bits(&[false; 12]);
        port.hears_bits(&[true]);
        port.reads(UARTDR, 0x500, "a break")?;
        port.writes(UARTRSR + place * PLACE, 0)?;
        port.reads(UARTRSR, 0, "the errors are cleared")?;
        port.has(UARTRIS, 0x280, 0x280, "two causes")?;
        port.writes(UARTICR + place * PLACE, 0x200)?;
        port.has(UARTRIS, 0x280, 0x80, "one is cleared")?;
        port.writes(UARTDR + place * PLACE, 0x3C)?;
        port.passes(1);
        port.sends_a(PLAIN, 0x3C)?;
    }
    Ok(())
}

fn loopback(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, QUEUED, ON | LBE)?;
    port.writes(UARTDR, 0x5C)?;
    port.hears(QUEUED, &[0x11]);
    port.reads(UARTDR, 0x5C, "what the port sends")?;
    port.reads(UARTFR, TXFE | RXFE, "and nothing of the pin")?;
    port.writes(UARTCR + SET, RTS)?;
    port.has(UARTFR, CTS, CTS, "the port is ready for itself")?;
    port.block.set_cts(true);
    port.has(UARTFR, CTS, CTS, "whatever the pin says")?;
    port.writes(UARTCR + CLEAR, RTS)?;
    port.has(UARTFR, CTS, 0, "it is not ready")
}

/// The choice: they show what the port sends.
fn loopback_pin(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, QUEUED, ON | LBE | RTS)?;
    port.writes(UARTDR, 0x5C)?;
    port.passes(1);
    port.sends_a(QUEUED, 0x5C)?;
    port.is_level("rts", false, "ready")
}

/// The choice: the outputs hold what is written, and the inputs read 0 and never change.
fn modem(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, QUEUED, ON | LBE)?;
    for outputs in [0x3400, 0x1000, 0] {
        port.writes(UARTCR, ON | LBE | outputs)?;
        port.reads(UARTCR, ON | LBE | outputs, "it holds them")?;
        port.has(UARTFR, 0x106, 0, "the inputs")?;
        port.has(UARTRIS, 0x00D, 0, "no change")?;
    }
    Ok(())
}

/// The choice: the bits hold what is written, and do nothing.
fn irda(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, QUEUED, ON | 6)?;
    port.writes(UARTILPR, 1)?;
    port.reads(UARTCR, ON | 6, "written")?;
    port.writes(UARTDR, 0x5C)?;
    port.passes(1);
    port.sends_a(QUEUED, 0x5C)?;
    port.hears(QUEUED, &[0x5D]);
    port.reads(UARTDR, 0x5D, "the pin is heard")
}

fn dma_receive(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, QUEUED, UARTEN | RXE)?;
    port.writes(UARTIFLS, 0)?;
    port.writes(UARTDMACR, RXDMAE)?;
    port.requests([false; 4], "nothing has come")?;
    for (count, burst) in [(1, false), (2, false), (3, false)] {
        port.hears(QUEUED, &[count]);
        port.requests([true, burst, false, false], "fewer than the level")?;
    }
    port.hears(QUEUED, &[4, 5]);
    port.requests([true, true, false, false], "more than the level")?;
    port.writes(UARTDMACR, 0)?;
    port.requests([false; 4], "it is not enabled")?;
    let mut port = Port::opened(wrong, PLAIN, UARTEN | RXE)?;
    port.writes(UARTDMACR, RXDMAE)?;
    port.hears(PLAIN, &[1]);
    port.requests([true, false, false, false], "no bursts without the queues")
}

fn dma_send(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, QUEUED, UARTEN)?;
    port.writes(UARTIFLS, 4)?;
    port.writes(UARTDMACR, TXDMAE)?;
    port.requests([false, false, true, true], "nothing waits")?;
    port.gives(27)?;
    port.requests([false, false, true, true], "below the level")?;
    port.gives(2)?;
    port.requests([false, false, true, false], "above it")?;
    port.gives(3)?;
    port.requests([false; 4], "no room")?;
    let mut port = Port::opened(wrong, PLAIN, UARTEN)?;
    port.writes(UARTDMACR, TXDMAE)?;
    port.gives(1)?;
    port.requests([false, false, true, false], "past the room, and no bursts")?;
    port.gives(1)?;
    port.requests([false; 4], "no room")
}

/// The choice: it does.
fn dma_level(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, QUEUED, UARTEN | RXE)?;
    port.writes(UARTIFLS, 0)?;
    port.writes(UARTDMACR, RXDMAE | TXDMAE)?;
    port.hears(QUEUED, &[1, 2, 3, 4]);
    port.gives(4)?;
    port.requests([true, true, true, true], "at both levels")?;
    port.gives(1)?;
    port.reads(UARTDR, 1, "one is taken")?;
    port.requests([true, false, true, false], "beside them")
}

fn dma_off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, QUEUED, ON)?;
    port.writes(UARTDMACR, RXDMAE | TXDMAE)?;
    port.hears(QUEUED, &[1]);
    port.requests([true, false, true, true], "it is on")?;
    port.writes(UARTCR + CLEAR, UARTEN)?;
    port.requests([false; 4], "it is not")
}

fn dma_error(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::opened(wrong, QUEUED, ON)?;
    port.writes(UARTDMACR, RXDMAE | TXDMAE | DMAONERR)?;
    port.hears_bits(&[false; 12]);
    port.requests([true, false, true, true], "an error that is not enabled")?;
    port.writes(UARTIMSC, 1 << 9)?;
    port.requests([false, false, true, true], "one that is")?;
    port.writes(UARTICR, 1 << 9)?;
    port.requests([true, false, true, true], "it is cleared")?;
    port.writes(UARTIMSC, CAUSES)?;
    port.requests([false, false, true, true], "another error")?;
    port.writes(UARTDMACR, RXDMAE | TXDMAE)?;
    port.requests([true, false, true, true], "errors do not matter")
}

fn identity(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (index, wanted) in [0x11, 0x10, 0x34, 0, 0x0D, 0xF0, 0x05, 0xB1]
        .into_iter()
        .enumerate()
    {
        port.reads(UARTPERIPHID0 + 4 * index as u64, wanted, "the block")?;
    }
    Ok(())
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for why in ["after a power-up", "after a reset"] {
        for offset in [
            UARTRSR, UARTILPR, UARTIBRD, UARTFBRD, UARTLCR_H, UARTIMSC, UARTRIS, UARTMIS, UARTDMACR,
        ] {
            port.reads(offset, 0, why)?;
        }
        port.reads(UARTCR, 0x300, why)?;
        port.reads(UARTIFLS, 0x12, why)?;
        port.reads(UARTFR, 0x90, why)?;
        port.is_level("tx", true, why)?;
        port.is_level("rts", true, why)?;
        for offset in [
            UARTILPR, UARTIBRD, UARTFBRD, UARTCR, UARTIFLS, UARTIMSC, UARTDMACR,
        ] {
            port.writes(offset, 1)?;
        }
        port.writes(UARTLCR_H, QUEUED)?;
        port.writes(UARTCR, ON)?;
        port.gives(5)?;
        port.hears_bits(&[false; 12]);
        port.hears_bits(&[true]);
        port.reads(UARTDR, 0x500, "a break")?;
        port.block.reset();
    }
    Ok(())
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/rp2040-uart-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
