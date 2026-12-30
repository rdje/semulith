//! The contract checks of the older serial port, realized (`MCU-NRF52833.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::nrf52_bus`] has the rules that all devices of the chip share, and
//! [`wrong`] has the ports that each break one of the contract's obligations.
//!
//! Where the product specification leaves a point open, the examination holds the model to its own choice, which is
//! not a fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::nrf52_bus::tests::Fault;
use crate::nrf52_bus::{INTENSET, SHORTS};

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
        id: "CHK-UART-TASK-POS",
        obligation: "OB-UART-TASK",
        evidence: Evidence::Keeps(task),
    },
    ContractCheck {
        id: "CHK-UART-TASK-NEG",
        obligation: "OB-UART-TASK",
        evidence: Evidence::Refuses(task, Wrong::Bus(Fault::TasksStandStill)),
    },
    ContractCheck {
        id: "CHK-UART-TASK-OTHER-POS",
        obligation: "OB-UART-TASK-OTHER",
        evidence: Evidence::Keeps(task_other),
    },
    ContractCheck {
        id: "CHK-UART-TASK-OTHER-NEG",
        obligation: "OB-UART-TASK-OTHER",
        evidence: Evidence::Refuses(task_other, Wrong::Bus(Fault::AnyValueStarts)),
    },
    ContractCheck {
        id: "CHK-UART-TASK-READ-POS",
        obligation: "OB-UART-TASK-READ",
        evidence: Evidence::Keeps(task_read),
    },
    ContractCheck {
        id: "CHK-UART-TASK-READ-NEG",
        obligation: "OB-UART-TASK-READ",
        evidence: Evidence::Refuses(task_read, Wrong::Bus(Fault::TasksReadOne)),
    },
    ContractCheck {
        id: "CHK-UART-EVENT-POS",
        obligation: "OB-UART-EVENT",
        evidence: Evidence::Keeps(event),
    },
    ContractCheck {
        id: "CHK-UART-EVENT-NEG",
        obligation: "OB-UART-EVENT",
        evidence: Evidence::Refuses(event, Wrong::Bus(Fault::EventsFade)),
    },
    ContractCheck {
        id: "CHK-UART-EVENT-OTHER-POS",
        obligation: "OB-UART-EVENT-OTHER",
        evidence: Evidence::Keeps(event_other),
    },
    ContractCheck {
        id: "CHK-UART-EVENT-OTHER-NEG",
        obligation: "OB-UART-EVENT-OTHER",
        evidence: Evidence::Refuses(event_other, Wrong::Bus(Fault::AnyValueClears)),
    },
    ContractCheck {
        id: "CHK-UART-EVENT-AGAIN-POS",
        obligation: "OB-UART-EVENT-AGAIN",
        evidence: Evidence::Keeps(event_again),
    },
    ContractCheck {
        id: "CHK-UART-EVENT-AGAIN-NEG",
        obligation: "OB-UART-EVENT-AGAIN",
        evidence: Evidence::Refuses(event_again, Wrong::Bus(Fault::KeptEventsAreSilent)),
    },
    ContractCheck {
        id: "CHK-UART-INTERRUPT-POS",
        obligation: "OB-UART-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-UART-INTERRUPT-NEG",
        obligation: "OB-UART-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::Bus(Fault::EveryEventInterrupts)),
    },
    ContractCheck {
        id: "CHK-UART-INTERRUPT-END-POS",
        obligation: "OB-UART-INTERRUPT-END",
        evidence: Evidence::Keeps(interrupt_end),
    },
    ContractCheck {
        id: "CHK-UART-INTERRUPT-END-NEG",
        obligation: "OB-UART-INTERRUPT-END",
        evidence: Evidence::Refuses(interrupt_end, Wrong::Bus(Fault::InterruptsLinger)),
    },
    ContractCheck {
        id: "CHK-UART-ENABLE-POS",
        obligation: "OB-UART-ENABLE",
        evidence: Evidence::Keeps(enable),
    },
    ContractCheck {
        id: "CHK-UART-ENABLE-NEG",
        obligation: "OB-UART-ENABLE",
        evidence: Evidence::Refuses(enable, Wrong::Bus(Fault::SetWritesAll)),
    },
    ContractCheck {
        id: "CHK-UART-ENABLE-READ-POS",
        obligation: "OB-UART-ENABLE-READ",
        evidence: Evidence::Keeps(enable_read),
    },
    ContractCheck {
        id: "CHK-UART-ENABLE-READ-NEG",
        obligation: "OB-UART-ENABLE-READ",
        evidence: Evidence::Refuses(enable_read, Wrong::Bus(Fault::EnabledReadsZero)),
    },
    ContractCheck {
        id: "CHK-UART-SHORTCUT-POS",
        obligation: "OB-UART-SHORTCUT",
        evidence: Evidence::Keeps(shortcut),
    },
    ContractCheck {
        id: "CHK-UART-SHORTCUT-NEG",
        obligation: "OB-UART-SHORTCUT",
        evidence: Evidence::Refuses(shortcut, Wrong::Bus(Fault::ShortcutsAreOpen)),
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
        id: "CHK-UART-SWITCH-POS",
        obligation: "OB-UART-SWITCH",
        evidence: Evidence::Keeps(switch),
    },
    ContractCheck {
        id: "CHK-UART-SWITCH-NEG",
        obligation: "OB-UART-SWITCH",
        evidence: Evidence::Refuses(switch, Wrong::PinsAreAlwaysUsed),
    },
    ContractCheck {
        id: "CHK-UART-SWITCH-OTHER-POS",
        obligation: "OB-UART-SWITCH-OTHER",
        evidence: Evidence::Keeps(switch_other),
    },
    ContractCheck {
        id: "CHK-UART-SWITCH-OTHER-NEG",
        obligation: "OB-UART-SWITCH-OTHER",
        evidence: Evidence::Refuses(switch_other, Wrong::AnyValueEnables),
    },
    ContractCheck {
        id: "CHK-UART-SWITCH-TASKS-POS",
        obligation: "OB-UART-SWITCH-TASKS",
        evidence: Evidence::Keeps(switch_tasks),
    },
    ContractCheck {
        id: "CHK-UART-SWITCH-TASKS-NEG",
        obligation: "OB-UART-SWITCH-TASKS",
        evidence: Evidence::Refuses(switch_tasks, Wrong::TasksWorkAnyway),
    },
    ContractCheck {
        id: "CHK-UART-SWITCH-BUSY-POS",
        obligation: "OB-UART-SWITCH-BUSY",
        evidence: Evidence::Keeps(switch_busy),
    },
    ContractCheck {
        id: "CHK-UART-SWITCH-BUSY-NEG",
        obligation: "OB-UART-SWITCH-BUSY",
        evidence: Evidence::Refuses(switch_busy, Wrong::TheQueueOutlivesTheSwitch),
    },
    ContractCheck {
        id: "CHK-UART-PINS-POS",
        obligation: "OB-UART-PINS",
        evidence: Evidence::Keeps(pins),
    },
    ContractCheck {
        id: "CHK-UART-PINS-NEG",
        obligation: "OB-UART-PINS",
        evidence: Evidence::Refuses(pins, Wrong::OnePortOfPins),
    },
    ContractCheck {
        id: "CHK-UART-PINS-WHEN-POS",
        obligation: "OB-UART-PINS-WHEN",
        evidence: Evidence::Keeps(pins_when),
    },
    ContractCheck {
        id: "CHK-UART-PINS-WHEN-NEG",
        obligation: "OB-UART-PINS-WHEN",
        evidence: Evidence::Refuses(pins_when, Wrong::PinsStayWhileItIsOn),
    },
    ContractCheck {
        id: "CHK-UART-PINS-NONE-POS",
        obligation: "OB-UART-PINS-NONE",
        evidence: Evidence::Keeps(pins_none),
    },
    ContractCheck {
        id: "CHK-UART-PINS-NONE-NEG",
        obligation: "OB-UART-PINS-NONE",
        evidence: Evidence::Refuses(pins_none, Wrong::NothingIsZero),
    },
    ContractCheck {
        id: "CHK-UART-BAUD-POS",
        obligation: "OB-UART-BAUD",
        evidence: Evidence::Keeps(baud),
    },
    ContractCheck {
        id: "CHK-UART-BAUD-NEG",
        obligation: "OB-UART-BAUD",
        evidence: Evidence::Refuses(baud, Wrong::RoundsTheBit),
    },
    ContractCheck {
        id: "CHK-UART-BAUD-OTHER-POS",
        obligation: "OB-UART-BAUD-OTHER",
        evidence: Evidence::Keeps(baud_other),
    },
    ContractCheck {
        id: "CHK-UART-BAUD-OTHER-NEG",
        obligation: "OB-UART-BAUD-OTHER",
        evidence: Evidence::Refuses(baud_other, Wrong::TakesTheTableOnly),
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
        evidence: Evidence::Refuses(parity, Wrong::ParityIsAlwaysEven),
    },
    ContractCheck {
        id: "CHK-UART-PARITY-OTHER-POS",
        obligation: "OB-UART-PARITY-OTHER",
        evidence: Evidence::Keeps(parity_other),
    },
    ContractCheck {
        id: "CHK-UART-PARITY-OTHER-NEG",
        obligation: "OB-UART-PARITY-OTHER",
        evidence: Evidence::Refuses(parity_other, Wrong::AnyValueIsParity),
    },
    ContractCheck {
        id: "CHK-UART-STOP-BITS-POS",
        obligation: "OB-UART-STOP-BITS",
        evidence: Evidence::Keeps(stop_bits),
    },
    ContractCheck {
        id: "CHK-UART-STOP-BITS-NEG",
        obligation: "OB-UART-STOP-BITS",
        evidence: Evidence::Refuses(stop_bits, Wrong::OneStopBit),
    },
    ContractCheck {
        id: "CHK-UART-CHANGE-POS",
        obligation: "OB-UART-CHANGE",
        evidence: Evidence::Keeps(change),
    },
    ContractCheck {
        id: "CHK-UART-CHANGE-NEG",
        obligation: "OB-UART-CHANGE",
        evidence: Evidence::Refuses(change, Wrong::NewFormatAtOnce),
    },
    ContractCheck {
        id: "CHK-UART-START-TIME-POS",
        obligation: "OB-UART-START-TIME",
        evidence: Evidence::Keeps(start_time),
    },
    ContractCheck {
        id: "CHK-UART-START-TIME-NEG",
        obligation: "OB-UART-START-TIME",
        evidence: Evidence::Refuses(start_time, Wrong::StartsAtOnce),
    },
    ContractCheck {
        id: "CHK-UART-SEND-POS",
        obligation: "OB-UART-SEND",
        evidence: Evidence::Keeps(send),
    },
    ContractCheck {
        id: "CHK-UART-SEND-NEG",
        obligation: "OB-UART-SEND",
        evidence: Evidence::Refuses(send, Wrong::SendsTheByteBefore),
    },
    ContractCheck {
        id: "CHK-UART-SENT-POS",
        obligation: "OB-UART-SENT",
        evidence: Evidence::Keeps(sent),
    },
    ContractCheck {
        id: "CHK-UART-SENT-NEG",
        obligation: "OB-UART-SENT",
        evidence: Evidence::Refuses(sent, Wrong::ReadyWithTheFirstBit),
    },
    ContractCheck {
        id: "CHK-UART-SEND-EARLY-POS",
        obligation: "OB-UART-SEND-EARLY",
        evidence: Evidence::Keeps(send_early),
    },
    ContractCheck {
        id: "CHK-UART-SEND-EARLY-NEG",
        obligation: "OB-UART-SEND-EARLY",
        evidence: Evidence::Refuses(send_early, Wrong::SecondByteWaits),
    },
    ContractCheck {
        id: "CHK-UART-SEND-OFF-POS",
        obligation: "OB-UART-SEND-OFF",
        evidence: Evidence::Keeps(send_off),
    },
    ContractCheck {
        id: "CHK-UART-SEND-OFF-NEG",
        obligation: "OB-UART-SEND-OFF",
        evidence: Evidence::Refuses(send_off, Wrong::StoppedOnesKeepTheByte),
    },
    ContractCheck {
        id: "CHK-UART-SEND-AGAIN-POS",
        obligation: "OB-UART-SEND-AGAIN",
        evidence: Evidence::Keeps(send_again),
    },
    ContractCheck {
        id: "CHK-UART-SEND-AGAIN-NEG",
        obligation: "OB-UART-SEND-AGAIN",
        evidence: Evidence::Refuses(send_again, Wrong::SecondStartBeginsAnew),
    },
    ContractCheck {
        id: "CHK-UART-SEND-STOP-POS",
        obligation: "OB-UART-SEND-STOP",
        evidence: Evidence::Keeps(send_stop),
    },
    ContractCheck {
        id: "CHK-UART-SEND-STOP-NEG",
        obligation: "OB-UART-SEND-STOP",
        evidence: Evidence::Refuses(send_stop, Wrong::StopWaitsForTheByte),
    },
    ContractCheck {
        id: "CHK-UART-STOP-BYTE-POS",
        obligation: "OB-UART-STOP-BYTE",
        evidence: Evidence::Keeps(stop_byte),
    },
    ContractCheck {
        id: "CHK-UART-STOP-BYTE-NEG",
        obligation: "OB-UART-STOP-BYTE",
        evidence: Evidence::Refuses(stop_byte, Wrong::CutBytesAreReady),
    },
    ContractCheck {
        id: "CHK-UART-CTS-POS",
        obligation: "OB-UART-CTS",
        evidence: Evidence::Keeps(cts),
    },
    ContractCheck {
        id: "CHK-UART-CTS-NEG",
        obligation: "OB-UART-CTS",
        evidence: Evidence::Refuses(cts, Wrong::CtsIsIgnored),
    },
    ContractCheck {
        id: "CHK-UART-CTS-EVENTS-POS",
        obligation: "OB-UART-CTS-EVENTS",
        evidence: Evidence::Keeps(cts_events),
    },
    ContractCheck {
        id: "CHK-UART-CTS-EVENTS-NEG",
        obligation: "OB-UART-CTS-EVENTS",
        evidence: Evidence::Refuses(cts_events, Wrong::CtsEventsExchanged),
    },
    ContractCheck {
        id: "CHK-UART-CTS-FIRST-POS",
        obligation: "OB-UART-CTS-FIRST",
        evidence: Evidence::Keeps(cts_first),
    },
    ContractCheck {
        id: "CHK-UART-CTS-FIRST-NEG",
        obligation: "OB-UART-CTS-FIRST",
        evidence: Evidence::Refuses(cts_first, Wrong::FirstLevelIsSilent),
    },
    ContractCheck {
        id: "CHK-UART-FLOW-OFF-POS",
        obligation: "OB-UART-FLOW-OFF",
        evidence: Evidence::Keeps(flow_off),
    },
    ContractCheck {
        id: "CHK-UART-FLOW-OFF-NEG",
        obligation: "OB-UART-FLOW-OFF",
        evidence: Evidence::Refuses(flow_off, Wrong::CtsAlwaysCounts),
    },
    ContractCheck {
        id: "CHK-UART-RTS-OFF-POS",
        obligation: "OB-UART-RTS-OFF",
        evidence: Evidence::Keeps(rts_off),
    },
    ContractCheck {
        id: "CHK-UART-RTS-OFF-NEG",
        obligation: "OB-UART-RTS-OFF",
        evidence: Evidence::Refuses(rts_off, Wrong::RtsRestsAtOne),
    },
    ContractCheck {
        id: "CHK-UART-RECEIVE-POS",
        obligation: "OB-UART-RECEIVE",
        evidence: Evidence::Keeps(receive),
    },
    ContractCheck {
        id: "CHK-UART-RECEIVE-NEG",
        obligation: "OB-UART-RECEIVE",
        evidence: Evidence::Refuses(receive, Wrong::BytesAreSilent),
    },
    ContractCheck {
        id: "CHK-UART-RECEIVE-AGAIN-POS",
        obligation: "OB-UART-RECEIVE-AGAIN",
        evidence: Evidence::Keeps(receive_again),
    },
    ContractCheck {
        id: "CHK-UART-RECEIVE-AGAIN-NEG",
        obligation: "OB-UART-RECEIVE-AGAIN",
        evidence: Evidence::Refuses(receive_again, Wrong::SecondStartLosesTheQueue),
    },
    ContractCheck {
        id: "CHK-UART-QUEUE-POS",
        obligation: "OB-UART-QUEUE",
        evidence: Evidence::Keeps(queue),
    },
    ContractCheck {
        id: "CHK-UART-QUEUE-NEG",
        obligation: "OB-UART-QUEUE",
        evidence: Evidence::Refuses(queue, Wrong::EveryArrivalIsReady),
    },
    ContractCheck {
        id: "CHK-UART-QUEUE-SIZE-POS",
        obligation: "OB-UART-QUEUE-SIZE",
        evidence: Evidence::Keeps(queue_size),
    },
    ContractCheck {
        id: "CHK-UART-QUEUE-SIZE-NEG",
        obligation: "OB-UART-QUEUE-SIZE",
        evidence: Evidence::Refuses(queue_size, Wrong::QueueOfFive),
    },
    ContractCheck {
        id: "CHK-UART-READ-EMPTY-POS",
        obligation: "OB-UART-READ-EMPTY",
        evidence: Evidence::Keeps(read_empty),
    },
    ContractCheck {
        id: "CHK-UART-READ-EMPTY-NEG",
        obligation: "OB-UART-READ-EMPTY",
        evidence: Evidence::Refuses(read_empty, Wrong::EmptyReadsZero),
    },
    ContractCheck {
        id: "CHK-UART-READ-WHEN-POS",
        obligation: "OB-UART-READ-WHEN",
        evidence: Evidence::Keeps(read_when),
    },
    ContractCheck {
        id: "CHK-UART-READ-WHEN-NEG",
        obligation: "OB-UART-READ-WHEN",
        evidence: Evidence::Refuses(read_when, Wrong::TheNextOneTakesTime),
    },
    ContractCheck {
        id: "CHK-UART-OVERRUN-POS",
        obligation: "OB-UART-OVERRUN",
        evidence: Evidence::Keeps(overrun),
    },
    ContractCheck {
        id: "CHK-UART-OVERRUN-NEG",
        obligation: "OB-UART-OVERRUN",
        evidence: Evidence::Refuses(overrun, Wrong::LossesAreSilent),
    },
    ContractCheck {
        id: "CHK-UART-OVERRUN-WHICH-POS",
        obligation: "OB-UART-OVERRUN-WHICH",
        evidence: Evidence::Keeps(overrun_which),
    },
    ContractCheck {
        id: "CHK-UART-OVERRUN-WHICH-NEG",
        obligation: "OB-UART-OVERRUN-WHICH",
        evidence: Evidence::Refuses(overrun_which, Wrong::NewBytesAreLost),
    },
    ContractCheck {
        id: "CHK-UART-RTS-POS",
        obligation: "OB-UART-RTS",
        evidence: Evidence::Keeps(rts),
    },
    ContractCheck {
        id: "CHK-UART-RTS-NEG",
        obligation: "OB-UART-RTS",
        evidence: Evidence::Refuses(rts, Wrong::RtsIgnoresTheQueue),
    },
    ContractCheck {
        id: "CHK-UART-RTS-AGAIN-POS",
        obligation: "OB-UART-RTS-AGAIN",
        evidence: Evidence::Keeps(rts_again),
    },
    ContractCheck {
        id: "CHK-UART-RTS-AGAIN-NEG",
        obligation: "OB-UART-RTS-AGAIN",
        evidence: Evidence::Refuses(rts_again, Wrong::RtsReturnsEarly),
    },
    ContractCheck {
        id: "CHK-UART-STOP-POS",
        obligation: "OB-UART-STOP",
        evidence: Evidence::Keeps(stop),
    },
    ContractCheck {
        id: "CHK-UART-STOP-NEG",
        obligation: "OB-UART-STOP",
        evidence: Evidence::Refuses(stop, Wrong::StopsAtOnce),
    },
    ContractCheck {
        id: "CHK-UART-STOP-TIME-POS",
        obligation: "OB-UART-STOP-TIME",
        evidence: Evidence::Keeps(stop_time),
    },
    ContractCheck {
        id: "CHK-UART-STOP-TIME-NEG",
        obligation: "OB-UART-STOP-TIME",
        evidence: Evidence::Refuses(stop_time, Wrong::StopsAfterFiveBytes),
    },
    ContractCheck {
        id: "CHK-UART-STOPPED-POS",
        obligation: "OB-UART-STOPPED",
        evidence: Evidence::Keeps(stopped),
    },
    ContractCheck {
        id: "CHK-UART-STOPPED-NEG",
        obligation: "OB-UART-STOPPED",
        evidence: Evidence::Refuses(stopped, Wrong::StoppedOnesAreSilent),
    },
    ContractCheck {
        id: "CHK-UART-STOP-START-POS",
        obligation: "OB-UART-STOP-START",
        evidence: Evidence::Keeps(stop_start),
    },
    ContractCheck {
        id: "CHK-UART-STOP-START-NEG",
        obligation: "OB-UART-STOP-START",
        evidence: Evidence::Refuses(stop_start, Wrong::StopOutlivesTheStart),
    },
    ContractCheck {
        id: "CHK-UART-SUSPEND-POS",
        obligation: "OB-UART-SUSPEND",
        evidence: Evidence::Keeps(suspend),
    },
    ContractCheck {
        id: "CHK-UART-SUSPEND-NEG",
        obligation: "OB-UART-SUSPEND",
        evidence: Evidence::Refuses(suspend, Wrong::SuspendCutsTheByte),
    },
    ContractCheck {
        id: "CHK-UART-RESUME-POS",
        obligation: "OB-UART-RESUME",
        evidence: Evidence::Keeps(resume),
    },
    ContractCheck {
        id: "CHK-UART-RESUME-NEG",
        obligation: "OB-UART-RESUME",
        evidence: Evidence::Refuses(resume, Wrong::SuspendedOnesStaySo),
    },
    ContractCheck {
        id: "CHK-UART-SUSPEND-BYTE-POS",
        obligation: "OB-UART-SUSPEND-BYTE",
        evidence: Evidence::Keeps(suspend_byte),
    },
    ContractCheck {
        id: "CHK-UART-SUSPEND-BYTE-NEG",
        obligation: "OB-UART-SUSPEND-BYTE",
        evidence: Evidence::Refuses(suspend_byte, Wrong::SuspendDropsTheByte),
    },
    ContractCheck {
        id: "CHK-UART-SUSPEND-START-POS",
        obligation: "OB-UART-SUSPEND-START",
        evidence: Evidence::Keeps(suspend_start),
    },
    ContractCheck {
        id: "CHK-UART-SUSPEND-START-NEG",
        obligation: "OB-UART-SUSPEND-START",
        evidence: Evidence::Refuses(suspend_start, Wrong::SuspendOutlivesTheStart),
    },
    ContractCheck {
        id: "CHK-UART-SAMPLE-POS",
        obligation: "OB-UART-SAMPLE",
        evidence: Evidence::Keeps(sample),
    },
    ContractCheck {
        id: "CHK-UART-SAMPLE-NEG",
        obligation: "OB-UART-SAMPLE",
        evidence: Evidence::Refuses(sample, Wrong::ReadsAtTheBeginning),
    },
    ContractCheck {
        id: "CHK-UART-LINE-LOW-POS",
        obligation: "OB-UART-LINE-LOW",
        evidence: Evidence::Keeps(line_low),
    },
    ContractCheck {
        id: "CHK-UART-LINE-LOW-NEG",
        obligation: "OB-UART-LINE-LOW",
        evidence: Evidence::Refuses(line_low, Wrong::LowLinesAreBytes),
    },
    ContractCheck {
        id: "CHK-UART-PARITY-ERROR-POS",
        obligation: "OB-UART-PARITY-ERROR",
        evidence: Evidence::Keeps(parity_error),
    },
    ContractCheck {
        id: "CHK-UART-PARITY-ERROR-NEG",
        obligation: "OB-UART-PARITY-ERROR",
        evidence: Evidence::Refuses(parity_error, Wrong::BadParityIsSilent),
    },
    ContractCheck {
        id: "CHK-UART-PARITY-BYTE-POS",
        obligation: "OB-UART-PARITY-BYTE",
        evidence: Evidence::Keeps(parity_byte),
    },
    ContractCheck {
        id: "CHK-UART-PARITY-BYTE-NEG",
        obligation: "OB-UART-PARITY-BYTE",
        evidence: Evidence::Refuses(parity_byte, Wrong::BadParityIsLost),
    },
    ContractCheck {
        id: "CHK-UART-FRAMING-POS",
        obligation: "OB-UART-FRAMING",
        evidence: Evidence::Keeps(framing),
    },
    ContractCheck {
        id: "CHK-UART-FRAMING-NEG",
        obligation: "OB-UART-FRAMING",
        evidence: Evidence::Refuses(framing, Wrong::BadStopsAreSilent),
    },
    ContractCheck {
        id: "CHK-UART-FRAMING-BYTE-POS",
        obligation: "OB-UART-FRAMING-BYTE",
        evidence: Evidence::Keeps(framing_byte),
    },
    ContractCheck {
        id: "CHK-UART-FRAMING-BYTE-NEG",
        obligation: "OB-UART-FRAMING-BYTE",
        evidence: Evidence::Refuses(framing_byte, Wrong::BadStopsAreKept),
    },
    ContractCheck {
        id: "CHK-UART-SECOND-STOP-POS",
        obligation: "OB-UART-SECOND-STOP",
        evidence: Evidence::Keeps(second_stop),
    },
    ContractCheck {
        id: "CHK-UART-SECOND-STOP-NEG",
        obligation: "OB-UART-SECOND-STOP",
        evidence: Evidence::Refuses(second_stop, Wrong::ReadsBothStops),
    },
    ContractCheck {
        id: "CHK-UART-LINE-BREAK-POS",
        obligation: "OB-UART-LINE-BREAK",
        evidence: Evidence::Keeps(line_break),
    },
    ContractCheck {
        id: "CHK-UART-LINE-BREAK-NEG",
        obligation: "OB-UART-LINE-BREAK",
        evidence: Evidence::Refuses(line_break, Wrong::BreaksAreSilent),
    },
    ContractCheck {
        id: "CHK-UART-ERRORS-GO-ON-POS",
        obligation: "OB-UART-ERRORS-GO-ON",
        evidence: Evidence::Keeps(errors_go_on),
    },
    ContractCheck {
        id: "CHK-UART-ERRORS-GO-ON-NEG",
        obligation: "OB-UART-ERRORS-GO-ON",
        evidence: Evidence::Refuses(errors_go_on, Wrong::ErrorsStop),
    },
    ContractCheck {
        id: "CHK-UART-ERRORS-CLEAR-POS",
        obligation: "OB-UART-ERRORS-CLEAR",
        evidence: Evidence::Keeps(errors_clear),
    },
    ContractCheck {
        id: "CHK-UART-ERRORS-CLEAR-NEG",
        obligation: "OB-UART-ERRORS-CLEAR",
        evidence: Evidence::Refuses(errors_clear, Wrong::WritesTheErrors),
    },
    ContractCheck {
        id: "CHK-UART-SEND-READ-POS",
        obligation: "OB-UART-SEND-READ",
        evidence: Evidence::Keeps(send_read),
    },
    ContractCheck {
        id: "CHK-UART-SEND-READ-NEG",
        obligation: "OB-UART-SEND-READ",
        evidence: Evidence::Refuses(send_read, Wrong::TxdReadsItsByte),
    },
    ContractCheck {
        id: "CHK-UART-RESET-POS",
        obligation: "OB-UART-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-UART-RESET-NEG",
        obligation: "OB-UART-RESET",
        evidence: Evidence::Refuses(reset, Wrong::ResetKeepsTheSpeed),
    },
];

/// The table of `BAUDRATE`: each value with its actual rate.
const SPEEDS: [(u32, u64); 18] = [
    (0x0004_F000, 1205),
    (0x0009_D000, 2396),
    (0x0013_B000, 4808),
    (0x0027_5000, 9598),
    (0x003B_0000, 14414),
    (0x004E_A000, 19208),
    (0x0075_F000, 28829),
    (0x0080_0000, 31250),
    (0x009D_5000, 38462),
    (0x00E5_0000, 55944),
    (0x00EB_F000, 57762),
    (0x013A_9000, 76923),
    (0x01D7_E000, 115_942),
    (0x03AF_B000, 231_884),
    (0x0400_0000, 250_000),
    (0x075F_7000, 470_588),
    (0x0EBE_D000, 941_176),
    (0x1000_0000, 1_000_000),
];

/// Cycles of a bit at the speed after a reset, and of a byte without parity.
const BIT: u64 = 64;
const BYTE: u64 = 10 * BIT;

impl Port {
    fn runs(&mut self, task: u32) -> Result<(), String> {
        self.writes(4 * u64::from(task), 1)
    }

    /// Which events have happened, and their registers are clear again.
    fn takes(&mut self) -> u32 {
        let kept = self.block.port.signals.kept();
        (0..32)
            .filter(|event| kept >> event & 1 != 0)
            .for_each(|event| {
                let place = 0x100 + 4 * event;
                self.writes(place, 0).expect("it is a register");
            });
        kept
    }

    /// Exactly these events have happened since the last look.
    fn has(&mut self, events: &[u32], why: &str) -> Result<(), String> {
        let wanted = events.iter().fold(0, |all, event| all | 1 << event);
        let found = self.takes();
        held(found == wanted, || {
            format!("{why}: the events {found:#x}, not {wanted:#x}")
        })
    }

    /// The transmitter works, and this byte is on its way.
    fn sending(&mut self, byte: u8) -> Result<(), String> {
        self.runs(STARTTX)?;
        self.block.advance(START);
        self.sends(byte)
    }

    /// The next byte.
    fn sends(&mut self, byte: u8) -> Result<(), String> {
        self.writes(TXD, byte.into())?;
        self.block.advance(0);
        Ok(())
    }

    /// The level of TXD in the middle of each of so many bits, the first one lowest.
    fn line(&mut self, bits: u32, cycles: u64) -> u32 {
        (0..bits).fold(0, |line, n| {
            self.block.advance(cycles / 2);
            let level = u32::from(self.block.tx());
            self.block.advance(cycles - cycles / 2);
            line | level << n
        })
    }

    /// The line has these levels for so many bits.
    fn shows(&mut self, wanted: u32, bits: u32, why: &str) -> Result<(), String> {
        let found = self.line(bits, BIT);
        held(found == wanted, || {
            format!("{why}: {found:#b}, not {wanted:#b}")
        })
    }

    /// The line rests for the time of two bytes.
    fn is_silent(&mut self, why: &str) -> Result<(), String> {
        self.shows(0xF_FFFF, 20, why)
    }

    /// The receiver works.
    fn receives(&mut self) -> Result<(), String> {
        self.runs(STARTRX)?;
        self.block.advance(START);
        self.has(&[], "it has begun")
    }

    /// RXD has the levels of so many bits, the first one lowest, and is 1 afterwards.
    fn hears(&mut self, line: u32, bits: u32) {
        for n in 0..bits {
            self.block.set_rx(line >> n & 1 != 0);
            self.block.advance(BIT);
        }
        self.block.set_rx(true);
    }

    /// Bytes arrive in the format after a reset.
    fn arrive(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.hears(1 << 9 | u32::from(*byte) << 1, 10);
        }
    }

    /// The program reads these bytes, each as soon as its event has happened, and no more come.
    fn gets(&mut self, bytes: &[u8], why: &str) -> Result<(), String> {
        for byte in bytes {
            self.has(&[RXDRDY], why)?;
            self.reads(RXD, (*byte).into(), why)?;
        }
        self.has(&[], why)
    }

    fn asks(&self, wanted: bool, why: &str) -> Result<(), String> {
        let found = !self.block.rts();
        held(found == wanted, || {
            format!("{why}: RTS asks for more: {found}")
        })
    }

    /// So many written bytes were lost.
    fn has_lost(&self, wanted: u64) -> Result<(), String> {
        let found = self.block.port.lost();
        held(found == wanted, || {
            format!("{found} are lost, not {wanted}")
        })
    }
}

/// How a byte stands on the line.
const fn line_of(byte: u8) -> u32 {
    1 << 9 | (byte as u32) << 1
}

fn task(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).starts_a_task()
}

/// The choice: nothing starts.
fn task_other(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).starts_nothing_by_another_value()
}

/// The choice: 0.
fn task_read(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).reads_nothing_of_a_task()
}

fn event(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).keeps_an_event()
}

/// The choice: nothing changes.
fn event_other(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).ignores_another_value_for_an_event()
}

fn event_again(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).passes_on_every_event()
}

fn interrupt(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).requests_its_interrupt()
}

/// The choice: the request ends with the store.
fn interrupt_end(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).ends_its_interrupt_at_once()
}

fn enable(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).enables_single_interrupts()
}

fn enable_read(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).reads_what_is_enabled()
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
    let mut port = Port::fresh(wrong);
    let places = [
        (ENABLE, 3),
        (PSEL, 0x10),
        (PSEL + 4, 0x11),
        (PSEL + 8, 0x12),
        (PSEL + 12, 0x13),
        (BAUDRATE, 0x14),
        (CONFIG, 0x1A),
    ];
    for (offset, data) in places {
        port.writes(offset, data)?;
    }
    for (offset, wanted) in places {
        port.reads(offset, wanted, "each has its own")?;
    }
    Ok(())
}

fn shortcut(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).takes_its_shortcuts(|odd, task| {
        // A start of one that has stopped, and the answer to a stop.
        let has_started = std::mem::replace(&mut odd.port.listens, Listens::No) != Listens::No;
        let has_answered = odd.port.signals.kept() >> RXTO & 1 != 0;
        odd.clears(RXTO);
        [has_started, has_answered][task as usize]
    })
}

fn switch(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::fresh(wrong);
    for (which, pin) in [(0, 6), (1, 7), (2, 8), (3, 9)] {
        port.writes(PSEL + 4 * which, pin)?;
    }
    for (enable, outputs, inputs) in [
        (0, [None; 2], [None; 2]),
        (4, [Some((6, false)), Some((7, true))], [Some(8), Some(9)]),
        (0, [None; 2], [None; 2]),
    ] {
        port.writes(ENABLE, enable)?;
        let found = (port.block.outputs(), port.block.inputs());
        held(found == (outputs, inputs), || {
            format!("ENABLE is {enable}: {found:?}")
        })?;
    }
    port.writes(ENABLE, 4)?;
    port.sending(0x55)?;
    port.shows(line_of(0x55), 10, "it works")
}

/// The choice: the port is off.
fn switch_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for enable in [1, 5, 8, 15] {
        port.writes(ENABLE, enable)?;
        held(port.block.inputs() == [None; 2], || {
            format!("{enable} turns it on")
        })?;
    }
    Ok(())
}

/// The choice: nothing.
fn switch_tasks(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::fresh(wrong);
    for task in [STARTRX, STOPRX, STARTTX, SUSPEND, STOPTX] {
        port.runs(task)?;
        port.writes(TXD, 0)?;
        port.block.advance(100);
        port.has(&[], "the port is off")?;
        held(port.block.tx(), || "the line is not at rest".to_owned())?;
    }
    port.has_lost(5)
}

/// The choice: it stops at once and without an event, and its queue is empty.
fn switch_busy(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, FLOW)?;
    port.block.set_cts(false);
    port.takes();
    port.receives()?;
    port.arrive(&[1, 2, 3]);
    port.takes();
    port.sending(0)?;
    port.runs(SUSPEND)?;
    port.writes(ENABLE, 0)?;
    held(port.block.tx(), || "the line is not at rest".to_owned())?;
    port.block.advance(4 * BYTE);
    port.has(&[], "it is off")?;
    port.writes(ENABLE, 4)?;
    port.block.advance(4 * BYTE);
    port.has(&[], "nothing goes on")?;
    port.reads(RXD, 0, "nothing was read, and nothing waits")?;
    port.has(&[], "the queue is empty")?;
    port.receives()?;
    port.asks(true, "there is room")?;
    // Nothing is left of the stop, nor of a byte that waited.
    port.sending(0x55)?;
    port.shows(line_of(0x55), 10, "a new byte")?;
    port.has(&[TXDRDY], "it is sent")?;
    port.sends(0x0F)?;
    port.shows(line_of(0x0F), 10, "and the next one")?;
    port.block.set_cts(true);
    port.writes(TXD, 0)?;
    port.writes(ENABLE, 0)?;
    port.writes(ENABLE, 4)?;
    port.block.set_cts(false);
    port.runs(STARTTX)?;
    port.block.advance(START);
    port.is_silent("the byte that waited is gone")
}

fn pins(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::fresh(wrong);
    port.writes(PSEL, 0x7FFF_FFE5)?;
    port.writes(PSEL + 4, 0x1F)?;
    port.writes(PSEL + 8, 0x3F)?;
    port.writes(PSEL + 12, 0x8000_0003)?;
    port.writes(ENABLE, 4)?;
    let found = (port.block.outputs(), port.block.inputs());
    let wanted = ([Some((37, false)), Some((31, true))], [Some(63), None]);
    held(found == wanted, || format!("{found:?}, not {wanted:?}"))
}

/// The choice: it counts at once.
fn pins_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(PSEL + 12, 21)?;
    let found = port.block.inputs();
    held(found == [Some(2), Some(21)], || format!("{found:?}"))
}

/// The choice: RXD is 1, and CTS is 0.
fn pins_none(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(PSEL + 8, u32::MAX)?;
    port.writes(PSEL + 12, u32::MAX)?;
    port.writes(CONFIG, FLOW)?;
    port.receives()?;
    port.block.set_rx(false);
    port.sending(0x55)?;
    port.block.advance(2 * BYTE);
    port.has(&[TXDRDY], "nothing waits, and nothing arrives")
}

fn baud(wrong: Option<Wrong>) -> Result<(), String> {
    for (data, rate) in SPEEDS {
        let mut port = Port::started(wrong);
        port.writes(BAUDRATE, data)?;
        port.sending(0xFF)?;
        let mut bit = 0;
        while !port.block.tx() {
            port.block.advance(1);
            bit += 1;
        }
        let found = (16_000_000 + bit / 2) / bit;
        held(found == rate, || {
            format!("{data:#x}: {bit} cycles, {found}")
        })?;
    }
    Ok(())
}

/// The choice: the same rule, and 0 is like 1.
fn baud_other(wrong: Option<Wrong>) -> Result<(), String> {
    for (data, bit) in [(0x2000_0000, 8), (0x0123_4567, 225), (u32::MAX, 1)] {
        let mut port = Port::started(wrong);
        port.writes(BAUDRATE, data)?;
        port.sending(0x55)?;
        port.block.advance(10 * bit - 1);
        port.has(&[], &format!("{data:#x}: less"))?;
        port.block.advance(1);
        port.has(&[TXDRDY], &format!("{data:#x}: that many"))?;
    }
    let mut port = Port::started(wrong);
    port.writes(BAUDRATE, 0)?;
    let bit = port.block.port.format().bit;
    held(bit == 1 << 32, || format!("0 gives {bit}"))
}

/// The choice: the lowest bit comes first.
fn frame(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    held(port.block.tx(), || "a line at rest is 1".to_owned())?;
    port.sending(0xA3)?;
    port.shows(1 << 10 | line_of(0xA3), 11, "and a bit of rest")?;
    port.takes();
    port.receives()?;
    port.arrive(&[0xA3]);
    port.gets(&[0xA3], "in the other direction")
}

fn parity(wrong: Option<Wrong>) -> Result<(), String> {
    for (config, byte, bit) in [
        (PARITY, 0x07, 1),
        (PARITY, 0x03, 0),
        (PARITY | ODD, 0x07, 0),
        (PARITY | ODD, 0x03, 1),
    ] {
        let mut port = Port::started(wrong);
        port.writes(CONFIG, config)?;
        port.sending(byte)?;
        let line = 1 << 10 | bit << 9 | u32::from(byte) << 1;
        port.shows(line, 11, &format!("{config:#x}, {byte:#x}"))?;
        port.has(&[TXDRDY], "eleven bits")?;
        port.receives()?;
        port.hears(line, 11);
        port.gets(&[byte], "no error")?;
    }
    Ok(())
}

/// The choice: no further bit.
fn parity_other(wrong: Option<Wrong>) -> Result<(), String> {
    for value in 1..7 {
        let mut port = Port::started(wrong);
        port.writes(CONFIG, value << 1)?;
        port.sending(0x55)?;
        port.block.advance(BYTE);
        port.has(&[TXDRDY], &format!("ten bits with {value}"))?;
    }
    Ok(())
}

fn stop_bits(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, TWO_STOPS)?;
    port.sending(0x55)?;
    port.shows(line_of(0x55), 10, "a stop bit")?;
    port.has(&[], "there is another one")?;
    port.shows(1, 1, "the second stop bit")?;
    port.has(&[TXDRDY], "eleven bits")
}

/// The choice: from the next byte on.
fn change(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.sending(0x55)?;
    port.block.advance(BIT);
    port.writes(BAUDRATE, 0x0800_0000)?;
    port.writes(CONFIG, PARITY)?;
    port.block.advance(9 * BIT - 1);
    port.has(&[], "the first one keeps its speed")?;
    port.block.advance(1);
    port.has(&[TXDRDY], "and its format")?;
    port.sends(0x0F)?;
    port.block.advance(11 * 32 - 1);
    port.has(&[], "the second one has a bit more")?;
    port.block.advance(1);
    port.has(&[TXDRDY], "and bits of 32 cycles")
}

/// The choice: 16 cycles.
fn start_time(wrong: Option<Wrong>) -> Result<(), String> {
    // A 1 that is over before the receiver has begun does not count, and so the 0 behind it is no beginning of a byte.
    for (first, second, events) in [
        (true, false, &[TXDRDY][..]),
        (false, true, &[TXDRDY, ERROR]),
    ] {
        let mut port = Port::started(wrong);
        port.block.set_rx(first);
        port.runs(STARTTX)?;
        port.runs(STARTRX)?;
        port.writes(TXD, 0)?;
        port.block.advance(15);
        held(port.block.tx(), || "it sends too early".to_owned())?;
        port.block.set_rx(second);
        port.block.advance(1);
        held(!port.block.tx(), || "it does not send".to_owned())?;
        port.block.set_rx(false);
        port.block.advance(BYTE);
        port.has(events, "the byte is sent")?;
    }
    Ok(())
}

fn send(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(STARTTX)?;
    port.sends(0x11)?;
    port.block.advance(START);
    port.shows(line_of(0x11), 10, "one that was written during the start")?;
    port.has(&[TXDRDY], "it is sent")?;
    port.is_silent("there is no other")?;
    for byte in [0x22, 0x33] {
        port.sends(byte)?;
        port.shows(line_of(byte), 10, "one after the other")?;
    }
    port.has_lost(0)
}

fn sent(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(STARTTX)?;
    port.block.advance(START);
    port.has(&[], "a start makes no event")?;
    for byte in [0x55, 0x0F] {
        port.sends(byte)?;
        port.block.advance(BYTE - 1);
        port.has(&[], "the stop bit is still on the line")?;
        port.block.advance(1);
        port.has(&[TXDRDY], "the byte is sent")?;
    }
    port.has_lost(0)
}

/// The choice: it is lost, and counted.
fn send_early(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.sending(0x55)?;
    port.writes(TXD, 0x0F)?;
    port.shows(line_of(0x55), 10, "the first one")?;
    port.is_silent("the second one is lost")?;
    port.has_lost(1)?;
    // During a start, and while CTS keeps one back.
    port.runs(STOPTX)?;
    port.runs(STARTTX)?;
    port.writes(TXD, 0x11)?;
    port.writes(TXD, 0x22)?;
    port.block.advance(START);
    port.shows(line_of(0x11), 10, "the first one again")?;
    port.has_lost(2)
}

/// The choice: it is lost, and counted.
fn send_off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(TXD, 0x0F)?;
    port.has_lost(1)?;
    port.runs(STARTTX)?;
    port.block.advance(START);
    port.is_silent("nothing is sent")
}

/// The choice: nothing.
fn send_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(STARTTX)?;
    port.writes(TXD, 0x55)?;
    port.block.advance(10);
    port.runs(STARTTX)?;
    port.block.advance(START - 10);
    port.shows(line_of(0x55) & 0x1F, 5, "the first start counts")?;
    port.runs(STARTTX)?;
    port.shows(line_of(0x55) >> 5, 5, "the byte goes on")?;
    port.runs(STARTTX)?;
    port.sends(0x0F)?;
    port.shows(line_of(0x0F), 10, "the next one begins at once")
}

fn send_stop(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.sending(0)?;
    port.block.advance(BIT);
    port.runs(STOPTX)?;
    port.is_silent("it has stopped")?;
    // Before the first byte, and while CTS keeps it back.
    port.runs(STARTTX)?;
    port.writes(TXD, 0)?;
    port.runs(STOPTX)?;
    port.block.advance(START);
    port.is_silent("it has not begun")?;
    port.takes();
    port.sending(0x55)?;
    port.shows(line_of(0x55), 10, "only the new byte")?;
    port.is_silent("only the new byte")?;
    port.writes(CONFIG, FLOW)?;
    port.writes(TXD, 0)?;
    port.runs(STOPTX)?;
    port.writes(CONFIG, 0)?;
    port.runs(STARTTX)?;
    port.block.advance(START);
    port.is_silent("CTS was 1")
}

/// The choice: the line is 1 at once, and `TXDRDY` does not happen.
fn stop_byte(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.sending(0)?;
    port.runs(STOPTX)?;
    held(port.block.tx(), || "the line is not at rest".to_owned())?;
    port.block.advance(BYTE);
    port.has(&[], "it was not sent")
}

fn cts(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.set_cts(false);
    port.writes(CONFIG, FLOW)?;
    port.sending(0x55)?;
    port.block.advance(5 * BIT);
    port.block.set_cts(true);
    port.block.advance(4 * BYTE);
    port.has(&[NCTS, TXDRDY], "the first byte, to its end")?;
    port.sends(0x0F)?;
    port.is_silent("the second one waits")?;
    port.has(&[], "the second one waits")?;
    port.block.set_cts(false);
    port.shows(line_of(0x0F), 10, "then")?;
    port.has(&[CTS, TXDRDY], "the second byte")
}

fn cts_events(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.set_cts(false);
    port.writes(CONFIG, FLOW)?;
    port.has(&[], "it is 0, as before")?;
    for (level, event) in [(true, NCTS), (false, CTS), (true, NCTS)] {
        port.block.set_cts(level);
        port.block.set_cts(level);
        port.has(&[event], "it changes")?;
    }
    port.writes(CONFIG, 0)?;
    port.block.set_cts(false);
    port.block.set_cts(true);
    port.has(&[], "without flow control")
}

/// The choice: it does.
fn cts_first(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, FLOW)?;
    port.has(&[NCTS], "CTS is 1")?;
    port.writes(CONFIG, FLOW)?;
    port.has(&[], "it still is")
}

fn flow_off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.set_cts(true);
    port.sending(0x55)?;
    port.shows(line_of(0x55), 10, "nothing waits")
}

/// The choice: 0.
fn rts_off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.asks(true, "the receiver has stopped")?;
    held(port.block.outputs()[0] == Some((0, false)), || {
        "its pin is 1".to_owned()
    })?;
    port.receives()?;
    port.arrive(&[1, 2, 3, 4]);
    port.asks(true, "the queue is crowded")
}

fn receive(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.receives()?;
    for byte in [0x11, 0x22, 0x33] {
        port.arrive(&[byte]);
        port.gets(&[byte], "a byte")?;
    }
    Ok(())
}

/// The choice: nothing.
fn receive_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(STARTRX)?;
    port.block.advance(10);
    port.runs(STARTRX)?;
    port.block.advance(6);
    port.block.set_rx(true);
    port.block.advance(1);
    port.arrive(&[0x11]);
    port.hears(line_of(0x22) & 0x1F, 5);
    port.runs(STARTRX)?;
    port.hears(line_of(0x22) >> 5, 5);
    port.gets(&[0x11, 0x22], "both of them")
}

fn queue(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.receives()?;
    port.arrive(&[0x11]);
    port.has(&[RXDRDY], "the first one is in RXD")?;
    port.arrive(&[0x22, 0x33]);
    port.has(&[], "the others wait")?;
    port.reads(RXD, 0x11, "the first one")?;
    port.has(&[RXDRDY], "the second one is in RXD")?;
    port.arrive(&[0x44]);
    port.has(&[], "it comes behind the third")?;
    port.reads(RXD, 0x22, "the second one")?;
    port.gets(&[0x33, 0x44], "the rest")
}

fn queue_size(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.receives()?;
    port.arrive(&[1, 2, 3, 4, 5, 6]);
    port.gets(&[1, 2, 3, 4, 5, 6], "six of six")?;
    port.reads(ERRORSRC, 0, "no error")
}

/// The choice: the last one once more.
fn read_empty(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.receives()?;
    port.arrive(&[0x21, 0x43]);
    port.gets(&[0x21, 0x43], "both of them")?;
    for _ in 0..3 {
        port.reads(RXD, 0x43, "the last one")?;
        port.has(&[], "it is none")?;
    }
    port.arrive(&[0x65]);
    port.gets(&[0x65], "a new one")
}

/// The choice: with the read.
fn read_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.receives()?;
    port.arrive(&[1, 2]);
    // A program that reads first and clears then does not see the second one.
    port.reads(RXD, 1, "the first one")?;
    port.has(&[RXDRDY], "both events have happened by now")?;
    port.block.advance(BYTE);
    port.has(&[], "it is gone")
}

fn overrun(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.receives()?;
    port.arrive(&[1, 2, 3, 4, 5, 6]);
    port.has(&[RXDRDY], "they have room")?;
    port.reads(ERRORSRC, 0, "no error")?;
    port.arrive(&[7]);
    port.has(&[ERROR], "one is lost")?;
    port.reads(ERRORSRC, OVERRUN, "for want of room")
}

/// The choice: the last of the six, when the new one is complete.
fn overrun_which(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.receives()?;
    port.arrive(&[1, 2, 3, 4, 5, 6]);
    port.hears(line_of(7), 9);
    port.block.advance(BIT / 2 - 1);
    port.has(&[RXDRDY], "nothing is lost yet")?;
    port.block.advance(1);
    port.has(&[ERROR], "now it is")?;
    for byte in [1, 2, 3, 4, 5] {
        port.reads(RXD, byte, "they stay")?;
        port.has(&[RXDRDY], "the next one")?;
    }
    port.reads(RXD, 7, "the new one is the last")?;
    port.has(&[], "there are six")
}

fn rts(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, FLOW)?;
    port.takes();
    port.asks(false, "it has not started")?;
    port.receives()?;
    port.asks(true, "it works")?;
    port.arrive(&[1]);
    port.asks(true, "there is room for five")?;
    port.arrive(&[2]);
    port.asks(false, "there is room for four")?;
    let mut port = Port::started(wrong);
    port.writes(CONFIG, FLOW)?;
    port.takes();
    port.receives()?;
    port.runs(STOPRX)?;
    port.asks(false, "it is to stop")
}

fn rts_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, FLOW)?;
    port.takes();
    port.receives()?;
    port.arrive(&[1, 2, 3]);
    for byte in [1, 2] {
        port.reads(RXD, byte, "in their order")?;
        port.asks(false, "one is left")?;
    }
    port.reads(RXD, 3, "the last one")?;
    port.asks(true, "the queue is empty")
}

fn stop(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.receives()?;
    port.arrive(&[1]);
    port.runs(STOPRX)?;
    port.arrive(&[2]);
    port.has(&[RXDRDY], "it still listens")?;
    port.block.advance(4 * BYTE);
    port.has(&[RXTO], "it has stopped")?;
    port.arrive(&[3]);
    port.reads(RXD, 1, "what has arrived can be read")?;
    port.gets(&[2], "but nothing that came later")
}

/// The choice: the time of four bytes.
fn stop_time(wrong: Option<Wrong>) -> Result<(), String> {
    for (config, byte) in [(0, BYTE), (PARITY | TWO_STOPS, 12 * BIT)] {
        let mut port = Port::started(wrong);
        port.writes(CONFIG, config)?;
        port.receives()?;
        port.runs(STOPRX)?;
        port.block.advance(byte);
        port.runs(STOPRX)?;
        port.block.advance(3 * byte - 1);
        port.has(&[], "a second stop changes nothing")?;
        port.block.advance(1);
        port.has(&[RXTO], "the time of four bytes")?;
        port.block.advance(8 * byte);
        port.has(&[], "it happens once")?;
    }
    // A receiver that has not begun yet listens for this time too.
    let mut port = Port::started(wrong);
    port.runs(STARTRX)?;
    port.runs(STOPRX)?;
    port.block.advance(1);
    port.arrive(&[1]);
    port.gets(&[1], "a byte during that time")?;
    port.block.advance(3 * BYTE - 1);
    port.has(&[RXTO], "the time is over")
}

/// The choice: `RXTO` happens.
fn stopped(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(STOPRX)?;
    port.has(&[RXTO], "it answers")
}

/// The choice: the receiver goes on, and `RXTO` does not happen.
fn stop_start(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.receives()?;
    port.runs(STOPRX)?;
    port.arrive(&[1]);
    port.hears(line_of(2) & 0x1F, 5);
    port.runs(STARTRX)?;
    port.hears(line_of(2) >> 5, 5);
    port.gets(&[1, 2], "not even a bit is lost")?;
    port.block.advance(8 * BYTE);
    port.has(&[], "it has not stopped")?;
    port.arrive(&[3]);
    port.gets(&[3], "it goes on")
}

fn suspend(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.receives()?;
    port.sending(0x55)?;
    port.shows(line_of(0x55) & 7, 3, "it is on its way")?;
    port.runs(SUSPEND)?;
    port.shows(line_of(0x55) >> 3, 7, "to its end")?;
    port.has(&[TXDRDY], "it is sent")?;
    port.writes(TXD, 0)?;
    port.has_lost(1)?;
    port.block.advance(4 * BYTE - 7 * BIT - 1);
    port.has(&[], "the receiver still listens")?;
    port.block.advance(1);
    port.has(&[RXTO], "both have stopped")?;
    // Without a byte on its way the transmitter stops at once.
    port.runs(STARTTX)?;
    port.block.advance(START);
    port.runs(SUSPEND)?;
    port.writes(TXD, 0)?;
    port.has_lost(2)
}

fn resume(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.receives()?;
    port.sending(0x55)?;
    port.runs(SUSPEND)?;
    port.block.advance(4 * BYTE);
    port.has(&[TXDRDY, RXTO], "both have stopped")?;
    port.receives()?;
    port.sending(0x0F)?;
    port.shows(line_of(0x0F), 10, "it sends again")?;
    port.has(&[TXDRDY], "it sends again")?;
    port.arrive(&[1]);
    port.gets(&[1], "and it receives")
}

/// The choice: it is sent after the next `STARTTX`.
fn suspend_byte(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, FLOW)?;
    port.sending(0x55)?;
    port.runs(SUSPEND)?;
    port.block.set_cts(false);
    port.is_silent("it is suspended")?;
    port.runs(STARTTX)?;
    port.block.advance(START);
    port.shows(line_of(0x55), 10, "the byte that waited")
}

/// The choice: it takes the `SUSPEND` back.
fn suspend_start(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.sending(0x55)?;
    port.runs(SUSPEND)?;
    port.runs(STARTTX)?;
    port.shows(line_of(0x55), 10, "to its end")?;
    port.sends(0x0F)?;
    port.shows(line_of(0x0F), 10, "the next one begins at once")
}

/// The choice: in its middle, and the byte is there in the middle of the first stop bit.
fn sample(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.receives()?;
    // Each bit is right only for two cycles.
    for n in 0..10 {
        let level = line_of(0xA5) >> n & 1 != 0;
        port.block.set_rx(if n == 0 { level } else { !level });
        port.block.advance(31);
        port.block.set_rx(level);
        port.has(&[], "the byte is not there yet")?;
        port.block.advance(1);
        if n < 9 {
            port.block.set_rx(!level);
            port.block.advance(32);
        }
    }
    port.gets(&[0xA5], "the levels in the middle")?;
    port.arrive(&[0x5A]);
    port.gets(&[0x5A], "the next one can begin at once")
}

/// The choice: neither is the beginning of a byte.
fn line_low(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.set_rx(false);
    port.receives()?;
    port.block.advance(20 * BYTE);
    port.has(&[], "RXD was 0 at the start")?;
    port.block.set_rx(true);
    port.block.advance(1);
    port.block.set_rx(false);
    port.block.advance(31);
    port.block.set_rx(true);
    port.block.advance(1);
    port.has(&[], "half a bit is none")?;
    port.arrive(&[0x42]);
    port.gets(&[0x42], "this one is a byte")
}

fn parity_error(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, PARITY)?;
    port.receives()?;
    port.hears(1 << 10 | 0x07 << 1, 11);
    let events = port.takes();
    held(events >> ERROR & 1 != 0, || {
        "the bit should be 1".to_owned()
    })?;
    port.reads(ERRORSRC, WRONG_PARITY, "its bit")
}

/// The choice: it does.
fn parity_byte(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, PARITY)?;
    port.receives()?;
    port.hears(1 << 10 | 0x07 << 1, 11);
    port.has(&[ERROR, RXDRDY], "both events")?;
    port.reads(RXD, 7, "the byte as it came")
}

fn framing(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.receives()?;
    port.hears(0x47 << 1, 10);
    let events = port.takes();
    held(events >> ERROR & 1 != 0, || "the stop bit was 0".to_owned())?;
    port.reads(ERRORSRC, FRAMING, "its bit")
}

/// The choice: it does not.
fn framing_byte(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.receives()?;
    port.hears(0x47 << 1, 10);
    port.has(&[ERROR], "that alone")?;
    port.block.advance(BIT);
    port.arrive(&[0x48]);
    port.gets(&[0x48], "the next one comes")
}

/// The choice: it does not.
fn second_stop(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, TWO_STOPS)?;
    port.receives()?;
    port.hears(line_of(0x47), 11);
    port.block.advance(BIT);
    port.gets(&[0x47], "no error")
}

fn line_break(wrong: Option<Wrong>) -> Result<(), String> {
    for (config, cycles) in [(0, BYTE), (PARITY | TWO_STOPS, 12 * BIT)] {
        let mut port = Port::started(wrong);
        port.writes(CONFIG, config)?;
        port.receives()?;
        port.block.set_rx(false);
        port.block.advance(cycles);
        port.has(&[ERROR], "the stop bit is 0")?;
        port.reads(ERRORSRC, FRAMING, "no break yet")?;
        port.block.advance(1);
        port.has(&[ERROR], "longer than a byte")?;
        port.reads(ERRORSRC, FRAMING | BREAK, "both of them")?;
        port.block.advance(4 * BYTE);
        port.has(&[], "it is one break")?;
    }
    Ok(())
}

/// The choice: it does.
fn errors_go_on(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.receives()?;
    port.hears(0, 20);
    port.block.advance(BIT);
    port.takes();
    port.arrive(&[0x12]);
    port.gets(&[0x12], "after a break")
}

/// The choice: a 1 clears a bit, and a 0 leaves it.
fn errors_clear(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.receives()?;
    port.hears(0, 20);
    port.writes(ERRORSRC, 0)?;
    port.reads(ERRORSRC, FRAMING | BREAK, "a 0 clears nothing")?;
    port.writes(ERRORSRC, FRAMING | OVERRUN)?;
    port.reads(ERRORSRC, BREAK, "a 1 clears its bit")?;
    port.writes(ERRORSRC, BREAK)?;
    port.reads(ERRORSRC, 0, "all are clear")
}

/// The choice: 0.
fn send_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.sending(0x55)?;
    port.reads(TXD, 0, "it can only be written")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(BAUDRATE, 0x1000_0000)?;
    port.writes(CONFIG, 0x11F)?;
    port.writes(SHORTS, 0x18)?;
    port.writes(INTENSET, u32::MAX)?;
    port.runs(STARTTX)?;
    port.writes(TXD, 0)?;
    port.runs(STARTRX)?;
    port.block.advance(100);
    port.block.reset();
    for (offset, wanted) in [
        (ERRORSRC, 0),
        (ENABLE, 0),
        (PSEL, u32::MAX),
        (PSEL + 4, u32::MAX),
        (PSEL + 8, u32::MAX),
        (PSEL + 12, u32::MAX),
        (RXD, 0),
        (BAUDRATE, 0x0400_0000),
        (CONFIG, 0),
        (SHORTS, 0),
        (INTENSET, 0),
    ] {
        port.reads(offset, wanted, "after a reset")?;
    }
    port.block.advance(10_000);
    port.has(&[], "nothing goes on")
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/nrf52833-uart-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
