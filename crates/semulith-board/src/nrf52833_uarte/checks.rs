//! The contract checks of the serial port, realized (`MCU-NRF52833.2`).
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
use wrong::{Port, Wrong, RAM};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-UARTE-MAP-POS",
        obligation: "OB-UARTE-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-UARTE-MAP-NEG",
        obligation: "OB-UARTE-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-UARTE-TASK-POS",
        obligation: "OB-UARTE-TASK",
        evidence: Evidence::Keeps(task),
    },
    ContractCheck {
        id: "CHK-UARTE-TASK-NEG",
        obligation: "OB-UARTE-TASK",
        evidence: Evidence::Refuses(task, Wrong::Bus(Fault::TasksStandStill)),
    },
    ContractCheck {
        id: "CHK-UARTE-TASK-OTHER-POS",
        obligation: "OB-UARTE-TASK-OTHER",
        evidence: Evidence::Keeps(task_other),
    },
    ContractCheck {
        id: "CHK-UARTE-TASK-OTHER-NEG",
        obligation: "OB-UARTE-TASK-OTHER",
        evidence: Evidence::Refuses(task_other, Wrong::Bus(Fault::AnyValueStarts)),
    },
    ContractCheck {
        id: "CHK-UARTE-TASK-READ-POS",
        obligation: "OB-UARTE-TASK-READ",
        evidence: Evidence::Keeps(task_read),
    },
    ContractCheck {
        id: "CHK-UARTE-TASK-READ-NEG",
        obligation: "OB-UARTE-TASK-READ",
        evidence: Evidence::Refuses(task_read, Wrong::Bus(Fault::TasksReadOne)),
    },
    ContractCheck {
        id: "CHK-UARTE-EVENT-POS",
        obligation: "OB-UARTE-EVENT",
        evidence: Evidence::Keeps(event),
    },
    ContractCheck {
        id: "CHK-UARTE-EVENT-NEG",
        obligation: "OB-UARTE-EVENT",
        evidence: Evidence::Refuses(event, Wrong::Bus(Fault::EventsFade)),
    },
    ContractCheck {
        id: "CHK-UARTE-EVENT-OTHER-POS",
        obligation: "OB-UARTE-EVENT-OTHER",
        evidence: Evidence::Keeps(event_other),
    },
    ContractCheck {
        id: "CHK-UARTE-EVENT-OTHER-NEG",
        obligation: "OB-UARTE-EVENT-OTHER",
        evidence: Evidence::Refuses(event_other, Wrong::Bus(Fault::AnyValueClears)),
    },
    ContractCheck {
        id: "CHK-UARTE-EVENT-AGAIN-POS",
        obligation: "OB-UARTE-EVENT-AGAIN",
        evidence: Evidence::Keeps(event_again),
    },
    ContractCheck {
        id: "CHK-UARTE-EVENT-AGAIN-NEG",
        obligation: "OB-UARTE-EVENT-AGAIN",
        evidence: Evidence::Refuses(event_again, Wrong::Bus(Fault::KeptEventsAreSilent)),
    },
    ContractCheck {
        id: "CHK-UARTE-INTERRUPT-POS",
        obligation: "OB-UARTE-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-UARTE-INTERRUPT-NEG",
        obligation: "OB-UARTE-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::Bus(Fault::EveryEventInterrupts)),
    },
    ContractCheck {
        id: "CHK-UARTE-INTERRUPT-END-POS",
        obligation: "OB-UARTE-INTERRUPT-END",
        evidence: Evidence::Keeps(interrupt_end),
    },
    ContractCheck {
        id: "CHK-UARTE-INTERRUPT-END-NEG",
        obligation: "OB-UARTE-INTERRUPT-END",
        evidence: Evidence::Refuses(interrupt_end, Wrong::Bus(Fault::InterruptsLinger)),
    },
    ContractCheck {
        id: "CHK-UARTE-ENABLE-POS",
        obligation: "OB-UARTE-ENABLE",
        evidence: Evidence::Keeps(enable),
    },
    ContractCheck {
        id: "CHK-UARTE-ENABLE-NEG",
        obligation: "OB-UARTE-ENABLE",
        evidence: Evidence::Refuses(enable, Wrong::Bus(Fault::SetWritesAll)),
    },
    ContractCheck {
        id: "CHK-UARTE-ENABLE-READ-POS",
        obligation: "OB-UARTE-ENABLE-READ",
        evidence: Evidence::Keeps(enable_read),
    },
    ContractCheck {
        id: "CHK-UARTE-ENABLE-READ-NEG",
        obligation: "OB-UARTE-ENABLE-READ",
        evidence: Evidence::Refuses(enable_read, Wrong::Bus(Fault::EnabledReadsZero)),
    },
    ContractCheck {
        id: "CHK-UARTE-SHORTCUT-POS",
        obligation: "OB-UARTE-SHORTCUT",
        evidence: Evidence::Keeps(shortcut),
    },
    ContractCheck {
        id: "CHK-UARTE-SHORTCUT-NEG",
        obligation: "OB-UARTE-SHORTCUT",
        evidence: Evidence::Refuses(shortcut, Wrong::Bus(Fault::ShortcutsAreOpen)),
    },
    ContractCheck {
        id: "CHK-UARTE-ACCESS-OTHER-POS",
        obligation: "OB-UARTE-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-UARTE-ACCESS-OTHER-NEG",
        obligation: "OB-UARTE-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-UARTE-RESERVED-POS",
        obligation: "OB-UARTE-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-UARTE-RESERVED-NEG",
        obligation: "OB-UARTE-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-UARTE-RESERVED-BITS-POS",
        obligation: "OB-UARTE-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-UARTE-RESERVED-BITS-NEG",
        obligation: "OB-UARTE-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-UARTE-READ-ONLY-POS",
        obligation: "OB-UARTE-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-UARTE-READ-ONLY-NEG",
        obligation: "OB-UARTE-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-UARTE-SWITCH-POS",
        obligation: "OB-UARTE-SWITCH",
        evidence: Evidence::Keeps(switch),
    },
    ContractCheck {
        id: "CHK-UARTE-SWITCH-NEG",
        obligation: "OB-UARTE-SWITCH",
        evidence: Evidence::Refuses(switch, Wrong::PinsAreAlwaysUsed),
    },
    ContractCheck {
        id: "CHK-UARTE-SWITCH-OTHER-POS",
        obligation: "OB-UARTE-SWITCH-OTHER",
        evidence: Evidence::Keeps(switch_other),
    },
    ContractCheck {
        id: "CHK-UARTE-SWITCH-OTHER-NEG",
        obligation: "OB-UARTE-SWITCH-OTHER",
        evidence: Evidence::Refuses(switch_other, Wrong::AnyValueEnables),
    },
    ContractCheck {
        id: "CHK-UARTE-SWITCH-TASKS-POS",
        obligation: "OB-UARTE-SWITCH-TASKS",
        evidence: Evidence::Keeps(switch_tasks),
    },
    ContractCheck {
        id: "CHK-UARTE-SWITCH-TASKS-NEG",
        obligation: "OB-UARTE-SWITCH-TASKS",
        evidence: Evidence::Refuses(switch_tasks, Wrong::TasksWorkAnyway),
    },
    ContractCheck {
        id: "CHK-UARTE-SWITCH-BUSY-POS",
        obligation: "OB-UARTE-SWITCH-BUSY",
        evidence: Evidence::Keeps(switch_busy),
    },
    ContractCheck {
        id: "CHK-UARTE-SWITCH-BUSY-NEG",
        obligation: "OB-UARTE-SWITCH-BUSY",
        evidence: Evidence::Refuses(switch_busy, Wrong::EndsBeforeItIsOff),
    },
    ContractCheck {
        id: "CHK-UARTE-PINS-POS",
        obligation: "OB-UARTE-PINS",
        evidence: Evidence::Keeps(pins),
    },
    ContractCheck {
        id: "CHK-UARTE-PINS-NEG",
        obligation: "OB-UARTE-PINS",
        evidence: Evidence::Refuses(pins, Wrong::OnePortOfPins),
    },
    ContractCheck {
        id: "CHK-UARTE-PINS-WHEN-POS",
        obligation: "OB-UARTE-PINS-WHEN",
        evidence: Evidence::Keeps(pins_when),
    },
    ContractCheck {
        id: "CHK-UARTE-PINS-WHEN-NEG",
        obligation: "OB-UARTE-PINS-WHEN",
        evidence: Evidence::Refuses(pins_when, Wrong::PinsStayWhileItIsOn),
    },
    ContractCheck {
        id: "CHK-UARTE-PINS-NONE-POS",
        obligation: "OB-UARTE-PINS-NONE",
        evidence: Evidence::Keeps(pins_none),
    },
    ContractCheck {
        id: "CHK-UARTE-PINS-NONE-NEG",
        obligation: "OB-UARTE-PINS-NONE",
        evidence: Evidence::Refuses(pins_none, Wrong::NothingIsZero),
    },
    ContractCheck {
        id: "CHK-UARTE-BAUD-POS",
        obligation: "OB-UARTE-BAUD",
        evidence: Evidence::Keeps(baud),
    },
    ContractCheck {
        id: "CHK-UARTE-BAUD-NEG",
        obligation: "OB-UARTE-BAUD",
        evidence: Evidence::Refuses(baud, Wrong::RoundsTheBit),
    },
    ContractCheck {
        id: "CHK-UARTE-BAUD-OTHER-POS",
        obligation: "OB-UARTE-BAUD-OTHER",
        evidence: Evidence::Keeps(baud_other),
    },
    ContractCheck {
        id: "CHK-UARTE-BAUD-OTHER-NEG",
        obligation: "OB-UARTE-BAUD-OTHER",
        evidence: Evidence::Refuses(baud_other, Wrong::TakesTheTableOnly),
    },
    ContractCheck {
        id: "CHK-UARTE-FRAME-POS",
        obligation: "OB-UARTE-FRAME",
        evidence: Evidence::Keeps(frame),
    },
    ContractCheck {
        id: "CHK-UARTE-FRAME-NEG",
        obligation: "OB-UARTE-FRAME",
        evidence: Evidence::Refuses(frame, Wrong::HighestBitFirst),
    },
    ContractCheck {
        id: "CHK-UARTE-PARITY-POS",
        obligation: "OB-UARTE-PARITY",
        evidence: Evidence::Keeps(parity),
    },
    ContractCheck {
        id: "CHK-UARTE-PARITY-NEG",
        obligation: "OB-UARTE-PARITY",
        evidence: Evidence::Refuses(parity, Wrong::ParityIsAlwaysEven),
    },
    ContractCheck {
        id: "CHK-UARTE-PARITY-OTHER-POS",
        obligation: "OB-UARTE-PARITY-OTHER",
        evidence: Evidence::Keeps(parity_other),
    },
    ContractCheck {
        id: "CHK-UARTE-PARITY-OTHER-NEG",
        obligation: "OB-UARTE-PARITY-OTHER",
        evidence: Evidence::Refuses(parity_other, Wrong::AnyValueIsParity),
    },
    ContractCheck {
        id: "CHK-UARTE-STOP-BITS-POS",
        obligation: "OB-UARTE-STOP-BITS",
        evidence: Evidence::Keeps(stop_bits),
    },
    ContractCheck {
        id: "CHK-UARTE-STOP-BITS-NEG",
        obligation: "OB-UARTE-STOP-BITS",
        evidence: Evidence::Refuses(stop_bits, Wrong::OneStopBit),
    },
    ContractCheck {
        id: "CHK-UARTE-CHANGE-POS",
        obligation: "OB-UARTE-CHANGE",
        evidence: Evidence::Keeps(change),
    },
    ContractCheck {
        id: "CHK-UARTE-CHANGE-NEG",
        obligation: "OB-UARTE-CHANGE",
        evidence: Evidence::Refuses(change, Wrong::NewFormatAtOnce),
    },
    ContractCheck {
        id: "CHK-UARTE-START-TIME-POS",
        obligation: "OB-UARTE-START-TIME",
        evidence: Evidence::Keeps(start_time),
    },
    ContractCheck {
        id: "CHK-UARTE-START-TIME-NEG",
        obligation: "OB-UARTE-START-TIME",
        evidence: Evidence::Refuses(start_time, Wrong::StartsAtOnce),
    },
    ContractCheck {
        id: "CHK-UARTE-SEND-POS",
        obligation: "OB-UARTE-SEND",
        evidence: Evidence::Keeps(send),
    },
    ContractCheck {
        id: "CHK-UARTE-SEND-NEG",
        obligation: "OB-UARTE-SEND",
        evidence: Evidence::Refuses(send, Wrong::SendsBackwards),
    },
    ContractCheck {
        id: "CHK-UARTE-FETCH-WHEN-POS",
        obligation: "OB-UARTE-FETCH-WHEN",
        evidence: Evidence::Keeps(fetch_when),
    },
    ContractCheck {
        id: "CHK-UARTE-FETCH-WHEN-NEG",
        obligation: "OB-UARTE-FETCH-WHEN",
        evidence: Evidence::Refuses(fetch_when, Wrong::FetchesAllAtOnce),
    },
    ContractCheck {
        id: "CHK-UARTE-SENT-POS",
        obligation: "OB-UARTE-SENT",
        evidence: Evidence::Keeps(sent),
    },
    ContractCheck {
        id: "CHK-UARTE-SENT-NEG",
        obligation: "OB-UARTE-SENT",
        evidence: Evidence::Refuses(sent, Wrong::ReadyWithTheFirstBit),
    },
    ContractCheck {
        id: "CHK-UARTE-SEND-END-POS",
        obligation: "OB-UARTE-SEND-END",
        evidence: Evidence::Keeps(send_end),
    },
    ContractCheck {
        id: "CHK-UARTE-SEND-END-NEG",
        obligation: "OB-UARTE-SEND-END",
        evidence: Evidence::Refuses(send_end, Wrong::AmountIsOneShort),
    },
    ContractCheck {
        id: "CHK-UARTE-DOUBLE-POS",
        obligation: "OB-UARTE-DOUBLE",
        evidence: Evidence::Keeps(double),
    },
    ContractCheck {
        id: "CHK-UARTE-DOUBLE-NEG",
        obligation: "OB-UARTE-DOUBLE",
        evidence: Evidence::Refuses(double, Wrong::TheAddressIsLive),
    },
    ContractCheck {
        id: "CHK-UARTE-AMOUNT-WHEN-POS",
        obligation: "OB-UARTE-AMOUNT-WHEN",
        evidence: Evidence::Keeps(amount_when),
    },
    ContractCheck {
        id: "CHK-UARTE-AMOUNT-WHEN-NEG",
        obligation: "OB-UARTE-AMOUNT-WHEN",
        evidence: Evidence::Refuses(amount_when, Wrong::AmountGrows),
    },
    ContractCheck {
        id: "CHK-UARTE-EMPTY-POS",
        obligation: "OB-UARTE-EMPTY",
        evidence: Evidence::Keeps(empty),
    },
    ContractCheck {
        id: "CHK-UARTE-EMPTY-NEG",
        obligation: "OB-UARTE-EMPTY",
        evidence: Evidence::Refuses(empty, Wrong::EmptyOnesDoNothing),
    },
    ContractCheck {
        id: "CHK-UARTE-SEND-AGAIN-POS",
        obligation: "OB-UARTE-SEND-AGAIN",
        evidence: Evidence::Keeps(send_again),
    },
    ContractCheck {
        id: "CHK-UARTE-SEND-AGAIN-NEG",
        obligation: "OB-UARTE-SEND-AGAIN",
        evidence: Evidence::Refuses(send_again, Wrong::SecondStartBeginsAnew),
    },
    ContractCheck {
        id: "CHK-UARTE-SEND-STOP-POS",
        obligation: "OB-UARTE-SEND-STOP",
        evidence: Evidence::Keeps(send_stop),
    },
    ContractCheck {
        id: "CHK-UARTE-SEND-STOP-NEG",
        obligation: "OB-UARTE-SEND-STOP",
        evidence: Evidence::Refuses(send_stop, Wrong::StopWithoutAnEnd),
    },
    ContractCheck {
        id: "CHK-UARTE-STOP-BYTE-POS",
        obligation: "OB-UARTE-STOP-BYTE",
        evidence: Evidence::Keeps(stop_byte),
    },
    ContractCheck {
        id: "CHK-UARTE-STOP-BYTE-NEG",
        obligation: "OB-UARTE-STOP-BYTE",
        evidence: Evidence::Refuses(stop_byte, Wrong::StopCutsTheByte),
    },
    ContractCheck {
        id: "CHK-UARTE-STOPPED-POS",
        obligation: "OB-UARTE-STOPPED",
        evidence: Evidence::Keeps(stopped),
    },
    ContractCheck {
        id: "CHK-UARTE-STOPPED-NEG",
        obligation: "OB-UARTE-STOPPED",
        evidence: Evidence::Refuses(stopped, Wrong::StoppedOnesAreSilent),
    },
    ContractCheck {
        id: "CHK-UARTE-CTS-POS",
        obligation: "OB-UARTE-CTS",
        evidence: Evidence::Keeps(cts),
    },
    ContractCheck {
        id: "CHK-UARTE-CTS-NEG",
        obligation: "OB-UARTE-CTS",
        evidence: Evidence::Refuses(cts, Wrong::CtsIsIgnored),
    },
    ContractCheck {
        id: "CHK-UARTE-CTS-EVENTS-POS",
        obligation: "OB-UARTE-CTS-EVENTS",
        evidence: Evidence::Keeps(cts_events),
    },
    ContractCheck {
        id: "CHK-UARTE-CTS-EVENTS-NEG",
        obligation: "OB-UARTE-CTS-EVENTS",
        evidence: Evidence::Refuses(cts_events, Wrong::CtsEventsExchanged),
    },
    ContractCheck {
        id: "CHK-UARTE-CTS-FIRST-POS",
        obligation: "OB-UARTE-CTS-FIRST",
        evidence: Evidence::Keeps(cts_first),
    },
    ContractCheck {
        id: "CHK-UARTE-CTS-FIRST-NEG",
        obligation: "OB-UARTE-CTS-FIRST",
        evidence: Evidence::Refuses(cts_first, Wrong::FirstLevelIsSilent),
    },
    ContractCheck {
        id: "CHK-UARTE-FLOW-OFF-POS",
        obligation: "OB-UARTE-FLOW-OFF",
        evidence: Evidence::Keeps(flow_off),
    },
    ContractCheck {
        id: "CHK-UARTE-FLOW-OFF-NEG",
        obligation: "OB-UARTE-FLOW-OFF",
        evidence: Evidence::Refuses(flow_off, Wrong::CtsAlwaysCounts),
    },
    ContractCheck {
        id: "CHK-UARTE-RTS-OFF-POS",
        obligation: "OB-UARTE-RTS-OFF",
        evidence: Evidence::Keeps(rts_off),
    },
    ContractCheck {
        id: "CHK-UARTE-RTS-OFF-NEG",
        obligation: "OB-UARTE-RTS-OFF",
        evidence: Evidence::Refuses(rts_off, Wrong::RtsRestsAtOne),
    },
    ContractCheck {
        id: "CHK-UARTE-RECEIVE-POS",
        obligation: "OB-UARTE-RECEIVE",
        evidence: Evidence::Keeps(receive),
    },
    ContractCheck {
        id: "CHK-UARTE-RECEIVE-NEG",
        obligation: "OB-UARTE-RECEIVE",
        evidence: Evidence::Refuses(receive, Wrong::StoresBackwards),
    },
    ContractCheck {
        id: "CHK-UARTE-RECEIVED-POS",
        obligation: "OB-UARTE-RECEIVED",
        evidence: Evidence::Keeps(received),
    },
    ContractCheck {
        id: "CHK-UARTE-RECEIVED-NEG",
        obligation: "OB-UARTE-RECEIVED",
        evidence: Evidence::Refuses(received, Wrong::OnlyBuffersAreReady),
    },
    ContractCheck {
        id: "CHK-UARTE-RECEIVE-END-POS",
        obligation: "OB-UARTE-RECEIVE-END",
        evidence: Evidence::Keeps(receive_end),
    },
    ContractCheck {
        id: "CHK-UARTE-RECEIVE-END-NEG",
        obligation: "OB-UARTE-RECEIVE-END",
        evidence: Evidence::Refuses(receive_end, Wrong::FullBuffersAreSilent),
    },
    ContractCheck {
        id: "CHK-UARTE-RECEIVE-AGAIN-POS",
        obligation: "OB-UARTE-RECEIVE-AGAIN",
        evidence: Evidence::Keeps(receive_again),
    },
    ContractCheck {
        id: "CHK-UARTE-RECEIVE-AGAIN-NEG",
        obligation: "OB-UARTE-RECEIVE-AGAIN",
        evidence: Evidence::Refuses(receive_again, Wrong::SecondBufferReplaces),
    },
    ContractCheck {
        id: "CHK-UARTE-SAMPLE-POS",
        obligation: "OB-UARTE-SAMPLE",
        evidence: Evidence::Keeps(sample),
    },
    ContractCheck {
        id: "CHK-UARTE-SAMPLE-NEG",
        obligation: "OB-UARTE-SAMPLE",
        evidence: Evidence::Refuses(sample, Wrong::ReadsAtTheBeginning),
    },
    ContractCheck {
        id: "CHK-UARTE-LINE-LOW-POS",
        obligation: "OB-UARTE-LINE-LOW",
        evidence: Evidence::Keeps(line_low),
    },
    ContractCheck {
        id: "CHK-UARTE-LINE-LOW-NEG",
        obligation: "OB-UARTE-LINE-LOW",
        evidence: Evidence::Refuses(line_low, Wrong::LowLinesAreBytes),
    },
    ContractCheck {
        id: "CHK-UARTE-QUEUE-POS",
        obligation: "OB-UARTE-QUEUE",
        evidence: Evidence::Keeps(queue),
    },
    ContractCheck {
        id: "CHK-UARTE-QUEUE-NEG",
        obligation: "OB-UARTE-QUEUE",
        evidence: Evidence::Refuses(queue, Wrong::BytesWithoutABufferAreLost),
    },
    ContractCheck {
        id: "CHK-UARTE-QUEUE-SIZE-POS",
        obligation: "OB-UARTE-QUEUE-SIZE",
        evidence: Evidence::Keeps(queue_size),
    },
    ContractCheck {
        id: "CHK-UARTE-QUEUE-SIZE-NEG",
        obligation: "OB-UARTE-QUEUE-SIZE",
        evidence: Evidence::Refuses(queue_size, Wrong::QueueOfFive),
    },
    ContractCheck {
        id: "CHK-UARTE-OVERRUN-POS",
        obligation: "OB-UARTE-OVERRUN",
        evidence: Evidence::Keeps(overrun),
    },
    ContractCheck {
        id: "CHK-UARTE-OVERRUN-NEG",
        obligation: "OB-UARTE-OVERRUN",
        evidence: Evidence::Refuses(overrun, Wrong::LossesAreSilent),
    },
    ContractCheck {
        id: "CHK-UARTE-RTS-POS",
        obligation: "OB-UARTE-RTS",
        evidence: Evidence::Keeps(rts),
    },
    ContractCheck {
        id: "CHK-UARTE-RTS-NEG",
        obligation: "OB-UARTE-RTS",
        evidence: Evidence::Refuses(rts, Wrong::RtsIgnoresTheQueue),
    },
    ContractCheck {
        id: "CHK-UARTE-RTS-AGAIN-POS",
        obligation: "OB-UARTE-RTS-AGAIN",
        evidence: Evidence::Keeps(rts_again),
    },
    ContractCheck {
        id: "CHK-UARTE-RTS-AGAIN-NEG",
        obligation: "OB-UARTE-RTS-AGAIN",
        evidence: Evidence::Refuses(rts_again, Wrong::RtsReturnsEarly),
    },
    ContractCheck {
        id: "CHK-UARTE-STOP-POS",
        obligation: "OB-UARTE-STOP",
        evidence: Evidence::Keeps(stop),
    },
    ContractCheck {
        id: "CHK-UARTE-STOP-NEG",
        obligation: "OB-UARTE-STOP",
        evidence: Evidence::Refuses(stop, Wrong::StopsAtOnce),
    },
    ContractCheck {
        id: "CHK-UARTE-STOP-START-POS",
        obligation: "OB-UARTE-STOP-START",
        evidence: Evidence::Keeps(stop_start),
    },
    ContractCheck {
        id: "CHK-UARTE-STOP-START-NEG",
        obligation: "OB-UARTE-STOP-START",
        evidence: Evidence::Refuses(stop_start, Wrong::StartEndsTheStop),
    },
    ContractCheck {
        id: "CHK-UARTE-FLUSH-POS",
        obligation: "OB-UARTE-FLUSH",
        evidence: Evidence::Keeps(flush),
    },
    ContractCheck {
        id: "CHK-UARTE-FLUSH-NEG",
        obligation: "OB-UARTE-FLUSH",
        evidence: Evidence::Refuses(flush, Wrong::EmptyFlushIsSilent),
    },
    ContractCheck {
        id: "CHK-UARTE-FLUSH-WHEN-POS",
        obligation: "OB-UARTE-FLUSH-WHEN",
        evidence: Evidence::Keeps(flush_when),
    },
    ContractCheck {
        id: "CHK-UARTE-FLUSH-WHEN-NEG",
        obligation: "OB-UARTE-FLUSH-WHEN",
        evidence: Evidence::Refuses(flush_when, Wrong::FlushesAtAnyTime),
    },
    ContractCheck {
        id: "CHK-UARTE-FLUSH-EVENT-POS",
        obligation: "OB-UARTE-FLUSH-EVENT",
        evidence: Evidence::Keeps(flush_event),
    },
    ContractCheck {
        id: "CHK-UARTE-FLUSH-EVENT-NEG",
        obligation: "OB-UARTE-FLUSH-EVENT",
        evidence: Evidence::Refuses(flush_event, Wrong::FlushStarts),
    },
    ContractCheck {
        id: "CHK-UARTE-PARITY-ERROR-POS",
        obligation: "OB-UARTE-PARITY-ERROR",
        evidence: Evidence::Keeps(parity_error),
    },
    ContractCheck {
        id: "CHK-UARTE-PARITY-ERROR-NEG",
        obligation: "OB-UARTE-PARITY-ERROR",
        evidence: Evidence::Refuses(parity_error, Wrong::BadParityIsLost),
    },
    ContractCheck {
        id: "CHK-UARTE-FRAMING-POS",
        obligation: "OB-UARTE-FRAMING",
        evidence: Evidence::Keeps(framing),
    },
    ContractCheck {
        id: "CHK-UARTE-FRAMING-NEG",
        obligation: "OB-UARTE-FRAMING",
        evidence: Evidence::Refuses(framing, Wrong::BadStopsAreStored),
    },
    ContractCheck {
        id: "CHK-UARTE-LOST-READY-POS",
        obligation: "OB-UARTE-LOST-READY",
        evidence: Evidence::Keeps(lost_ready),
    },
    ContractCheck {
        id: "CHK-UARTE-LOST-READY-NEG",
        obligation: "OB-UARTE-LOST-READY",
        evidence: Evidence::Refuses(lost_ready, Wrong::LostOnesAreReady),
    },
    ContractCheck {
        id: "CHK-UARTE-SECOND-STOP-POS",
        obligation: "OB-UARTE-SECOND-STOP",
        evidence: Evidence::Keeps(second_stop),
    },
    ContractCheck {
        id: "CHK-UARTE-SECOND-STOP-NEG",
        obligation: "OB-UARTE-SECOND-STOP",
        evidence: Evidence::Refuses(second_stop, Wrong::ReadsBothStops),
    },
    ContractCheck {
        id: "CHK-UARTE-LINE-BREAK-POS",
        obligation: "OB-UARTE-LINE-BREAK",
        evidence: Evidence::Keeps(line_break),
    },
    ContractCheck {
        id: "CHK-UARTE-LINE-BREAK-NEG",
        obligation: "OB-UARTE-LINE-BREAK",
        evidence: Evidence::Refuses(line_break, Wrong::BreaksAreSilent),
    },
    ContractCheck {
        id: "CHK-UARTE-ERRORS-GO-ON-POS",
        obligation: "OB-UARTE-ERRORS-GO-ON",
        evidence: Evidence::Keeps(errors_go_on),
    },
    ContractCheck {
        id: "CHK-UARTE-ERRORS-GO-ON-NEG",
        obligation: "OB-UARTE-ERRORS-GO-ON",
        evidence: Evidence::Refuses(errors_go_on, Wrong::ErrorsStop),
    },
    ContractCheck {
        id: "CHK-UARTE-ERRORS-CLEAR-POS",
        obligation: "OB-UARTE-ERRORS-CLEAR",
        evidence: Evidence::Keeps(errors_clear),
    },
    ContractCheck {
        id: "CHK-UARTE-ERRORS-CLEAR-NEG",
        obligation: "OB-UARTE-ERRORS-CLEAR",
        evidence: Evidence::Refuses(errors_clear, Wrong::WritesTheErrors),
    },
    ContractCheck {
        id: "CHK-UARTE-OUTSIDE-POS",
        obligation: "OB-UARTE-OUTSIDE",
        evidence: Evidence::Keeps(outside),
    },
    ContractCheck {
        id: "CHK-UARTE-OUTSIDE-NEG",
        obligation: "OB-UARTE-OUTSIDE",
        evidence: Evidence::Refuses(outside, Wrong::OutsideReadsOnes),
    },
    ContractCheck {
        id: "CHK-UARTE-RESET-POS",
        obligation: "OB-UARTE-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-UARTE-RESET-NEG",
        obligation: "OB-UARTE-RESET",
        evidence: Evidence::Refuses(reset, Wrong::ResetKeepsTheSpeed),
    },
];

/// The table of `BAUDRATE`: each value with its actual rate.
const SPEEDS: [(u32, u64); 18] = [
    (0x0004_F000, 1205),
    (0x0009_D000, 2396),
    (0x0013_B000, 4808),
    (0x0027_5000, 9598),
    (0x003A_F000, 14401),
    (0x004E_A000, 19208),
    (0x0075_C000, 28777),
    (0x0080_0000, 31250),
    (0x009D_0000, 38369),
    (0x00E5_0000, 55944),
    (0x00EB_0000, 57554),
    (0x013A_9000, 76923),
    (0x01D6_0000, 115_108),
    (0x03B0_0000, 231_884),
    (0x0400_0000, 250_000),
    (0x0740_0000, 457_143),
    (0x0F00_0000, 941_176),
    (0x1000_0000, 1_000_000),
];

/// Cycles of a bit at the speed after a reset, and of a byte without parity.
const BIT: u64 = 64;
const BYTE: u64 = 10 * BIT;

const RXD_MAXCNT: u64 = RXD_PTR + 4;
const RXD_AMOUNT: u64 = RXD_PTR + 8;
const TXD_MAXCNT: u64 = TXD_PTR + 4;
const TXD_AMOUNT: u64 = TXD_PTR + 8;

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

    /// The bytes stand at the beginning of the memory, and are to be sent.
    fn sends(&mut self, bytes: &[u8]) -> Result<(), String> {
        self.block.memory.0[..bytes.len()].copy_from_slice(bytes);
        self.writes(TXD_PTR, RAM)?;
        self.writes(TXD_MAXCNT, bytes.len() as u32)?;
        self.runs(STARTTX)
    }

    /// Two sent bytes are on their way, and the first one has just begun.
    fn sending(&mut self) -> Result<(), String> {
        self.sends(&[0x55, 0x0F])?;
        self.block.advance(START);
        self.has(&[TXSTARTED], "it begins")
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

    /// The receiver runs, with room for so many bytes from address 0x80 of the memory on.
    fn receives(&mut self, size: u32) -> Result<(), String> {
        self.writes(RXD_PTR, RAM + 0x80)?;
        self.writes(RXD_MAXCNT, size)?;
        self.runs(STARTRX)?;
        self.block.advance(START);
        self.has(&[RXSTARTED], "it begins")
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

    /// The buffer has these bytes, and nothing behind them.
    fn stored(&self, bytes: &[u8], why: &str) -> Result<(), String> {
        let found = &self.block.memory.0[0x80..0x80 + bytes.len() + 1];
        held(
            found[..bytes.len()] == *bytes && found[bytes.len()] == 0,
            || format!("{why}: {found:x?}, not {bytes:x?}"),
        )
    }

    /// `RXD.AMOUNT`.
    fn is_full(&mut self, amount: u32, why: &str) -> Result<(), String> {
        self.reads(RXD_AMOUNT, amount, why)
    }

    fn asks(&self, wanted: bool, why: &str) -> Result<(), String> {
        let found = !self.block.rts();
        held(found == wanted, || {
            format!("{why}: RTS asks for more: {found}")
        })
    }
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
        (RXD_PTR, 0x15),
        (RXD_MAXCNT, 0x16),
        (TXD_PTR, 0x18),
        (TXD_MAXCNT, 0x19),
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
    let mut port = Port::started(wrong);
    port.block.port.listens = Listens::Yes;
    port.takes_its_shortcuts(|odd, task| {
        let has_started = odd.port.starts.take().is_some();
        let has_stopped = std::mem::replace(&mut odd.port.listens, Listens::Yes) != Listens::Yes;
        [has_started, has_stopped][task as usize]
    })
}

fn switch(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::fresh(wrong);
    for (which, pin) in [(0, 6), (1, 7), (2, 8), (3, 9)] {
        port.writes(PSEL + 4 * which, pin)?;
    }
    for (enable, outputs, inputs) in [
        (0, [None; 2], [None; 2]),
        (8, [Some((6, false)), Some((7, true))], [Some(8), Some(9)]),
        (0, [None; 2], [None; 2]),
    ] {
        port.writes(ENABLE, enable)?;
        let found = (port.block.outputs(), port.block.inputs());
        held(found == (outputs, inputs), || {
            format!("ENABLE is {enable}: {found:?}")
        })?;
    }
    port.writes(ENABLE, 8)?;
    port.sending()
}

/// The choice: the port is off.
fn switch_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for enable in [1, 4, 9, 15] {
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
    for task in [STARTRX, STOPRX, STARTTX, STOPTX, FLUSHRX] {
        port.runs(task)?;
        port.block.advance(100);
        port.has(&[], "the port is off")?;
    }
    Ok(())
}

/// The choice: it stops at once and without an event, and its queue is empty.
fn switch_busy(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, FLOW)?;
    port.block.set_cts(false);
    port.takes();
    port.receives(1)?;
    port.arrive(&[1, 2, 3]);
    port.takes();
    port.sending()?;
    port.runs(STARTRX)?;
    port.runs(STOPTX)?;
    port.writes(ENABLE, 0)?;
    held(port.block.tx(), || "the line is not at rest".to_owned())?;
    port.block.advance(4 * BYTE);
    port.has(&[], "it is off")?;
    port.writes(ENABLE, 8)?;
    port.block.advance(4 * BYTE);
    port.has(&[], "nothing goes on")?;
    port.receives(4)?;
    port.asks(true, "there is room")?;
    port.stored(&[1], "the queue is empty")?;
    // Nothing is left of the byte that was sent, nor of the stop.
    port.runs(STARTTX)?;
    port.runs(STOPTX)?;
    port.reads(TXD_AMOUNT, 0, "no byte")?;
    port.takes();
    port.sending()?;
    port.block.advance(2 * BYTE);
    port.has(&[TXDRDY, ENDTX], "both bytes")?;
    // Nor of a buffer that was to take the queue.
    port.runs(STOPRX)?;
    port.block.advance(4 * BYTE);
    port.takes();
    port.runs(FLUSHRX)?;
    port.writes(ENABLE, 0)?;
    port.writes(ENABLE, 8)?;
    port.block.advance(1);
    port.has(&[], "nothing is brought anywhere")
}

fn pins(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::fresh(wrong);
    port.writes(PSEL, 0x7FFF_FFE5)?;
    port.writes(PSEL + 4, 0x1F)?;
    port.writes(PSEL + 8, 0x3F)?;
    port.writes(PSEL + 12, 0x8000_0003)?;
    port.writes(ENABLE, 8)?;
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
    port.receives(4)?;
    port.block.set_rx(false);
    port.sending()?;
    port.block.advance(2 * BYTE);
    port.has(&[TXDRDY, ENDTX], "nothing waits, and nothing arrives")
}

fn baud(wrong: Option<Wrong>) -> Result<(), String> {
    for (data, rate) in SPEEDS {
        let mut port = Port::started(wrong);
        port.writes(BAUDRATE, data)?;
        port.sends(&[0xFF])?;
        port.block.advance(START);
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
        port.sending()?;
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

fn frame(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    held(port.block.tx(), || "a line at rest is 1".to_owned())?;
    port.sends(&[0xA3, 0x01])?;
    port.block.advance(START);
    let found = port.line(21, BIT);
    let wanted = 1 << 20 | (1 << 9 | 0x01 << 1) << 10 | 1 << 9 | 0xA3 << 1;
    held(found == wanted, || format!("{found:#b}, not {wanted:#b}"))?;
    port.takes();
    port.receives(1)?;
    port.arrive(&[0xA3]);
    port.stored(&[0xA3], "in the other direction")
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
        port.sends(&[byte])?;
        port.block.advance(START);
        port.has(&[TXSTARTED], "it begins")?;
        let line = 1 << 10 | bit << 9 | u32::from(byte) << 1;
        let found = port.line(11, BIT);
        held(found == line, || {
            format!("{config:#x}, {byte:#x}: {found:#b}, not {line:#b}")
        })?;
        port.has(&[TXDRDY, ENDTX], "eleven bits")?;
        port.receives(2)?;
        port.hears(line, 11);
        port.has(&[RXDRDY], "no error")?;
        port.stored(&[byte], "it arrives")?;
    }
    Ok(())
}

/// The choice: no further bit.
fn parity_other(wrong: Option<Wrong>) -> Result<(), String> {
    for value in 1..7 {
        let mut port = Port::started(wrong);
        port.writes(CONFIG, value << 1)?;
        port.sending()?;
        port.block.advance(BYTE);
        port.has(&[TXDRDY], &format!("ten bits with {value}"))?;
    }
    Ok(())
}

fn stop_bits(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, TWO_STOPS)?;
    port.sending()?;
    let found = port.line(12, BIT);
    let wanted = 0b11 << 9 | 0x55 << 1;
    held(found == wanted, || format!("{found:#b}, not {wanted:#b}"))
}

/// The choice: from the next byte on.
fn change(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.sending()?;
    port.block.advance(BIT);
    port.writes(BAUDRATE, 0x0800_0000)?;
    port.writes(CONFIG, PARITY)?;
    port.block.advance(9 * BIT - 1);
    port.has(&[], "the first one keeps its speed")?;
    port.block.advance(1);
    port.has(&[TXDRDY], "and its format")?;
    port.block.advance(11 * 32 - 1);
    port.has(&[], "the second one has a bit more")?;
    port.block.advance(1);
    port.has(&[TXDRDY, ENDTX], "and bits of 32 cycles")
}

/// The choice: 16 cycles. The registers of a buffer to be sent are read at their beginning, and the others at their end.
fn start_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(TXD_MAXCNT, 1)?;
    port.writes(RXD_MAXCNT, 1)?;
    port.runs(STARTTX)?;
    port.runs(STARTRX)?;
    port.writes(TXD_PTR, RAM)?;
    port.block.memory.0[0] = 0x55;
    port.block.advance(1);
    port.writes(TXD_PTR, RAM + 1)?;
    port.block.advance(14);
    port.has(&[], "not yet")?;
    port.writes(RXD_PTR, RAM + 0x80)?;
    port.block.advance(1);
    port.has(&[TXSTARTED, RXSTARTED], "both have started")?;
    let found = port.line(10, BIT);
    held(found == 0x2AA, || format!("another byte: {found:#b}"))?;
    port.arrive(&[0x66]);
    port.stored(&[0x66], "another buffer")
}

fn send(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.memory.0[..5].copy_from_slice(&[9, 0x11, 0x22, 0x33, 9]);
    port.writes(TXD_PTR, RAM + 1)?;
    port.writes(TXD_MAXCNT, 3)?;
    port.runs(STARTTX)?;
    port.block.advance(START);
    port.has(&[TXSTARTED], "it begins")?;
    for byte in [0x11, 0x22, 0x33] {
        let found = port.line(10, BIT);
        let wanted = 1 << 9 | byte << 1;
        held(found == wanted, || format!("{found:#b}, not {wanted:#b}"))?;
    }
    port.has(&[TXDRDY, ENDTX], "they are sent")?;
    let rest = port.line(20, BIT);
    held(rest == 0xF_FFFF, || format!("then nothing: {rest:#b}"))
}

/// The choice: the first one when the start begins, and every other one when its first bit goes on the line.
fn fetch_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.sends(&[0x55, 0x0F])?;
    port.block.advance(1);
    port.block.memory.0[..2].copy_from_slice(&[0x66, 0x77]);
    port.block.advance(START - 1);
    port.has(&[TXSTARTED], "it begins")?;
    let found = port.line(20, BIT);
    let wanted = 1 << 19 | 0x77 << 11 | 1 << 9 | 0x55 << 1;
    held(found == wanted, || format!("{found:#b}, not {wanted:#b}"))
}

fn sent(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.sending()?;
    for events in [&[TXDRDY][..], &[TXDRDY, ENDTX]] {
        port.block.advance(BYTE - 1);
        port.has(&[], "the stop bit is still on the line")?;
        port.block.advance(1);
        port.has(events, "the byte is sent")?;
    }
    Ok(())
}

fn send_end(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for bytes in [&[1, 2, 3][..], &[4]] {
        port.sends(bytes)?;
        port.block.advance(START + BYTE * bytes.len() as u64);
        port.has(&[TXSTARTED, TXDRDY, ENDTX], "all of it")?;
        port.reads(TXD_AMOUNT, bytes.len() as u32, "their number")?;
    }
    Ok(())
}

fn double(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.memory.0[..4].copy_from_slice(&[0x11, 0x22, 0x33, 0x44]);
    port.receives(2)?;
    port.writes(TXD_PTR, RAM)?;
    port.writes(TXD_MAXCNT, 2)?;
    port.runs(STARTTX)?;
    port.block.advance(START);
    port.writes(TXD_PTR, RAM + 2)?;
    port.writes(TXD_MAXCNT, 1)?;
    port.writes(RXD_PTR, RAM + 0xC0)?;
    port.writes(RXD_MAXCNT, 1)?;
    let found = port.line(20, BIT);
    let wanted = 1 << 19 | 0x22 << 11 | 1 << 9 | 0x11 << 1;
    held(found == wanted, || format!("{found:#b}, not {wanted:#b}"))?;
    port.arrive(&[0x55, 0x66]);
    port.stored(&[0x55, 0x66], "the first buffer")?;
    port.runs(STARTTX)?;
    port.runs(STARTRX)?;
    port.block.advance(START);
    let found = port.line(10, BIT);
    held(found == 1 << 9 | 0x33 << 1, || {
        format!("the next: {found:#b}")
    })?;
    port.arrive(&[0x77]);
    let found = port.block.memory.0[0xC0];
    held(found == 0x77, || format!("the next buffer has {found:#x}"))
}

/// The choice: the number of the last one.
fn amount_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.sending()?;
    port.receives(3)?;
    port.arrive(&[1]);
    port.reads(TXD_AMOUNT, 0, "a byte has been sent")?;
    port.is_full(0, "a byte has arrived")
}

/// The choice: it ends as soon as it has started.
fn empty(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(STARTTX)?;
    port.block.advance(START);
    port.has(&[TXSTARTED, ENDTX], "nothing to send")?;
    port.reads(TXD_AMOUNT, 0, "nothing")?;
    port.runs(STARTRX)?;
    port.block.advance(START);
    port.has(&[RXSTARTED, ENDRX], "no room")?;
    port.is_full(0, "nothing")
}

/// The choice: nothing.
fn send_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.sends(&[0x55, 0x0F])?;
    port.block.advance(10);
    port.runs(STARTTX)?;
    port.block.advance(START - 10);
    port.has(&[TXSTARTED], "the first start counts")?;
    port.block.advance(BYTE);
    port.has(&[TXDRDY], "a byte")?;
    port.runs(STARTTX)?;
    port.block.advance(BYTE);
    port.has(&[TXDRDY, ENDTX], "the second byte")?;
    port.block.advance(BYTE);
    port.has(&[], "that was all")
}

fn send_stop(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.sending()?;
    port.block.advance(BIT);
    port.runs(STOPTX)?;
    port.block.advance(BYTE);
    port.has(&[TXDRDY, ENDTX, TXSTOPPED], "one of two bytes")?;
    port.reads(TXD_AMOUNT, 1, "one of two bytes")?;
    let rest = port.line(20, BIT);
    held(rest == 0xF_FFFF, || format!("then nothing: {rest:#b}"))?;
    // Before the first byte, and while CTS keeps it back.
    port.runs(STARTTX)?;
    port.runs(STOPTX)?;
    port.has(&[ENDTX, TXSTOPPED], "no byte")?;
    port.reads(TXD_AMOUNT, 0, "no byte")?;
    port.writes(CONFIG, FLOW)?;
    port.takes();
    port.sending()?;
    port.runs(STOPTX)?;
    port.has(&[ENDTX, TXSTOPPED], "CTS is 1")?;
    port.block.advance(4 * BYTE);
    port.has(&[], "it has stopped")
}

/// The choice: it is sent to its end.
fn stop_byte(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.sending()?;
    port.runs(STOPTX)?;
    port.runs(STOPTX)?;
    let found = port.line(9, BIT);
    held(found == 0x55 << 1, || format!("the byte: {found:#b}"))?;
    port.has(&[], "not yet")?;
    port.block.advance(BIT);
    port.has(&[TXDRDY, ENDTX, TXSTOPPED], "now")?;
    port.sending()?;
    port.block.advance(2 * BYTE);
    port.has(&[TXDRDY, ENDTX], "a stop counts once")
}

fn stopped(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(STOPTX)?;
    port.runs(STOPRX)?;
    port.has(&[TXSTOPPED, RXTO], "both answer")
}

fn cts(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.set_cts(false);
    port.writes(CONFIG, FLOW)?;
    port.sending()?;
    port.block.advance(5 * BIT);
    port.block.set_cts(true);
    port.block.advance(4 * BYTE);
    port.has(&[NCTS, TXDRDY], "the first byte, to its end")?;
    held(port.block.tx(), || "the line is at rest".to_owned())?;
    port.block.set_cts(false);
    let found = port.line(10, BIT);
    held(found == 1 << 9 | 0x0F << 1, || format!("then: {found:#b}"))?;
    port.has(&[CTS, TXDRDY, ENDTX], "the second byte")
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
    port.sending()?;
    port.block.advance(2 * BYTE);
    port.has(&[TXDRDY, ENDTX], "nothing waits")
}

/// The choice: 0.
fn rts_off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.asks(true, "the receiver has stopped")?;
    held(port.block.outputs()[0] == Some((0, false)), || {
        "its pin is 1".to_owned()
    })?;
    port.receives(1)?;
    port.arrive(&[1, 2, 3, 4]);
    port.asks(true, "the queue is crowded")
}

fn receive(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.receives(3)?;
    port.arrive(&[0x11, 0x22, 0x33]);
    port.stored(&[0x11, 0x22, 0x33], "from the address on")
}

fn received(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.receives(2)?;
    port.arrive(&[0x11]);
    port.has(&[RXDRDY], "the first one")?;
    port.arrive(&[0x22]);
    port.has(&[RXDRDY, ENDRX], "the second one")?;
    port.arrive(&[0x33]);
    port.has(&[RXDRDY], "one that waits")
}

fn receive_end(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for size in [2, 1] {
        port.receives(size)?;
        port.arrive(&[0x11, 0x22][..size as usize]);
        port.has(&[RXDRDY, ENDRX], "it is full")?;
        port.is_full(size, "the number of bytes")?;
    }
    Ok(())
}

/// The choice: nothing.
fn receive_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.receives(2)?;
    port.arrive(&[0x11]);
    port.has(&[RXDRDY], "the first one")?;
    port.runs(STARTRX)?;
    port.block.advance(START);
    port.has(&[], "nothing begins")?;
    port.arrive(&[0x22]);
    port.has(&[RXDRDY, ENDRX], "the buffer is full")?;
    port.stored(&[0x11, 0x22], "both of them")?;
    // A start that has begun is not begun anew.
    port.runs(STARTRX)?;
    port.block.advance(10);
    port.runs(STARTRX)?;
    port.block.advance(6);
    port.has(&[RXSTARTED], "after 16 cycles in all")
}

/// The choice: in its middle, and the byte is there in the middle of the first stop bit.
fn sample(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.receives(1)?;
    // Each bit is right only for two cycles.
    for n in 0..10 {
        let level = (1 << 9 | 0xA5 << 1) >> n & 1 != 0;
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
    port.has(&[RXDRDY, ENDRX], "it is there")?;
    port.stored(&[0xA5], "the levels in the middle")?;
    port.arrive(&[0x5A]);
    port.has(&[RXDRDY], "the next one can begin at once")
}

/// The choice: neither is the beginning of a byte.
fn line_low(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.set_rx(false);
    port.receives(2)?;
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
    port.stored(&[0x42], "this one is a byte")
}

fn queue(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.receives(1)?;
    port.arrive(&[0x11, 0x22, 0x33]);
    port.stored(&[0x11], "no room for more")?;
    port.takes();
    port.receives(4)?;
    port.stored(&[0x22, 0x33], "the queue comes first")?;
    port.arrive(&[0x44]);
    port.stored(&[0x22, 0x33, 0x44], "and the next one after it")
}

/// The choice: six bytes.
fn queue_size(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(STARTRX)?;
    port.block.advance(START);
    port.arrive(&[1, 2, 3, 4, 5, 6, 7]);
    port.takes();
    port.receives(8)?;
    port.stored(&[1, 2, 3, 4, 5, 6], "six of seven")
}

fn overrun(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(STARTRX)?;
    port.block.advance(START);
    port.arrive(&[1, 2, 3, 4, 5, 6]);
    port.has(&[RXSTARTED, ENDRX, RXDRDY], "they have room")?;
    port.reads(ERRORSRC, 0, "no error")?;
    port.arrive(&[7]);
    port.has(&[ERROR], "it is lost")?;
    port.reads(ERRORSRC, OVERRUN, "for want of room")
}

fn rts(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, FLOW)?;
    port.takes();
    port.asks(false, "it has not started")?;
    port.receives(1)?;
    port.asks(true, "it runs")?;
    port.arrive(&[1, 2]);
    port.asks(true, "there is room for five")?;
    port.arrive(&[3]);
    port.asks(false, "there is room for four")?;
    let mut port = Port::started(wrong);
    port.writes(CONFIG, FLOW)?;
    port.takes();
    port.receives(1)?;
    port.runs(STOPRX)?;
    port.asks(false, "it is to stop")
}

/// The choice: when the queue is empty.
fn rts_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, FLOW)?;
    port.takes();
    port.receives(1)?;
    port.arrive(&[1, 2, 3]);
    port.takes();
    port.receives_one_more()?;
    port.asks(false, "one is left in the queue")?;
    port.receives_one_more()?;
    port.asks(true, "it is empty")
}

impl Port {
    /// The next buffer takes a byte from the queue.
    fn receives_one_more(&mut self) -> Result<(), String> {
        self.runs(STARTRX)?;
        self.block.advance(START);
        self.has(&[RXSTARTED, ENDRX], "it is full at once")
    }
}

fn stop(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.receives(8)?;
    port.arrive(&[1]);
    port.has(&[RXDRDY], "the first one")?;
    port.runs(STOPRX)?;
    port.arrive(&[2, 3, 4]);
    port.runs(STOPRX)?;
    port.hears(1 << 9 | 5 << 1, 9);
    port.block.advance(BIT - 1);
    port.has(&[RXDRDY], "four more")?;
    port.is_full(0, "not yet")?;
    port.block.advance(1);
    port.has(&[ENDRX, RXTO], "the time is over")?;
    port.is_full(5, "all of them")?;
    port.arrive(&[6]);
    port.has(&[], "it hears nothing any more")?;
    port.stored(&[1, 2, 3, 4, 5], "five bytes")?;
    // Without a buffer there is no second end.
    port.receives(1)?;
    port.arrive(&[7]);
    port.has(&[RXDRDY, ENDRX], "it is full")?;
    port.runs(STOPRX)?;
    port.block.advance(4 * BYTE);
    port.has(&[RXTO], "one end is enough")
}

/// The choice: it begins a buffer, and the receiver stops all the same.
fn stop_start(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.receives(1)?;
    port.arrive(&[1]);
    port.takes();
    port.runs(STOPRX)?;
    port.receives(4)?;
    port.arrive(&[2]);
    port.has(&[RXDRDY], "it goes into the buffer")?;
    port.stored(&[2], "the second buffer")?;
    port.block.advance(3 * BYTE);
    port.has(&[ENDRX, RXTO], "the time is over")?;
    port.is_full(1, "one byte")
}

fn flush(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.receives(1)?;
    port.arrive(&[1, 2, 3]);
    port.runs(STOPRX)?;
    port.block.advance(4 * BYTE);
    port.has(&[RXDRDY, ENDRX, RXTO], "it has stopped")?;
    port.writes(RXD_MAXCNT, 5)?;
    port.runs(FLUSHRX)?;
    port.block.advance(1);
    port.has(&[ENDRX], "two have waited")?;
    port.is_full(2, "two have waited")?;
    port.stored(&[2, 3], "they come first")?;
    port.runs(FLUSHRX)?;
    port.block.advance(1);
    port.has(&[ENDRX], "none has waited")?;
    port.is_full(0, "none has waited")
}

/// The choice: nothing.
fn flush_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.receives(1)?;
    port.arrive(&[1, 2]);
    port.takes();
    port.runs(FLUSHRX)?;
    port.block.advance(1);
    port.has(&[], "it runs")?;
    port.runs(STOPRX)?;
    port.runs(FLUSHRX)?;
    port.block.advance(1);
    port.has(&[], "it has not stopped yet")
}

/// The choice: it does not.
fn flush_event(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(FLUSHRX)?;
    port.block.advance(1);
    port.has(&[ENDRX], "that alone")
}

fn parity_error(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, PARITY)?;
    port.receives(4)?;
    port.hears(1 << 10 | 0x07 << 1, 11);
    port.has(&[RXDRDY, ERROR], "the bit should be 1")?;
    port.reads(ERRORSRC, WRONG_PARITY, "its bit")?;
    port.stored(&[0x07], "it is stored")
}

fn framing(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.receives(4)?;
    port.hears(0x47 << 1, 10);
    port.takes();
    port.reads(ERRORSRC, FRAMING, "the stop bit was 0")?;
    port.stored(&[], "it is not stored")?;
    port.block.advance(BIT);
    port.arrive(&[0x48]);
    port.stored(&[0x48], "the next one is")
}

/// The choice: it does not.
fn lost_ready(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.receives(4)?;
    port.hears(0x47 << 1, 10);
    port.has(&[ERROR], "that alone")
}

/// The choice: it does not.
fn second_stop(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CONFIG, TWO_STOPS)?;
    port.receives(4)?;
    port.hears(1 << 9 | 0x47 << 1, 11);
    port.block.advance(BIT);
    port.reads(ERRORSRC, 0, "no error")?;
    port.stored(&[0x47], "it is stored")
}

fn line_break(wrong: Option<Wrong>) -> Result<(), String> {
    for (config, cycles) in [(0, BYTE), (PARITY | TWO_STOPS, 12 * BIT)] {
        let mut port = Port::started(wrong);
        port.writes(CONFIG, config)?;
        port.receives(4)?;
        port.block.set_rx(false);
        port.block.advance(cycles);
        port.has(&[ERROR], "the stop bit is 0")?;
        port.reads(ERRORSRC, FRAMING, "no break yet")?;
        port.block.advance(1);
        port.has(&[ERROR], "longer than a byte")?;
        port.reads(ERRORSRC, FRAMING | BREAK, "both of them")?;
        port.block.advance(4 * BYTE);
        port.has(&[], "it is one break")?;
        // Only the time without a 1 in between counts.
        port.writes(ERRORSRC, 0xF)?;
        port.block.set_rx(true);
        port.block.advance(BIT);
        port.block.set_rx(false);
        port.block.advance(3 * BIT);
        port.block.set_rx(true);
        port.block.advance(BIT);
        port.block.set_rx(false);
        port.block.advance(cycles);
        port.has(&[ERROR], "that is less")?;
        port.reads(ERRORSRC, FRAMING, "that is less")?;
        port.block.advance(1);
        port.reads(ERRORSRC, FRAMING | BREAK, "now it is a break")?;
    }
    Ok(())
}

fn errors_go_on(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.receives(4)?;
    port.hears(0, 20);
    port.block.advance(BIT);
    port.arrive(&[0x12]);
    port.stored(&[0x12], "after a break")
}

fn errors_clear(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.receives(4)?;
    port.hears(0, 20);
    port.writes(ERRORSRC, 0)?;
    port.reads(ERRORSRC, FRAMING | BREAK, "a 0 clears nothing")?;
    port.writes(ERRORSRC, FRAMING | OVERRUN)?;
    port.reads(ERRORSRC, BREAK, "a 1 clears its bit")?;
    port.writes(ERRORSRC, BREAK)?;
    port.reads(ERRORSRC, 0, "all are clear")
}

/// The choice: a byte that goes there is lost, one from there is 0, and both are counted.
fn outside(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(TXD_PTR, RAM + 0xFF)?;
    port.writes(TXD_MAXCNT, 2)?;
    port.block.memory.0[0xFF] = 0x31;
    port.runs(STARTTX)?;
    port.block.advance(START);
    let found = port.line(20, BIT);
    let wanted = 1 << 19 | 1 << 9 | 0x31 << 1;
    held(found == wanted, || format!("{found:#b}, not {wanted:#b}"))?;
    port.takes();
    port.writes(RXD_PTR, 0x1000)?;
    port.writes(RXD_MAXCNT, 1)?;
    port.runs(STARTRX)?;
    port.block.advance(START);
    port.arrive(&[0x55]);
    port.has(&[RXSTARTED, RXDRDY, ENDRX], "it is taken")?;
    port.is_full(1, "it is counted as one")?;
    let strays = port.block.port.strays();
    held(strays == 2, || format!("{strays} are counted"))
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(BAUDRATE, 0x1000_0000)?;
    port.writes(CONFIG, 0x11F)?;
    port.writes(SHORTS, 0x60)?;
    port.writes(INTENSET, u32::MAX)?;
    port.sends(&[1, 2])?;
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
        (BAUDRATE, 0x0400_0000),
        (RXD_PTR, 0),
        (RXD_MAXCNT, 0),
        (RXD_AMOUNT, 0),
        (TXD_PTR, 0),
        (TXD_MAXCNT, 0),
        (TXD_AMOUNT, 0),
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
        include_str!("../../../../profiles/nrf52833-uarte-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
