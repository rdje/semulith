//! The contract checks of the SPI master, realized (`MCU-NRF52833.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::nrf52_bus`] has the rules that all devices of the chip share, and
//! [`wrong`] has the masters that each break one of the contract's obligations. Beside each of them is another device, which
//! writes down what it hears and answers in the mode that the program has given the master.
//!
//! Where the product specification leaves a point open, the examination holds the model to its own choice, which is
//! not a fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::nrf52_bus::tests::Fault;
use crate::nrf52_bus::{INTENSET, SHORTS};

mod wrong;
use wrong::{Port, Wrong, M4, PINS, RAM};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-SPIM-MAP-POS",
        obligation: "OB-SPIM-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-SPIM-MAP-NEG",
        obligation: "OB-SPIM-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-SPIM-TASK-POS",
        obligation: "OB-SPIM-TASK",
        evidence: Evidence::Keeps(task),
    },
    ContractCheck {
        id: "CHK-SPIM-TASK-NEG",
        obligation: "OB-SPIM-TASK",
        evidence: Evidence::Refuses(task, Wrong::Bus(Fault::TasksStandStill)),
    },
    ContractCheck {
        id: "CHK-SPIM-TASK-OTHER-POS",
        obligation: "OB-SPIM-TASK-OTHER",
        evidence: Evidence::Keeps(task_other),
    },
    ContractCheck {
        id: "CHK-SPIM-TASK-OTHER-NEG",
        obligation: "OB-SPIM-TASK-OTHER",
        evidence: Evidence::Refuses(task_other, Wrong::Bus(Fault::AnyValueStarts)),
    },
    ContractCheck {
        id: "CHK-SPIM-TASK-READ-POS",
        obligation: "OB-SPIM-TASK-READ",
        evidence: Evidence::Keeps(task_read),
    },
    ContractCheck {
        id: "CHK-SPIM-TASK-READ-NEG",
        obligation: "OB-SPIM-TASK-READ",
        evidence: Evidence::Refuses(task_read, Wrong::Bus(Fault::TasksReadOne)),
    },
    ContractCheck {
        id: "CHK-SPIM-EVENT-POS",
        obligation: "OB-SPIM-EVENT",
        evidence: Evidence::Keeps(event),
    },
    ContractCheck {
        id: "CHK-SPIM-EVENT-NEG",
        obligation: "OB-SPIM-EVENT",
        evidence: Evidence::Refuses(event, Wrong::Bus(Fault::EventsFade)),
    },
    ContractCheck {
        id: "CHK-SPIM-EVENT-OTHER-POS",
        obligation: "OB-SPIM-EVENT-OTHER",
        evidence: Evidence::Keeps(event_other),
    },
    ContractCheck {
        id: "CHK-SPIM-EVENT-OTHER-NEG",
        obligation: "OB-SPIM-EVENT-OTHER",
        evidence: Evidence::Refuses(event_other, Wrong::Bus(Fault::AnyValueClears)),
    },
    ContractCheck {
        id: "CHK-SPIM-EVENT-AGAIN-POS",
        obligation: "OB-SPIM-EVENT-AGAIN",
        evidence: Evidence::Keeps(event_again),
    },
    ContractCheck {
        id: "CHK-SPIM-EVENT-AGAIN-NEG",
        obligation: "OB-SPIM-EVENT-AGAIN",
        evidence: Evidence::Refuses(event_again, Wrong::Bus(Fault::KeptEventsAreSilent)),
    },
    ContractCheck {
        id: "CHK-SPIM-INTERRUPT-POS",
        obligation: "OB-SPIM-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-SPIM-INTERRUPT-NEG",
        obligation: "OB-SPIM-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::Bus(Fault::EveryEventInterrupts)),
    },
    ContractCheck {
        id: "CHK-SPIM-INTERRUPT-END-POS",
        obligation: "OB-SPIM-INTERRUPT-END",
        evidence: Evidence::Keeps(interrupt_end),
    },
    ContractCheck {
        id: "CHK-SPIM-INTERRUPT-END-NEG",
        obligation: "OB-SPIM-INTERRUPT-END",
        evidence: Evidence::Refuses(interrupt_end, Wrong::Bus(Fault::InterruptsLinger)),
    },
    ContractCheck {
        id: "CHK-SPIM-ENABLE-POS",
        obligation: "OB-SPIM-ENABLE",
        evidence: Evidence::Keeps(enable),
    },
    ContractCheck {
        id: "CHK-SPIM-ENABLE-NEG",
        obligation: "OB-SPIM-ENABLE",
        evidence: Evidence::Refuses(enable, Wrong::Bus(Fault::SetWritesAll)),
    },
    ContractCheck {
        id: "CHK-SPIM-ENABLE-READ-POS",
        obligation: "OB-SPIM-ENABLE-READ",
        evidence: Evidence::Keeps(enable_read),
    },
    ContractCheck {
        id: "CHK-SPIM-ENABLE-READ-NEG",
        obligation: "OB-SPIM-ENABLE-READ",
        evidence: Evidence::Refuses(enable_read, Wrong::Bus(Fault::EnabledReadsZero)),
    },
    ContractCheck {
        id: "CHK-SPIM-SHORTCUT-POS",
        obligation: "OB-SPIM-SHORTCUT",
        evidence: Evidence::Keeps(shortcut),
    },
    ContractCheck {
        id: "CHK-SPIM-SHORTCUT-NEG",
        obligation: "OB-SPIM-SHORTCUT",
        evidence: Evidence::Refuses(shortcut, Wrong::Bus(Fault::ShortcutsAreOpen)),
    },
    ContractCheck {
        id: "CHK-SPIM-ACCESS-OTHER-POS",
        obligation: "OB-SPIM-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-SPIM-ACCESS-OTHER-NEG",
        obligation: "OB-SPIM-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-SPIM-RESERVED-POS",
        obligation: "OB-SPIM-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-SPIM-RESERVED-NEG",
        obligation: "OB-SPIM-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-SPIM-RESERVED-BITS-POS",
        obligation: "OB-SPIM-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-SPIM-RESERVED-BITS-NEG",
        obligation: "OB-SPIM-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-SPIM-READ-ONLY-POS",
        obligation: "OB-SPIM-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-SPIM-READ-ONLY-NEG",
        obligation: "OB-SPIM-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-SPIM-INSTANCES-POS",
        obligation: "OB-SPIM-INSTANCES",
        evidence: Evidence::Keeps(instances),
    },
    ContractCheck {
        id: "CHK-SPIM-INSTANCES-NEG",
        obligation: "OB-SPIM-INSTANCES",
        evidence: Evidence::Refuses(instances, Wrong::AllCanAll),
    },
    ContractCheck {
        id: "CHK-SPIM-LESS-REGISTERS-POS",
        obligation: "OB-SPIM-LESS-REGISTERS",
        evidence: Evidence::Keeps(less_registers),
    },
    ContractCheck {
        id: "CHK-SPIM-LESS-REGISTERS-NEG",
        obligation: "OB-SPIM-LESS-REGISTERS",
        evidence: Evidence::Refuses(less_registers, Wrong::LessHasNoRegisters),
    },
    ContractCheck {
        id: "CHK-SPIM-SWITCH-POS",
        obligation: "OB-SPIM-SWITCH",
        evidence: Evidence::Keeps(switch),
    },
    ContractCheck {
        id: "CHK-SPIM-SWITCH-NEG",
        obligation: "OB-SPIM-SWITCH",
        evidence: Evidence::Refuses(switch, Wrong::PinsAreAlwaysUsed),
    },
    ContractCheck {
        id: "CHK-SPIM-SWITCH-OTHER-POS",
        obligation: "OB-SPIM-SWITCH-OTHER",
        evidence: Evidence::Keeps(switch_other),
    },
    ContractCheck {
        id: "CHK-SPIM-SWITCH-OTHER-NEG",
        obligation: "OB-SPIM-SWITCH-OTHER",
        evidence: Evidence::Refuses(switch_other, Wrong::AnyValueTurnsOn),
    },
    ContractCheck {
        id: "CHK-SPIM-SWITCH-TASKS-POS",
        obligation: "OB-SPIM-SWITCH-TASKS",
        evidence: Evidence::Keeps(switch_tasks),
    },
    ContractCheck {
        id: "CHK-SPIM-SWITCH-TASKS-NEG",
        obligation: "OB-SPIM-SWITCH-TASKS",
        evidence: Evidence::Refuses(switch_tasks, Wrong::TasksWaitForTheSwitch),
    },
    ContractCheck {
        id: "CHK-SPIM-SWITCH-BUSY-POS",
        obligation: "OB-SPIM-SWITCH-BUSY",
        evidence: Evidence::Keeps(switch_busy),
    },
    ContractCheck {
        id: "CHK-SPIM-SWITCH-BUSY-NEG",
        obligation: "OB-SPIM-SWITCH-BUSY",
        evidence: Evidence::Refuses(switch_busy, Wrong::TransactionOutlivesTheSwitch),
    },
    ContractCheck {
        id: "CHK-SPIM-PINS-POS",
        obligation: "OB-SPIM-PINS",
        evidence: Evidence::Keeps(pins),
    },
    ContractCheck {
        id: "CHK-SPIM-PINS-NEG",
        obligation: "OB-SPIM-PINS",
        evidence: Evidence::Refuses(pins, Wrong::OnePortOfPins),
    },
    ContractCheck {
        id: "CHK-SPIM-PINS-WHEN-POS",
        obligation: "OB-SPIM-PINS-WHEN",
        evidence: Evidence::Keeps(pins_when),
    },
    ContractCheck {
        id: "CHK-SPIM-PINS-WHEN-NEG",
        obligation: "OB-SPIM-PINS-WHEN",
        evidence: Evidence::Refuses(pins_when, Wrong::PinsWaitForTheSwitch),
    },
    ContractCheck {
        id: "CHK-SPIM-INPUT-NONE-POS",
        obligation: "OB-SPIM-INPUT-NONE",
        evidence: Evidence::Keeps(input_none),
    },
    ContractCheck {
        id: "CHK-SPIM-INPUT-NONE-NEG",
        obligation: "OB-SPIM-INPUT-NONE",
        evidence: Evidence::Refuses(input_none, Wrong::InputFloatsHigh),
    },
    ContractCheck {
        id: "CHK-SPIM-START-POS",
        obligation: "OB-SPIM-START",
        evidence: Evidence::Keeps(start),
    },
    ContractCheck {
        id: "CHK-SPIM-START-NEG",
        obligation: "OB-SPIM-START",
        evidence: Evidence::Refuses(start, Wrong::BuffersExchanged),
    },
    ContractCheck {
        id: "CHK-SPIM-BUFFERS-WHEN-POS",
        obligation: "OB-SPIM-BUFFERS-WHEN",
        evidence: Evidence::Keeps(buffers_when),
    },
    ContractCheck {
        id: "CHK-SPIM-BUFFERS-WHEN-NEG",
        obligation: "OB-SPIM-BUFFERS-WHEN",
        evidence: Evidence::Refuses(buffers_when, Wrong::BuffersAreLive),
    },
    ContractCheck {
        id: "CHK-SPIM-STARTED-WHEN-POS",
        obligation: "OB-SPIM-STARTED-WHEN",
        evidence: Evidence::Keeps(started_when),
    },
    ContractCheck {
        id: "CHK-SPIM-STARTED-WHEN-NEG",
        obligation: "OB-SPIM-STARTED-WHEN",
        evidence: Evidence::Refuses(started_when, Wrong::StartedComesWithTheFirstBit),
    },
    ContractCheck {
        id: "CHK-SPIM-START-TIME-POS",
        obligation: "OB-SPIM-START-TIME",
        evidence: Evidence::Keeps(start_time),
    },
    ContractCheck {
        id: "CHK-SPIM-START-TIME-NEG",
        obligation: "OB-SPIM-START-TIME",
        evidence: Evidence::Refuses(start_time, Wrong::StartsAtOnce),
    },
    ContractCheck {
        id: "CHK-SPIM-ORDER-POS",
        obligation: "OB-SPIM-ORDER",
        evidence: Evidence::Keeps(order),
    },
    ContractCheck {
        id: "CHK-SPIM-ORDER-NEG",
        obligation: "OB-SPIM-ORDER",
        evidence: Evidence::Refuses(order, Wrong::OrderIsTurned),
    },
    ContractCheck {
        id: "CHK-SPIM-CPOL-POS",
        obligation: "OB-SPIM-CPOL",
        evidence: Evidence::Keeps(cpol),
    },
    ContractCheck {
        id: "CHK-SPIM-CPOL-NEG",
        obligation: "OB-SPIM-CPOL",
        evidence: Evidence::Refuses(cpol, Wrong::PolarityIsTurned),
    },
    ContractCheck {
        id: "CHK-SPIM-CPHA-POS",
        obligation: "OB-SPIM-CPHA",
        evidence: Evidence::Keeps(cpha),
    },
    ContractCheck {
        id: "CHK-SPIM-CPHA-NEG",
        obligation: "OB-SPIM-CPHA",
        evidence: Evidence::Refuses(cpha, Wrong::PhaseIsTurned),
    },
    ContractCheck {
        id: "CHK-SPIM-RATE-POS",
        obligation: "OB-SPIM-RATE",
        evidence: Evidence::Keeps(rate),
    },
    ContractCheck {
        id: "CHK-SPIM-RATE-NEG",
        obligation: "OB-SPIM-RATE",
        evidence: Evidence::Refuses(rate, Wrong::BitsAreTwiceAsLong),
    },
    ContractCheck {
        id: "CHK-SPIM-RATE-FAST-POS",
        obligation: "OB-SPIM-RATE-FAST",
        evidence: Evidence::Keeps(rate_fast),
    },
    ContractCheck {
        id: "CHK-SPIM-RATE-FAST-NEG",
        obligation: "OB-SPIM-RATE-FAST",
        evidence: Evidence::Refuses(rate_fast, Wrong::FastRatesAreSlow),
    },
    ContractCheck {
        id: "CHK-SPIM-RATE-OTHER-POS",
        obligation: "OB-SPIM-RATE-OTHER",
        evidence: Evidence::Keeps(rate_other),
    },
    ContractCheck {
        id: "CHK-SPIM-RATE-OTHER-NEG",
        obligation: "OB-SPIM-RATE-OTHER",
        evidence: Evidence::Refuses(rate_other, Wrong::OtherRatesAreTheFirst),
    },
    ContractCheck {
        id: "CHK-SPIM-CHANGE-POS",
        obligation: "OB-SPIM-CHANGE",
        evidence: Evidence::Keeps(change),
    },
    ContractCheck {
        id: "CHK-SPIM-CHANGE-NEG",
        obligation: "OB-SPIM-CHANGE",
        evidence: Evidence::Refuses(change, Wrong::ChangesWaitForTheByte),
    },
    ContractCheck {
        id: "CHK-SPIM-GAP-POS",
        obligation: "OB-SPIM-GAP",
        evidence: Evidence::Keeps(gap),
    },
    ContractCheck {
        id: "CHK-SPIM-GAP-NEG",
        obligation: "OB-SPIM-GAP",
        evidence: Evidence::Refuses(gap, Wrong::BytesHaveAPause),
    },
    ContractCheck {
        id: "CHK-SPIM-MOSI-REST-POS",
        obligation: "OB-SPIM-MOSI-REST",
        evidence: Evidence::Keeps(mosi_rest),
    },
    ContractCheck {
        id: "CHK-SPIM-MOSI-REST-NEG",
        obligation: "OB-SPIM-MOSI-REST",
        evidence: Evidence::Refuses(mosi_rest, Wrong::MosiKeepsTheLastBit),
    },
    ContractCheck {
        id: "CHK-SPIM-ORC-POS",
        obligation: "OB-SPIM-ORC",
        evidence: Evidence::Keeps(orc),
    },
    ContractCheck {
        id: "CHK-SPIM-ORC-NEG",
        obligation: "OB-SPIM-ORC",
        evidence: Evidence::Refuses(orc, Wrong::FillerIsZero),
    },
    ContractCheck {
        id: "CHK-SPIM-SURPLUS-POS",
        obligation: "OB-SPIM-SURPLUS",
        evidence: Evidence::Keeps(surplus),
    },
    ContractCheck {
        id: "CHK-SPIM-SURPLUS-NEG",
        obligation: "OB-SPIM-SURPLUS",
        evidence: Evidence::Refuses(surplus, Wrong::SurplusIsStored),
    },
    ContractCheck {
        id: "CHK-SPIM-ENDTX-POS",
        obligation: "OB-SPIM-ENDTX",
        evidence: Evidence::Keeps(endtx),
    },
    ContractCheck {
        id: "CHK-SPIM-ENDTX-NEG",
        obligation: "OB-SPIM-ENDTX",
        evidence: Evidence::Refuses(endtx, Wrong::EndTxComesWithTheEnd),
    },
    ContractCheck {
        id: "CHK-SPIM-ENDRX-POS",
        obligation: "OB-SPIM-ENDRX",
        evidence: Evidence::Keeps(endrx),
    },
    ContractCheck {
        id: "CHK-SPIM-ENDRX-NEG",
        obligation: "OB-SPIM-ENDRX",
        evidence: Evidence::Refuses(endrx, Wrong::EndRxComesWithEachByte),
    },
    ContractCheck {
        id: "CHK-SPIM-END-WHEN-POS",
        obligation: "OB-SPIM-END-WHEN",
        evidence: Evidence::Keeps(end_when),
    },
    ContractCheck {
        id: "CHK-SPIM-END-WHEN-NEG",
        obligation: "OB-SPIM-END-WHEN",
        evidence: Evidence::Refuses(end_when, Wrong::EndsComeWithTheLastEdge),
    },
    ContractCheck {
        id: "CHK-SPIM-END-POS",
        obligation: "OB-SPIM-END",
        evidence: Evidence::Keeps(end),
    },
    ContractCheck {
        id: "CHK-SPIM-END-NEG",
        obligation: "OB-SPIM-END",
        evidence: Evidence::Refuses(end, Wrong::EndComesWithTheFirst),
    },
    ContractCheck {
        id: "CHK-SPIM-AMOUNT-POS",
        obligation: "OB-SPIM-AMOUNT",
        evidence: Evidence::Keeps(amount),
    },
    ContractCheck {
        id: "CHK-SPIM-AMOUNT-NEG",
        obligation: "OB-SPIM-AMOUNT",
        evidence: Evidence::Refuses(amount, Wrong::AmountIsTheSize),
    },
    ContractCheck {
        id: "CHK-SPIM-AMOUNT-WHEN-POS",
        obligation: "OB-SPIM-AMOUNT-WHEN",
        evidence: Evidence::Keeps(amount_when),
    },
    ContractCheck {
        id: "CHK-SPIM-AMOUNT-WHEN-NEG",
        obligation: "OB-SPIM-AMOUNT-WHEN",
        evidence: Evidence::Refuses(amount_when, Wrong::AmountGrows),
    },
    ContractCheck {
        id: "CHK-SPIM-EMPTY-POS",
        obligation: "OB-SPIM-EMPTY",
        evidence: Evidence::Keeps(empty),
    },
    ContractCheck {
        id: "CHK-SPIM-EMPTY-NEG",
        obligation: "OB-SPIM-EMPTY",
        evidence: Evidence::Refuses(empty, Wrong::EmptyBuffersNeverEnd),
    },
    ContractCheck {
        id: "CHK-SPIM-STOP-POS",
        obligation: "OB-SPIM-STOP",
        evidence: Evidence::Keeps(stop),
    },
    ContractCheck {
        id: "CHK-SPIM-STOP-NEG",
        obligation: "OB-SPIM-STOP",
        evidence: Evidence::Refuses(stop, Wrong::StopCutsTheByte),
    },
    ContractCheck {
        id: "CHK-SPIM-STOP-ENDS-POS",
        obligation: "OB-SPIM-STOP-ENDS",
        evidence: Evidence::Keeps(stop_ends),
    },
    ContractCheck {
        id: "CHK-SPIM-STOP-ENDS-NEG",
        obligation: "OB-SPIM-STOP-ENDS",
        evidence: Evidence::Refuses(stop_ends, Wrong::StopsWithoutTheEnds),
    },
    ContractCheck {
        id: "CHK-SPIM-STOP-END-POS",
        obligation: "OB-SPIM-STOP-END",
        evidence: Evidence::Keeps(stop_end),
    },
    ContractCheck {
        id: "CHK-SPIM-STOP-END-NEG",
        obligation: "OB-SPIM-STOP-END",
        evidence: Evidence::Refuses(stop_end, Wrong::StopHasNoEnd),
    },
    ContractCheck {
        id: "CHK-SPIM-STOP-IDLE-POS",
        obligation: "OB-SPIM-STOP-IDLE",
        evidence: Evidence::Keeps(stop_idle),
    },
    ContractCheck {
        id: "CHK-SPIM-STOP-IDLE-NEG",
        obligation: "OB-SPIM-STOP-IDLE",
        evidence: Evidence::Refuses(stop_idle, Wrong::IdleStopIsSilent),
    },
    ContractCheck {
        id: "CHK-SPIM-STOP-START-POS",
        obligation: "OB-SPIM-STOP-START",
        evidence: Evidence::Keeps(stop_start),
    },
    ContractCheck {
        id: "CHK-SPIM-STOP-START-NEG",
        obligation: "OB-SPIM-STOP-START",
        evidence: Evidence::Refuses(stop_start, Wrong::StopSwallowsTheStart),
    },
    ContractCheck {
        id: "CHK-SPIM-STOP-SHORTCUT-POS",
        obligation: "OB-SPIM-STOP-SHORTCUT",
        evidence: Evidence::Keeps(stop_shortcut),
    },
    ContractCheck {
        id: "CHK-SPIM-STOP-SHORTCUT-NEG",
        obligation: "OB-SPIM-STOP-SHORTCUT",
        evidence: Evidence::Refuses(stop_shortcut, Wrong::ShortcutOutlivesTheStop),
    },
    ContractCheck {
        id: "CHK-SPIM-START-AGAIN-POS",
        obligation: "OB-SPIM-START-AGAIN",
        evidence: Evidence::Keeps(start_again),
    },
    ContractCheck {
        id: "CHK-SPIM-START-AGAIN-NEG",
        obligation: "OB-SPIM-START-AGAIN",
        evidence: Evidence::Refuses(start_again, Wrong::SecondStartIsLost),
    },
    ContractCheck {
        id: "CHK-SPIM-SUSPEND-POS",
        obligation: "OB-SPIM-SUSPEND",
        evidence: Evidence::Keeps(suspend),
    },
    ContractCheck {
        id: "CHK-SPIM-SUSPEND-NEG",
        obligation: "OB-SPIM-SUSPEND",
        evidence: Evidence::Refuses(suspend, Wrong::SuspendIsIgnored),
    },
    ContractCheck {
        id: "CHK-SPIM-RESUME-POS",
        obligation: "OB-SPIM-RESUME",
        evidence: Evidence::Keeps(resume),
    },
    ContractCheck {
        id: "CHK-SPIM-RESUME-NEG",
        obligation: "OB-SPIM-RESUME",
        evidence: Evidence::Refuses(resume, Wrong::ResumeBeginsAgain),
    },
    ContractCheck {
        id: "CHK-SPIM-RESUME-OTHER-POS",
        obligation: "OB-SPIM-RESUME-OTHER",
        evidence: Evidence::Keeps(resume_other),
    },
    ContractCheck {
        id: "CHK-SPIM-RESUME-OTHER-NEG",
        obligation: "OB-SPIM-RESUME-OTHER",
        evidence: Evidence::Refuses(resume_other, Wrong::SuspendCannotBeTakenBack),
    },
    ContractCheck {
        id: "CHK-SPIM-SUSPEND-LAST-POS",
        obligation: "OB-SPIM-SUSPEND-LAST",
        evidence: Evidence::Keeps(suspend_last),
    },
    ContractCheck {
        id: "CHK-SPIM-SUSPEND-LAST-NEG",
        obligation: "OB-SPIM-SUSPEND-LAST",
        evidence: Evidence::Refuses(suspend_last, Wrong::SuspendHoldsTheEnd),
    },
    ContractCheck {
        id: "CHK-SPIM-SUSPEND-IDLE-POS",
        obligation: "OB-SPIM-SUSPEND-IDLE",
        evidence: Evidence::Keeps(suspend_idle),
    },
    ContractCheck {
        id: "CHK-SPIM-SUSPEND-IDLE-NEG",
        obligation: "OB-SPIM-SUSPEND-IDLE",
        evidence: Evidence::Refuses(suspend_idle, Wrong::SuspendWaitsForAStart),
    },
    ContractCheck {
        id: "CHK-SPIM-STOP-SUSPENDED-POS",
        obligation: "OB-SPIM-STOP-SUSPENDED",
        evidence: Evidence::Keeps(stop_suspended),
    },
    ContractCheck {
        id: "CHK-SPIM-STOP-SUSPENDED-NEG",
        obligation: "OB-SPIM-STOP-SUSPENDED",
        evidence: Evidence::Refuses(stop_suspended, Wrong::StopWaitsForResume),
    },
    ContractCheck {
        id: "CHK-SPIM-SAMPLE-POS",
        obligation: "OB-SPIM-SAMPLE",
        evidence: Evidence::Keeps(sample),
    },
    ContractCheck {
        id: "CHK-SPIM-SAMPLE-NEG",
        obligation: "OB-SPIM-SAMPLE",
        evidence: Evidence::Refuses(sample, Wrong::LessReadsLate),
    },
    ContractCheck {
        id: "CHK-SPIM-RXDELAY-POS",
        obligation: "OB-SPIM-RXDELAY",
        evidence: Evidence::Keeps(rxdelay),
    },
    ContractCheck {
        id: "CHK-SPIM-RXDELAY-NEG",
        obligation: "OB-SPIM-RXDELAY",
        evidence: Evidence::Refuses(rxdelay, Wrong::DelayIsIgnored),
    },
    ContractCheck {
        id: "CHK-SPIM-CSN-POS",
        obligation: "OB-SPIM-CSN",
        evidence: Evidence::Keeps(csn),
    },
    ContractCheck {
        id: "CHK-SPIM-CSN-NEG",
        obligation: "OB-SPIM-CSN",
        evidence: Evidence::Refuses(csn, Wrong::CsnComesWithTheFirstBit),
    },
    ContractCheck {
        id: "CHK-SPIM-CSN-END-POS",
        obligation: "OB-SPIM-CSN-END",
        evidence: Evidence::Keeps(csn_end),
    },
    ContractCheck {
        id: "CHK-SPIM-CSN-END-NEG",
        obligation: "OB-SPIM-CSN-END",
        evidence: Evidence::Refuses(csn_end, Wrong::EndIgnoresCsn),
    },
    ContractCheck {
        id: "CHK-SPIM-CSNPOL-POS",
        obligation: "OB-SPIM-CSNPOL",
        evidence: Evidence::Keeps(csnpol),
    },
    ContractCheck {
        id: "CHK-SPIM-CSNPOL-NEG",
        obligation: "OB-SPIM-CSNPOL",
        evidence: Evidence::Refuses(csnpol, Wrong::CsnIsTurned),
    },
    ContractCheck {
        id: "CHK-SPIM-CSNDUR-POS",
        obligation: "OB-SPIM-CSNDUR",
        evidence: Evidence::Keeps(csndur),
    },
    ContractCheck {
        id: "CHK-SPIM-CSNDUR-NEG",
        obligation: "OB-SPIM-CSNDUR",
        evidence: Evidence::Refuses(csndur, Wrong::DurationIsIgnored),
    },
    ContractCheck {
        id: "CHK-SPIM-CSNDUR-EXACT-POS",
        obligation: "OB-SPIM-CSNDUR-EXACT",
        evidence: Evidence::Keeps(csndur_exact),
    },
    ContractCheck {
        id: "CHK-SPIM-CSNDUR-EXACT-NEG",
        obligation: "OB-SPIM-CSNDUR-EXACT",
        evidence: Evidence::Refuses(csndur_exact, Wrong::CsnStaysAMicrosecond),
    },
    ContractCheck {
        id: "CHK-SPIM-DCX-POS",
        obligation: "OB-SPIM-DCX",
        evidence: Evidence::Keeps(dcx),
    },
    ContractCheck {
        id: "CHK-SPIM-DCX-NEG",
        obligation: "OB-SPIM-DCX",
        evidence: Evidence::Refuses(dcx, Wrong::CommandsAreHigh),
    },
    ContractCheck {
        id: "CHK-SPIM-DCX-ALL-POS",
        obligation: "OB-SPIM-DCX-ALL",
        evidence: Evidence::Keeps(dcx_all),
    },
    ContractCheck {
        id: "CHK-SPIM-DCX-ALL-NEG",
        obligation: "OB-SPIM-DCX-ALL",
        evidence: Evidence::Refuses(dcx_all, Wrong::FifteenAreCounted),
    },
    ContractCheck {
        id: "CHK-SPIM-DCX-REST-POS",
        obligation: "OB-SPIM-DCX-REST",
        evidence: Evidence::Keeps(dcx_rest),
    },
    ContractCheck {
        id: "CHK-SPIM-DCX-REST-NEG",
        obligation: "OB-SPIM-DCX-REST",
        evidence: Evidence::Refuses(dcx_rest, Wrong::DcxRestsLow),
    },
    ContractCheck {
        id: "CHK-SPIM-COMMAND-WHEN-POS",
        obligation: "OB-SPIM-COMMAND-WHEN",
        evidence: Evidence::Keeps(command_when),
    },
    ContractCheck {
        id: "CHK-SPIM-COMMAND-WHEN-NEG",
        obligation: "OB-SPIM-COMMAND-WHEN",
        evidence: Evidence::Refuses(command_when, Wrong::CommandsAreReadAtTheStart),
    },
    ContractCheck {
        id: "CHK-SPIM-STALL-POS",
        obligation: "OB-SPIM-STALL",
        evidence: Evidence::Keeps(stall),
    },
    ContractCheck {
        id: "CHK-SPIM-STALL-NEG",
        obligation: "OB-SPIM-STALL",
        evidence: Evidence::Refuses(stall, Wrong::EveryByteStalls),
    },
    ContractCheck {
        id: "CHK-SPIM-LIST-POS",
        obligation: "OB-SPIM-LIST",
        evidence: Evidence::Keeps(list),
    },
    ContractCheck {
        id: "CHK-SPIM-LIST-NEG",
        obligation: "OB-SPIM-LIST",
        evidence: Evidence::Refuses(list, Wrong::ListsAreIgnored),
    },
    ContractCheck {
        id: "CHK-SPIM-LIST-WHEN-POS",
        obligation: "OB-SPIM-LIST-WHEN",
        evidence: Evidence::Keeps(list_when),
    },
    ContractCheck {
        id: "CHK-SPIM-LIST-WHEN-NEG",
        obligation: "OB-SPIM-LIST-WHEN",
        evidence: Evidence::Refuses(list_when, Wrong::ListsGoOnByTheAmount),
    },
    ContractCheck {
        id: "CHK-SPIM-LIST-OTHER-POS",
        obligation: "OB-SPIM-LIST-OTHER",
        evidence: Evidence::Keeps(list_other),
    },
    ContractCheck {
        id: "CHK-SPIM-LIST-OTHER-NEG",
        obligation: "OB-SPIM-LIST-OTHER",
        evidence: Evidence::Refuses(list_other, Wrong::AnyValueIsAList),
    },
    ContractCheck {
        id: "CHK-SPIM-FETCH-WHEN-POS",
        obligation: "OB-SPIM-FETCH-WHEN",
        evidence: Evidence::Keeps(fetch_when),
    },
    ContractCheck {
        id: "CHK-SPIM-FETCH-WHEN-NEG",
        obligation: "OB-SPIM-FETCH-WHEN",
        evidence: Evidence::Refuses(fetch_when, Wrong::FetchesAllAtOnce),
    },
    ContractCheck {
        id: "CHK-SPIM-STORE-WHEN-POS",
        obligation: "OB-SPIM-STORE-WHEN",
        evidence: Evidence::Keeps(store_when),
    },
    ContractCheck {
        id: "CHK-SPIM-STORE-WHEN-NEG",
        obligation: "OB-SPIM-STORE-WHEN",
        evidence: Evidence::Refuses(store_when, Wrong::StoresAtTheEnd),
    },
    ContractCheck {
        id: "CHK-SPIM-RESET-POS",
        obligation: "OB-SPIM-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-SPIM-RESET-NEG",
        obligation: "OB-SPIM-RESET",
        evidence: Evidence::Refuses(reset, Wrong::ResetKeepsTheSpeed),
    },
    ContractCheck {
        id: "CHK-SPIM-OUTSIDE-POS",
        obligation: "OB-SPIM-OUTSIDE",
        evidence: Evidence::Keeps(outside),
    },
    ContractCheck {
        id: "CHK-SPIM-OUTSIDE-NEG",
        obligation: "OB-SPIM-OUTSIDE",
        evidence: Evidence::Refuses(outside, Wrong::OutsideWrapsAround),
    },
];

/// Cycles from the start to the first bit, those of a bit at the speed of most examinations, and those of a byte.
const HEAD: u64 = 64;
const BIT: u64 = 16;
const BYTE: u64 = 8 * BIT;
/// CSN goes back this long after the last bit, unless the program says something else.
const TAIL: u64 = 2;

const RXD_MAXCNT: u64 = RXD_PTR + 4;
const RXD_AMOUNT: u64 = RXD_PTR + 8;
const RXD_LIST: u64 = RXD_PTR + 12;
const TXD_MAXCNT: u64 = TXD_PTR + 4;
const TXD_AMOUNT: u64 = TXD_PTR + 8;
const TXD_LIST: u64 = TXD_PTR + 12;

/// The shortcut from `END` to `START`.
const AGAIN: u32 = 1 << 17;
/// Where the buffer for what comes in is, and what is there before.
const IN: usize = 0x80;
const BEFORE: u8 = 0x55;

fn bits(bytes: &[u8]) -> Vec<bool> {
    let bit = |byte: &u8, n: u32| byte >> (7 - n) & 1 == 1;
    bytes
        .iter()
        .flat_map(|byte| (0..8).map(move |n| bit(byte, n)))
        .collect()
}

/// What SCK, MOSI, CSN and DCX were in each cycle.
type Trace = Vec<[bool; 4]>;

/// The cycles in which a line has another level than before.
fn edges(trace: &Trace, line: usize) -> Vec<u64> {
    (1..trace.len())
        .filter(|at| trace[*at][line] != trace[at - 1][line])
        .map(|at| at as u64)
        .collect()
}

impl Port {
    fn runs(&mut self, task: u32) -> Result<(), String> {
        self.writes(4 * u64::from(task), 1)
    }

    /// Exactly these events have happened since the last look.
    fn has(&mut self, events: &[u32], why: &str) -> Result<(), String> {
        let wanted = events.iter().fold(0, |all, event| all | 1 << event);
        let kept = self.block.master.signals.kept();
        (0..32)
            .filter(|event| kept >> event & 1 != 0)
            .for_each(|event| self.block.clears(event));
        held(kept == wanted, || {
            format!("{why}: the events {kept:#x}, not {wanted:#x}")
        })
    }

    /// The buffers for a transaction: these bytes go out, and `count` come in.
    fn prepares(&mut self, bytes: &[u8], count: usize) -> Result<(), String> {
        self.block.memory.bytes[..bytes.len()].copy_from_slice(bytes);
        self.block.memory.bytes[IN..].fill(BEFORE);
        self.writes(TXD_PTR, RAM)?;
        self.writes(TXD_MAXCNT, bytes.len() as u32)?;
        self.writes(RXD_PTR, RAM + IN as u32)?;
        self.writes(RXD_MAXCNT, count as u32)
    }

    /// It begins, and the other device answers with the bytes `gives`, of which `count` are stored.
    fn begins(&mut self, bytes: &[u8], gives: &[u8], count: usize) -> Result<(), String> {
        self.prepares(bytes, count)?;
        self.meets(gives);
        self.runs(START)
    }

    /// The other device is ready for a new transaction.
    fn meets(&mut self, gives: &[u8]) {
        self.block.meets(bits(gives));
    }

    /// The other device has heard these bytes and no others.
    fn heard(&self, bytes: &[u8], why: &str) -> Result<(), String> {
        let found = &self.block.other;
        held(found.heard == bits(bytes) && !found.is_unsure, || {
            let level = |bit: &bool| if *bit { '1' } else { '0' };
            let said: String = found.heard.iter().map(level).collect();
            format!(
                "{why}: heard {said}, not {bytes:x?}, unsure: {}",
                found.is_unsure
            )
        })
    }

    /// These bytes have come in, and nothing behind them.
    fn stored(&self, bytes: &[u8], why: &str) -> Result<(), String> {
        let found = &self.block.memory.bytes[IN..=IN + bytes.len()];
        let is_right = found[..bytes.len()] == *bytes && found[bytes.len()] == BEFORE;
        held(is_right, || format!("{why}: {found:x?}, not {bytes:x?}"))
    }

    /// What the lines do in the next cycles. One without a pin is 0.
    fn trace(&mut self, cycles: u64) -> Trace {
        let mut trace = Vec::new();
        for _ in 0..cycles {
            let level = |line: Option<(u32, bool)>| line.is_some_and(|(_, level)| level);
            trace.push(self.block.outputs().map(level));
            self.block.advance(1);
        }
        trace
    }

    /// The levels of SCK, MOSI, CSN and DCX.
    fn lines(&self, wanted: [u8; 4], why: &str) -> Result<(), String> {
        let found = self
            .block
            .outputs()
            .map(|line| line.map(|(_, level)| u8::from(level)));
        held(found == wanted.map(Some), || {
            format!("{why}: {found:?}, not {wanted:?}")
        })
    }

    /// Nothing goes on for a long time.
    fn rests(&mut self, why: &str) -> Result<(), String> {
        let first = self.block.outputs();
        for _ in 0..4 * BYTE {
            self.block.advance(1);
            let lines = self.block.outputs();
            held(lines == first, || format!("{why}: the lines are {lines:?}"))?;
        }
        self.has(&[], why)
    }
}

/// The cycle in which the first bit of a byte is read: MISO is 1 for a single cycle, a later one each time.
fn first_read(make: impl Fn() -> Result<Port, String>) -> Result<u64, String> {
    for cycle in 0..HEAD + BYTE {
        let mut port = make()?;
        port.begins(&[0], &[], 1)?;
        port.block.pulse = Some(cycle);
        port.block.advance(HEAD + BYTE + 20);
        if port.block.memory.bytes[IN] == 0x80 {
            return Ok(cycle + 1);
        }
    }
    Err("the first bit is never read".to_owned())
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
        (STALLSTAT, 1),
        (ENABLE, 3),
        (PSEL, 0x10),
        (PSEL + 4, 0x11),
        (PSEL + 8, 0x12),
        (PSEL + 12, 0x13),
        (FREQUENCY, 0x14),
        (RXD_PTR, 0x15),
        (RXD_MAXCNT, 0x16),
        (RXD_LIST, 2),
        (TXD_PTR, 0x18),
        (TXD_MAXCNT, 0x19),
        (TXD_LIST, 3),
        (CONFIG, 5),
        (RXDELAY, 6),
        (CSNDUR, 0x1D),
        (CSNPOL, 1),
        (PSELDCX, 0x1F),
        (DCXCNT, 9),
        (ORC, 0x21),
    ];
    for (offset, data) in places {
        port.writes(offset, data)?;
    }
    for (offset, data) in places {
        port.reads(offset, data, "each register is where the table says")?;
    }
    held(port.block.master.pins[0] == 0x10, || {
        "SCK has another pin".to_owned()
    })?;
    port.reads(RXD_AMOUNT, 0, "nothing has come in")?;
    port.reads(TXD_AMOUNT, 0, "nothing has gone out")
}

fn shortcut(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).takes_its_shortcuts(|odd, _| {
        let has_begun = odd.master.is_working();
        odd.master.drops();
        has_begun
    })
}

fn instances(wrong: Option<Wrong>) -> Result<(), String> {
    let mut less = Port::less(wrong);
    let lines = less.block.outputs();
    let has = lines.map(|line| line.is_some());
    held(has == [true, true, false, false], || {
        format!("one of the first three has {lines:?}")
    })?;
    less.begins(&[0x96], &[0x5A], 1)?;
    less.block.advance(HEAD + BYTE);
    less.has(&[STARTED, ENDTX, ENDRX, END], "it needs no CSN")?;
    less.heard(&[0x96], "it sends")?;
    less.stored(&[0x5A], "it reads")?;
    let lines = Port::started(wrong).block.outputs();
    let pins = lines.map(|line| line.map(|(pin, _)| pin));
    held(pins == [Some(0), Some(1), Some(3), Some(4)], || {
        format!("the fourth has {lines:?}")
    })
}

/// The choice is that they keep what is written, and do nothing.
fn less_registers(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::less(wrong);
    let places = [
        (PSEL + 12, 9),
        (RXDELAY, 7),
        (CSNDUR, 200),
        (CSNPOL, 1),
        (PSELDCX, 8),
        (DCXCNT, 3),
    ];
    for (offset, data) in places {
        port.writes(offset, data)?;
        port.reads(offset, data, "it is kept")?;
    }
    port.begins(&[0x96], &[0x5A], 1)?;
    port.block.advance(HEAD + BYTE);
    port.has(&[STARTED, ENDTX, ENDRX, END], "no time has changed")?;
    port.stored(&[0x5A], "it reads")
}

fn switch(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::fresh(wrong);
    port.block.master.pins = PINS;
    let lines = port.block.outputs();
    held(lines == [None; 4], || format!("off, it has {lines:?}"))?;
    port.writes(ENABLE, ON)?;
    port.lines([0, 0, 1, 1], "on")?;
    port.writes(FREQUENCY, M4)?;
    port.begins(&[0xC5], &[0x3A], 1)?;
    port.block.advance(HEAD + BYTE + TAIL);
    port.heard(&[0xC5], "on, it works")?;
    port.stored(&[0x3A], "on, it works")
}

/// The choice is that the master is off.
fn switch_other(wrong: Option<Wrong>) -> Result<(), String> {
    for value in [1, 2, 3, 6, 8, 15] {
        let mut port = Port::started(wrong);
        port.writes(ENABLE, value)?;
        let lines = port.block.outputs();
        held(lines == [None; 4], || format!("{value}: it has {lines:?}"))?;
        port.begins(&[1], &[], 0)?;
        port.rests("it does nothing")?;
    }
    Ok(())
}

/// The choice is that they do nothing.
fn switch_tasks(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(ENABLE, 0)?;
    port.begins(&[1, 2], &[], 0)?;
    port.runs(STOP)?;
    port.runs(SUSPEND)?;
    port.runs(RESUME)?;
    port.has(&[], "it is off")?;
    port.writes(ENABLE, ON)?;
    port.rests("it was off when the tasks came")
}

/// The choice is that the pins are free at once, and that no event tells of it.
fn switch_busy(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.begins(&[0xFF, 0xFF], &[], 2)?;
    port.block.advance(HEAD + BIT + 3);
    port.has(&[STARTED], "it goes on")?;
    port.runs(START)?;
    port.writes(ENABLE, 0)?;
    let lines = port.block.outputs();
    held(lines == [None; 4], || format!("it still has {lines:?}"))?;
    port.rests("it is off")?;
    port.writes(ENABLE, ON)?;
    port.lines([0, 0, 1, 1], "it is on again")?;
    port.rests("nothing is left of it")
}

fn pins(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::fresh(wrong);
    for (which, pin) in [33, 12, 40, 31, 32].into_iter().enumerate() {
        let place = if which == DCX {
            PSELDCX
        } else {
            PSEL + 4 * which as u64
        };
        port.writes(place, pin)?;
    }
    port.writes(ENABLE, ON)?;
    let found = port.block.outputs().map(|line| line.map(|(pin, _)| pin));
    let wanted = [33, 12, 31, 32].map(Some);
    held(found == wanted, || {
        format!("the pins are {found:?}, not {wanted:?}")
    })?;
    let input = port.block.input();
    held(input == Some(40), || format!("MISO is {input:?}"))?;
    port.writes(ENABLE, 0)?;
    port.writes(PSEL, 1 << 31 | 5)?;
    port.writes(ENABLE, ON)?;
    let sck = port.block.outputs()[0];
    held(sck.is_none(), || {
        format!("SCK is not connected, but {sck:?}")
    })
}

/// The choice is that it counts at once.
fn pins_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(PSEL, 9)?;
    port.writes(PSELDCX, 8)?;
    let [sck, .., dcx] = port.block.outputs();
    held(sck == Some((9, false)) && dcx == Some((8, true)), || {
        format!("SCK is {sck:?}, and DCX {dcx:?}")
    })
}

/// The choice is 0.
fn input_none(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(PSEL + 8, u32::MAX)?;
    port.begins(&[1, 2], &[0xFF, 0xFF], 2)?;
    port.block.advance(HEAD + 2 * BYTE + TAIL);
    port.stored(&[0, 0], "MISO has no pin")
}

fn start(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.rests("nobody has started it")?;
    port.begins(&[0x9A, 0x00, 0xC7], &[0x31, 0xFE, 0x68], 3)?;
    port.block.advance(HEAD + 3 * BYTE + TAIL);
    port.has(&[STARTED, ENDTX, ENDRX, END], "it is over")?;
    port.heard(&[0x9A, 0x00, 0xC7], "all of it goes out")?;
    port.stored(&[0x31, 0xFE, 0x68], "all of it comes in")?;
    port.rests("once")
}

fn buffers_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.begins(&[1, 2, 3, 4, 5], &[6, 7, 8, 9, 10], 2)?;
    port.writes(TXD_PTR, RAM + 3)?;
    port.writes(TXD_MAXCNT, 1)?;
    port.writes(RXD_PTR, RAM + IN as u32 + 8)?;
    port.writes(RXD_MAXCNT, 1)?;
    port.block.advance(HEAD + 5 * BYTE + TAIL);
    port.has(&[STARTED, ENDTX, ENDRX, END], "the first one")?;
    port.heard(&[1, 2, 3, 4, 5], "the first one has its values")?;
    port.stored(&[6, 7], "the first one has its values")?;
    port.meets(&[11]);
    port.runs(START)?;
    port.block.advance(TAIL + HEAD + BYTE + TAIL);
    port.heard(&[4], "the second has the new ones")?;
    let found = port.block.memory.bytes[IN + 8];
    held(found == 11, || format!("{found} came in"))
}

/// The choice is that it happens with the start.
fn started_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.begins(&[1], &[], 0)?;
    port.has(&[STARTED], "at once")?;
    port.block.advance(HEAD + 1);
    port.has(&[ENDRX], "not again")
}

/// The choice is 64 cycles, or `CSNDUR` if that is more.
fn start_time(wrong: Option<Wrong>) -> Result<(), String> {
    for (gap, wanted) in [(2, HEAD), (64, HEAD), (65, 65), (255, 255)] {
        let mut port = Port::started(wrong);
        port.writes(CONFIG, CPHA)?;
        port.writes(CSNDUR, gap)?;
        port.begins(&[0xFF], &[], 0)?;
        let trace = port.trace(300);
        for line in [0, 1] {
            let first = edges(&trace, line).first().copied();
            held(first == Some(wanted), || {
                format!("with {gap}, line {line} changes after {first:?}, not {wanted}")
            })?;
        }
    }
    Ok(())
}

fn order(wrong: Option<Wrong>) -> Result<(), String> {
    for (config, sent, read) in [(0, 0xA1, 0x13), (ORDER, 0x85, 0xC8)] {
        let mut port = Port::started(wrong);
        port.writes(CONFIG, config)?;
        port.begins(&[0xA1], &[0x13], 1)?;
        port.block.advance(HEAD + BYTE + TAIL);
        port.heard(&[sent], "in this order")?;
        port.stored(&[read], "in this order")?;
    }
    Ok(())
}

fn cpol(wrong: Option<Wrong>) -> Result<(), String> {
    for config in 0..8 {
        let rest = config & CPOL != 0;
        let mut port = Port::started(wrong);
        port.writes(CONFIG, config)?;
        port.begins(&[1, 2], &[], 0)?;
        let trace = port.trace(HEAD + 2 * BYTE + 10);
        let sck: Vec<bool> = trace.iter().map(|lines| lines[0]).collect();
        let bytes = HEAD as usize..(HEAD + 2 * BYTE) as usize;
        let is_at_rest = |levels: &[bool]| levels.iter().all(|level| *level == rest);
        held(is_at_rest(&sck[..bytes.start]), || {
            format!("{config}: SCK before the first bit")
        })?;
        held(is_at_rest(&sck[bytes.end..]), || {
            format!("{config}: SCK after the last bit")
        })?;
        let count = edges(&trace, 0).len();
        held(count == 32, || format!("{config}: SCK has {count} edges"))?;
    }
    Ok(())
}

fn cpha(wrong: Option<Wrong>) -> Result<(), String> {
    for config in [0, CPHA, CPOL, CPOL | CPHA] {
        let make = || {
            let mut port = Port::started(wrong);
            port.writes(CONFIG, config)?;
            port.writes(RXDELAY, 0)?;
            Ok(port)
        };
        let read = first_read(make)?;
        let mut port = make()?;
        port.begins(&[0xAA], &[0x2D], 1)?;
        let trace = port.trace(HEAD + BYTE + 10);
        let clock = edges(&trace, 0);
        let is_late = config & CPHA != 0;
        // The first bit is there before the first edge, or comes with it.
        let changes: Vec<u64> = edges(&trace, 1).into_iter().skip(1).take(6).collect();
        let shifts: Vec<u64> = clock
            .iter()
            .copied()
            .skip(if is_late { 2 } else { 1 })
            .step_by(2)
            .take(6)
            .collect();
        held(changes == shifts, || {
            format!("{config}: MOSI changes at {changes:?}, not at the edges {shifts:?}")
        })?;
        let wanted = clock[usize::from(is_late)];
        held(read == wanted, || {
            format!("{config}: MISO is read at {read}, not at {wanted}")
        })?;
        port.heard(&[0xAA], "the other side reads at the other edge")?;
        port.stored(&[0x2D], "both sides have the same mode")?;
    }
    Ok(())
}

/// How long the bits of a byte take, if all take the same time.
fn bit(port: &mut Port, frequency: u32) -> Result<u64, String> {
    port.writes(FREQUENCY, frequency)?;
    port.writes(RXDELAY, 0)?;
    port.begins(&[0x5A], &[], 0)?;
    let trace = port.trace(HEAD + 8 * 1024 + 10);
    let clock = edges(&trace, 0);
    held(clock.len() == 16, || {
        format!("{frequency:#x}: {} edges", clock.len())
    })?;
    let bit = clock[2] - clock[0];
    let is_even = clock.windows(2).all(|two| two[1] - two[0] == bit / 2);
    held(is_even, || {
        format!("{frequency:#x}: the edges are {clock:?}")
    })?;
    Ok(bit)
}

fn rate(wrong: Option<Wrong>) -> Result<(), String> {
    let kbps = [125, 250, 500, 1000, 2000, 4000, 8000];
    for (n, speed) in kbps.into_iter().enumerate() {
        for mut port in [Port::less(wrong), Port::started(wrong)] {
            let found = bit(&mut port, 0x0200_0000 << n)?;
            held(found == 64_000 / speed, || {
                format!("{speed} kbps: a bit has {found} cycles")
            })?;
        }
    }
    Ok(())
}

fn rate_fast(wrong: Option<Wrong>) -> Result<(), String> {
    for (frequency, wanted) in [(M16.0, 4), (M32.0, 2)] {
        let found = bit(&mut Port::started(wrong), frequency)?;
        held(found == wanted, || {
            format!("{frequency:#x}: a bit has {found} cycles")
        })?;
    }
    Ok(())
}

/// The choice is a rule that gives the seven rates up to 8 Mbps too.
fn rate_other(wrong: Option<Wrong>) -> Result<(), String> {
    for (frequency, wanted) in [(0x3000_0000, 20), (0x0100_0000, 1024), (u32::MAX, 8)] {
        let found = bit(&mut Port::started(wrong), frequency)?;
        held(found == wanted, || {
            format!("{frequency:#x}: a bit has {found} cycles")
        })?;
    }
    for (frequency, wanted) in [(M16.0, 102), (M32.0, 50)] {
        let found = bit(&mut Port::less(wrong), frequency)?;
        held(found == wanted, || {
            format!("{frequency:#x}: a bit has {found} cycles in the first three")
        })?;
    }
    Ok(())
}

/// The choice is that a speed counts from the next half of a bit on, and a mode at once.
fn change(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.begins(&[0x80], &[], 0)?;
    port.block.advance(HEAD + 3);
    port.writes(FREQUENCY, 0x2000_0000)?;
    let clock = edges(&port.trace(60), 0);
    held(clock == [5, 21, 37, 53], || {
        format!("SCK changes after {clock:?}")
    })?;
    port.writes(CONFIG, CPOL)?;
    let sck = port.block.outputs()[0];
    held(sck == Some((0, true)), || {
        format!("SCK rests high now, but it is {sck:?}")
    })
}

/// The choice is that there is none.
fn gap(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.begins(&[1, 2, 3], &[], 0)?;
    let clock = edges(&port.trace(HEAD + 3 * BYTE + 10), 0);
    let wanted: Vec<u64> = (1..=48).map(|n| HEAD + n * BIT / 2).collect();
    held(clock == wanted, || format!("SCK changes at {clock:?}"))
}

/// The choice is 0.
fn mosi_rest(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for _ in 0..2 {
        port.begins(&[0xFF], &[], 0)?;
        let trace = port.trace(HEAD + BYTE + 10);
        let changes = edges(&trace, 1);
        held(changes == [HEAD, HEAD + BYTE], || {
            format!("MOSI changes at {changes:?}")
        })?;
    }
    Ok(())
}

fn orc(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(ORC, 0xA7)?;
    port.begins(&[0x12], &[1, 2, 3], 3)?;
    port.block.advance(HEAD + 3 * BYTE + TAIL);
    port.heard(&[0x12, 0xA7, 0xA7], "the rest is the byte of ORC")?;
    port.stored(&[1, 2, 3], "all of it comes in")
}

fn surplus(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.begins(&[1, 2, 3], &[4, 5, 6], 1)?;
    port.block.advance(HEAD + 3 * BYTE + TAIL);
    port.heard(&[1, 2, 3], "all of it goes out")?;
    port.stored(&[4], "one byte was wanted")?;
    port.reads(RXD_AMOUNT, 1, "one byte was wanted")
}

fn endtx(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.begins(&[1, 2], &[], 4)?;
    port.has(&[STARTED], "it begins")?;
    port.block.advance(HEAD + 2 * BYTE - BIT);
    port.has(&[], "the last bit is to come")?;
    port.block.advance(2 * BIT);
    port.has(&[ENDTX], "two bytes have gone out")?;
    port.block.advance(2 * BYTE);
    port.has(&[ENDRX, END], "once")
}

fn endrx(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.begins(&[1, 2, 3, 4], &[9, 9, 9, 9], 2)?;
    port.has(&[STARTED], "it begins")?;
    port.block.advance(HEAD + 2 * BYTE - BIT);
    port.has(&[], "the last bit is to come")?;
    port.block.advance(2 * BIT);
    port.has(&[ENDRX], "two bytes have come in")?;
    port.block.advance(2 * BYTE);
    port.has(&[ENDTX, END], "once")
}

/// The choice is the end of the last bit.
fn end_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.begins(&[1], &[1], 1)?;
    port.block.advance(HEAD + BYTE - 1);
    port.has(&[STARTED], "a cycle before the end")?;
    port.block.advance(1);
    port.has(&[ENDTX, ENDRX], "the end")
}

fn end(wrong: Option<Wrong>) -> Result<(), String> {
    for (sent, wanted) in [(1, 3), (3, 1), (2, 2)] {
        let mut port = Port::started(wrong);
        port.begins(&[7; 3][..sent], &[1, 2, 3], wanted)?;
        let first = sent.min(wanted) as u64;
        port.block.advance(HEAD + first * BYTE + 1);
        let kept = port.block.master.signals.kept();
        held(kept >> END & 1 == 0, || {
            "END has happened with the first one".to_owned()
        })?;
        port.block.advance((3 - first) * BYTE + TAIL);
        port.has(&[STARTED, ENDTX, ENDRX, END], "both are over")?;
        port.rests("the transaction is over")?;
    }
    Ok(())
}

fn amount(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.begins(&[1, 2, 3, 4], &[5, 6], 2)?;
    port.block.advance(HEAD + 4 * BYTE + TAIL);
    port.reads(TXD_AMOUNT, 4, "all have gone out")?;
    port.reads(RXD_AMOUNT, 2, "all have come in")?;
    port.begins(&[1, 2, 3, 4], &[5, 6, 7, 8], 3)?;
    port.block.advance(TAIL + HEAD + BYTE + 5);
    port.runs(STOP)?;
    port.block.advance(BYTE);
    port.reads(TXD_AMOUNT, 2, "it was stopped in the second byte")?;
    port.reads(RXD_AMOUNT, 2, "it was stopped in the second byte")
}

/// The choice is the number of the last transaction, until the buffer is done.
fn amount_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.begins(&[1, 2, 3], &[], 3)?;
    port.block.advance(HEAD + 3 * BYTE + 2 * TAIL);
    port.begins(&[1, 2], &[], 1)?;
    port.block.advance(HEAD + BIT);
    port.reads(TXD_AMOUNT, 3, "the first byte is on its way")?;
    port.reads(RXD_AMOUNT, 3, "the first byte is on its way")?;
    port.block.advance(BYTE);
    port.reads(TXD_AMOUNT, 3, "one is still to come")?;
    port.reads(RXD_AMOUNT, 1, "its buffer is full")
}

/// The choice is that it is done when the first bit would begin.
fn empty(wrong: Option<Wrong>) -> Result<(), String> {
    for (bytes, count, events) in [
        (&[1_u8][..], 0, &[ENDRX][..]),
        (&[], 1, &[ENDTX]),
        (&[], 0, &[ENDTX, ENDRX]),
    ] {
        let mut port = Port::started(wrong);
        port.begins(bytes, &[], count)?;
        port.block.advance(HEAD - 1);
        port.has(&[STARTED], "before the first bit")?;
        port.block.advance(1);
        port.has(events, "the first bit")?;
        port.reads(
            if count == 0 { RXD_AMOUNT } else { TXD_AMOUNT },
            0,
            "it was empty",
        )?;
    }
    let mut port = Port::started(wrong);
    port.begins(&[], &[], 0)?;
    port.block.advance(HEAD + TAIL);
    port.has(&[STARTED, ENDTX, ENDRX, END], "nothing was to be done")?;
    port.heard(&[], "no bit")
}

fn stop(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.begins(&[0x11, 0x22, 0x33, 0x44], &[0x55, 0x66, 0x77, 0x88], 4)?;
    port.has(&[STARTED], "it begins")?;
    port.block.advance(HEAD + BYTE + 5);
    port.runs(STOP)?;
    port.block.advance(BYTE - 6);
    port.has(&[], "the second byte is on its way")?;
    port.block.advance(1 + TAIL);
    let kept = port.block.master.signals.kept();
    held(kept >> STOPPED & 1 == 1, || {
        format!("it has not stopped: {kept:#x}")
    })?;
    port.heard(&[0x11, 0x22], "the second byte goes out as a whole")?;
    let found = &port.block.memory.bytes[IN..IN + 3];
    held(found == [0x55, 0x66, BEFORE], || {
        format!("{found:x?} came in")
    })?;
    let before = port.block.outputs();
    port.block.advance(1000);
    held(port.block.outputs() == before, || "it goes on".to_owned())
}

fn stop_ends(wrong: Option<Wrong>) -> Result<(), String> {
    for (sent, wanted, before) in [(4, 4, &[][..]), (4, 1, &[ENDRX]), (1, 4, &[ENDTX])] {
        let mut port = Port::started(wrong);
        port.begins(&[1, 2, 3, 4][..sent], &[], wanted)?;
        port.has(&[STARTED], "it begins")?;
        port.block.advance(HEAD + BYTE + 5);
        port.has(before, "a buffer of one byte is done")?;
        port.runs(STOP)?;
        port.block.advance(BYTE + TAIL);
        let kept = port.block.master.signals.kept();
        for event in [ENDTX, ENDRX]
            .iter()
            .filter(|event| !before.contains(event))
        {
            held(kept >> event & 1 == 1, || {
                format!("event {event} is missing: {kept:#x}")
            })?;
        }
    }
    Ok(())
}

/// The specification suggests it: both of the events before it have happened.
fn stop_end(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.begins(&[1, 2, 3], &[], 3)?;
    port.block.advance(HEAD + 5);
    port.runs(STOP)?;
    port.block.advance(BYTE + TAIL);
    port.has(&[STARTED, ENDTX, ENDRX, END, STOPPED], "it has stopped")
}

/// The choice is that it happens at once.
fn stop_idle(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(STOP)?;
    port.has(&[STOPPED], "nothing went on")?;
    port.begins(&[0x42], &[], 0)?;
    port.block.advance(HEAD + BYTE + TAIL);
    port.has(&[STARTED, ENDRX, ENDTX, END], "the next one is not stopped")?;
    port.heard(&[0x42], "the next one is not stopped")
}

/// The choice is that a `STOP` takes back a start that waits, and that one after it begins later.
fn stop_start(wrong: Option<Wrong>) -> Result<(), String> {
    for (tasks, follows) in [([START, STOP], false), ([STOP, START], true)] {
        let mut port = Port::started(wrong);
        port.begins(&[1, 2, 3], &[], 0)?;
        port.block.advance(HEAD + 5);
        port.has(&[STARTED, ENDRX], "it goes on")?;
        for task in tasks {
            port.runs(task)?;
        }
        port.block.advance(BYTE + 3 * TAIL);
        let kept = port.block.master.signals.kept();
        held(kept >> STOPPED & 1 == 1, || {
            format!("{tasks:?}: it has not stopped")
        })?;
        let has_begun = kept >> STARTED & 1 == 1;
        held(has_begun == follows, || {
            format!("{tasks:?}: another one has begun: {has_begun}")
        })?;
    }
    Ok(())
}

/// The choice is that it begins nothing.
fn stop_shortcut(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(SHORTS, AGAIN)?;
    port.begins(&[1], &[], 0)?;
    port.block.advance(HEAD + BYTE + 2 * TAIL);
    port.has(&[STARTED, ENDTX, ENDRX, END], "the next one follows")?;
    let is_working = port.block.master.is_working();
    held(is_working, || "no other one has begun".to_owned())?;
    port.block.advance(HEAD + 5);
    port.runs(STOP)?;
    port.block.advance(BYTE + TAIL);
    port.has(&[ENDTX, ENDRX, END, STOPPED], "it has stopped")?;
    port.rests("no other one follows")
}

/// The choice is that it begins the next one, after this one.
fn start_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.begins(&[0x12], &[], 0)?;
    port.block.advance(HEAD + 5);
    port.has(&[STARTED, ENDRX], "the first one")?;
    port.runs(START)?;
    port.runs(START)?;
    port.has(&[], "not yet")?;
    port.block.advance(BYTE + 2 * TAIL);
    port.has(&[ENDTX, END, STARTED], "the second follows")?;
    port.block.advance(HEAD + BYTE + TAIL);
    port.has(&[ENDTX, ENDRX, END], "the second is over")?;
    port.heard(&[0x12, 0x12], "both")?;
    port.rests("two starts were like one")
}

fn suspend(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.begins(&[0x81, 0x82, 0x83], &[], 3)?;
    port.block.advance(HEAD + 5);
    port.runs(SUSPEND)?;
    port.block.advance(BYTE - 5);
    port.has(&[STARTED], "the byte has gone out")?;
    port.lines([0, 0, 0, 1], "it is suspended")?;
    port.rests("it is suspended")?;
    port.heard(&[0x81], "the byte on its way goes on")
}

fn resume(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.begins(&[0x81, 0x82, 0x83], &[4, 5, 6], 3)?;
    port.block.advance(HEAD + 5);
    port.runs(SUSPEND)?;
    port.block.advance(2 * BYTE);
    port.heard(&[0x81], "it is suspended")?;
    port.runs(RESUME)?;
    port.block.advance(1 + 2 * BYTE + TAIL);
    port.has(&[STARTED, ENDTX, ENDRX, END], "all is done")?;
    port.heard(&[0x81, 0x82, 0x83], "it goes on with the next byte")?;
    port.stored(&[4, 5, 6], "it goes on with the next byte")
}

/// The choice is that it takes back a `SUSPEND` that has had no effect yet.
fn resume_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(RESUME)?;
    port.rests("nothing went on")?;
    port.begins(&[0x81, 0x82], &[], 0)?;
    port.block.advance(HEAD + 5);
    port.runs(SUSPEND)?;
    port.runs(RESUME)?;
    port.block.advance(2 * BYTE - 5 + TAIL);
    port.has(&[STARTED, ENDTX, ENDRX, END], "it was not held back")
}

/// The choice is that it does nothing.
fn suspend_last(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.begins(&[1, 2], &[], 2)?;
    port.block.advance(HEAD + BYTE + 5);
    port.runs(SUSPEND)?;
    port.block.advance(BYTE - 5 + TAIL);
    port.has(&[STARTED, ENDTX, ENDRX, END], "it was the last byte")?;
    port.begins(&[1, 2], &[], 2)?;
    port.block.advance(TAIL + HEAD + 2 * BYTE + TAIL);
    port.has(
        &[STARTED, ENDTX, ENDRX, END],
        "the next one is not held back",
    )
}

/// The choice is that it does nothing.
fn suspend_idle(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(SUSPEND)?;
    port.rests("nothing goes on")?;
    port.begins(&[1, 2], &[], 2)?;
    port.block.advance(HEAD + 2 * BYTE + TAIL);
    port.has(
        &[STARTED, ENDTX, ENDRX, END],
        "the next one is not held back",
    )
}

/// The choice is that it ends the transaction.
fn stop_suspended(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.begins(&[1, 2, 3], &[], 3)?;
    port.block.advance(HEAD + 5);
    port.runs(SUSPEND)?;
    port.block.advance(2 * BYTE);
    port.runs(STOP)?;
    port.block.advance(1 + TAIL);
    port.has(&[STARTED, ENDTX, ENDRX, END, STOPPED], "it has ended")?;
    port.reads(TXD_AMOUNT, 1, "after one byte")
}

fn sample(wrong: Option<Wrong>) -> Result<(), String> {
    let read = first_read(|| {
        let mut port = Port::less(wrong);
        port.writes(PSEL + 12, u32::MAX)?;
        port.writes(RXDELAY, 3)?;
        Ok(port)
    })?;
    let edge = HEAD + BIT / 2;
    held(read == edge, || {
        format!("MISO is read at {read}, and the edge is at {edge}")
    })
}

fn rxdelay(wrong: Option<Wrong>) -> Result<(), String> {
    for delay in 0..8 {
        let read = first_read(|| {
            let mut port = Port::started(wrong);
            port.writes(RXDELAY, delay)?;
            Ok(port)
        })?;
        let wanted = HEAD + BIT / 2 + u64::from(delay);
        held(read == wanted, || {
            format!("with {delay} MISO is read at {read}, not at {wanted}")
        })?;
    }
    Ok(())
}

fn csn(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.lines([0, 0, 1, 1], "nothing goes on")?;
    port.begins(&[1, 2], &[], 0)?;
    port.lines([0, 0, 0, 1], "it has started")?;
    let trace = port.trace(HEAD + 2 * BYTE + 10);
    let changes = edges(&trace, 2);
    held(changes.len() == 1 && changes[0] >= HEAD + 2 * BYTE, || {
        format!("CSN changes at {changes:?}")
    })
}

fn csn_end(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CSNDUR, 20)?;
    port.begins(&[1], &[], 1)?;
    port.has(&[STARTED], "it begins")?;
    port.block.advance(HEAD + BYTE);
    port.has(&[ENDTX, ENDRX], "the last bit")?;
    for _ in 0..100 {
        let is_active = port.block.outputs()[2] == Some((3, false));
        let has_ended = port.block.master.signals.kept() >> END & 1 == 1;
        held(is_active != has_ended, || {
            format!("CSN is active: {is_active}, and END has happened: {has_ended}")
        })?;
        port.block.advance(1);
    }
    port.has(&[END], "the end")
}

fn csnpol(wrong: Option<Wrong>) -> Result<(), String> {
    for (data, rest) in [(0, 1), (1, 0)] {
        let mut port = Port::started(wrong);
        port.writes(CSNPOL, data)?;
        port.lines([0, 0, rest, 1], "at rest")?;
        port.begins(&[1], &[], 0)?;
        port.lines([0, 0, 1 - rest, 1], "active")?;
        port.block.advance(HEAD + BYTE + TAIL);
        port.lines([0, 0, rest, 1], "at rest again")?;
    }
    Ok(())
}

/// The edges of CSN and of SCK for two transactions of a byte, one right behind the other.
fn around(wrong: Option<Wrong>, gap: u32) -> Result<(Vec<u64>, Vec<u64>), String> {
    let mut port = Port::started(wrong);
    port.writes(CSNDUR, gap)?;
    port.writes(CONFIG, CPHA)?;
    port.begins(&[1], &[], 0)?;
    port.runs(START)?;
    let trace = port.trace(5 * u64::from(gap) + 2 * (HEAD + BYTE) + 20);
    let (csn, sck) = (edges(&trace, 2), edges(&trace, 0));
    held(csn.len() == 3 && sck.len() == 32, || {
        format!("CSN has {csn:?}, SCK {sck:?}")
    })?;
    Ok((csn, sck))
}

fn csndur(wrong: Option<Wrong>) -> Result<(), String> {
    for gap in [2, 64, 100, 255] {
        let (csn, sck) = around(wrong, gap)?;
        let times = [
            sck[0],
            csn[0] - sck[15],
            csn[1] - csn[0],
            sck[16] - csn[1],
            csn[2] - sck[31],
        ];
        held(times.iter().all(|time| *time >= gap.into()), || {
            format!("the times are {times:?}, and the least is {gap}")
        })?;
    }
    Ok(())
}

/// The choice is that both times are the shortest ones.
fn csndur_exact(wrong: Option<Wrong>) -> Result<(), String> {
    for gap in [1, 2, 9, 100] {
        let (csn, sck) = around(wrong, gap)?;
        // The last bit lasts as long after its edge as before it.
        let stays = csn[0] - sck[15] - BIT / 2;
        let rests = csn[1] - csn[0];
        held([stays, rests] == [gap.into(); 2], || {
            format!("CSN stays for {stays} cycles and rests for {rests}, not {gap}")
        })?;
    }
    Ok(())
}

fn dcx(wrong: Option<Wrong>) -> Result<(), String> {
    for commands in 0..=4 {
        let mut port = Port::started(wrong);
        port.writes(DCXCNT, commands)?;
        port.begins(&[1, 2, 3], &[], 0)?;
        let trace = port.trace(HEAD + 3 * BYTE);
        for byte in 0..3 {
            let first = (HEAD + byte * BYTE) as usize;
            let is_data = byte >= commands.into();
            let is_right = trace[first..first + BYTE as usize]
                .iter()
                .all(|lines| lines[3] == is_data);
            held(is_right, || format!("byte {byte} of {commands} commands"))?;
        }
    }
    Ok(())
}

fn dcx_all(wrong: Option<Wrong>) -> Result<(), String> {
    for (count, wanted) in [(15, 20), (14, 14)] {
        let mut port = Port::started(wrong);
        port.writes(DCXCNT, count)?;
        port.begins(&[7; 20], &[], 0)?;
        let trace = port.trace(HEAD + 20 * BYTE);
        let low = trace.iter().filter(|lines| !lines[3]).count() as u64;
        held(low == wanted * BYTE, || {
            format!("with {count} DCX is 0 for {low} cycles, not for {wanted} bytes")
        })?;
    }
    Ok(())
}

/// The choice is 1.
fn dcx_rest(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(DCXCNT, 15)?;
    port.begins(&[1], &[], 0)?;
    let trace = port.trace(HEAD + BYTE + 20);
    let changes = edges(&trace, 3);
    held(trace[0][3] && changes == [HEAD, HEAD + BYTE], || {
        format!("DCX changes at {changes:?}")
    })
}

/// The choice is that it counts for the next byte.
fn command_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.begins(&[1, 2, 3], &[], 0)?;
    port.block.advance(HEAD + 5);
    port.writes(DCXCNT, 2)?;
    let trace = port.trace(3 * BYTE);
    let changes = edges(&trace, 3);
    held(changes == [BYTE - 5, 2 * BYTE - 5], || {
        format!("DCX changes after {changes:?}")
    })
}

/// The choice is that it never is, and that the register keeps what a program writes.
fn stall(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for data in [0, 1, 2, 3, 0] {
        port.writes(STALLSTAT, data)?;
        port.begins(&[1, 2], &[], 2)?;
        port.block.advance(HEAD + 2 * BYTE + 2 * TAIL);
        port.reads(STALLSTAT, data, "after a transaction")?;
    }
    Ok(())
}

/// The specification suggests it: the items are "located one after the other".
fn list(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(TXD_LIST, 1)?;
    port.writes(RXD_LIST, 1)?;
    port.begins(&[1, 2, 3, 4, 5, 6], &[7, 8, 9], 1)?;
    port.writes(TXD_MAXCNT, 2)?;
    port.block.advance(HEAD + 6 * BYTE + 2 * TAIL);
    port.stored(&[7], "the first item")?;
    port.writes(TXD_PTR, RAM)?;
    for (heard, stored) in [([1, 2], &[7, 10][..]), ([3, 4], &[7, 10, 11])] {
        port.meets(&stored[stored.len() - 1..]);
        port.runs(START)?;
        port.block.advance(HEAD + 2 * BYTE + 2 * TAIL);
        port.heard(&heard, "the next item")?;
        port.stored(stored, "the next item")?;
    }
    Ok(())
}

/// The choice is that it goes on with the start, by `MAXCNT`.
fn list_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(TXD_LIST, 1)?;
    port.begins(&[1, 2, 3, 4], &[], 0)?;
    port.reads(TXD_PTR, RAM + 4, "it has started")?;
    port.block.advance(HEAD + BYTE + 5);
    port.runs(STOP)?;
    port.block.advance(BYTE + TAIL);
    port.reads(TXD_AMOUNT, 2, "it was stopped")?;
    port.reads(TXD_PTR, RAM + 4, "it was stopped")
}

/// The choice is that they are like 0.
fn list_other(wrong: Option<Wrong>) -> Result<(), String> {
    for data in [0, 2, 3] {
        let mut port = Port::started(wrong);
        port.writes(TXD_LIST, data)?;
        port.writes(RXD_LIST, data)?;
        port.begins(&[1, 2], &[], 2)?;
        port.block.advance(HEAD + 2 * BYTE + TAIL);
        port.reads(TXD_PTR, RAM, "it stays")?;
        port.reads(RXD_PTR, RAM + IN as u32, "it stays")?;
    }
    Ok(())
}

/// The choice is that a byte is read when its first bit begins.
fn fetch_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.begins(&[1, 2, 3], &[], 0)?;
    port.block.advance(HEAD - 1);
    port.block.memory.bytes[..3].copy_from_slice(&[4, 5, 6]);
    port.block.advance(1);
    port.block.memory.bytes[..3].copy_from_slice(&[7, 8, 9]);
    port.block.advance(BYTE);
    port.block.memory.bytes[..3].copy_from_slice(&[10, 11, 12]);
    port.block.advance(2 * BYTE + TAIL);
    port.heard(&[4, 8, 12], "each byte as it was then")
}

/// The choice is that a byte is there when its last bit has been read.
fn store_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.begins(&[], &[0x71, 0x72], 2)?;
    let last = HEAD + BYTE - BIT / 2 + 2;
    port.block.advance(last - 1);
    port.stored(&[], "the last bit is to come")?;
    port.block.advance(1);
    port.stored(&[0x71], "the last bit has been read")?;
    port.block.advance(BYTE);
    port.stored(&[0x71, 0x72], "the second byte")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let extras = [
        (STALLSTAT, 3),
        (RXD_LIST, 1),
        (TXD_LIST, 1),
        (CONFIG, 7),
        (RXDELAY, 5),
        (CSNDUR, 9),
        (CSNPOL, 1),
        (DCXCNT, 3),
        (ORC, 0xFF),
        (INTENSET, u32::MAX),
        (SHORTS, u32::MAX),
    ];
    for (offset, data) in extras {
        port.writes(offset, data)?;
    }
    port.begins(&[1], &[], 2)?;
    port.block.advance(HEAD + BYTE + BYTE + 5);
    port.block.reset();
    let zeros = [
        STALLSTAT, ENABLE, RXD_PTR, RXD_MAXCNT, RXD_AMOUNT, RXD_LIST, TXD_PTR, TXD_MAXCNT,
        TXD_AMOUNT, TXD_LIST, CONFIG, CSNPOL, DCXCNT, ORC, INTENSET, SHORTS,
    ];
    let others = [
        (PSEL, u32::MAX),
        (PSEL + 4, u32::MAX),
        (PSEL + 8, u32::MAX),
        (PSEL + 12, u32::MAX),
        (PSELDCX, u32::MAX),
        (FREQUENCY, 0x0400_0000),
        (RXDELAY, 2),
        (CSNDUR, 2),
    ];
    for (offset, wanted) in zeros.map(|offset| (offset, 0)).into_iter().chain(others) {
        port.reads(offset, wanted, "after a reset")?;
    }
    port.has(&[], "no event is left")?;
    port.block.master.pins = PINS;
    port.writes(ENABLE, ON)?;
    port.rests("nothing goes on")
}

/// The choice is that a byte that goes there is lost, that one from there is 0, and that both are counted.
fn outside(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.prepares(&[1, 2, 3], 2)?;
    port.block.memory.bytes[254..].copy_from_slice(&[0x31, 0x32]);
    port.writes(TXD_PTR, RAM + 254)?;
    port.writes(RXD_PTR, RAM + 256)?;
    port.meets(&[0x41, 0x42, 0x43]);
    port.runs(START)?;
    port.block.advance(HEAD + 3 * BYTE + TAIL);
    port.has(&[STARTED, ENDTX, ENDRX, END], "it is not held up")?;
    port.heard(&[0x31, 0x32, 0], "nothing is there")?;
    let found = &port.block.memory.bytes[..3];
    held(found == [1, 2, 3], || {
        format!("the memory begins with {found:x?}")
    })?;
    let count = port.block.master.strays();
    held(count == 3, || format!("{count} are counted"))?;
    port.reads(TXD_AMOUNT, 3, "all are counted")?;
    port.reads(RXD_AMOUNT, 2, "all are counted")
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/nrf52833-spim-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
