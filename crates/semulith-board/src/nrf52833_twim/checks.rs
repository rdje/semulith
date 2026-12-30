//! The contract checks of the two-wire master, realized (`MCU-NRF52833.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::nrf52_bus`] has the rules that all devices of the chip share, and
//! [`wrong`] has the masters that each break one of the contract's obligations. Beside each of them is another device,
//! [`super::tests::other`], which writes down what it sees on the two lines: `S` for a START condition, `P` for a STOP
//! condition, and each byte with a `+` if it was taken or a `-` if not.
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
        id: "CHK-TWIM-MAP-POS",
        obligation: "OB-TWIM-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-TWIM-MAP-NEG",
        obligation: "OB-TWIM-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-TWIM-TASK-POS",
        obligation: "OB-TWIM-TASK",
        evidence: Evidence::Keeps(task),
    },
    ContractCheck {
        id: "CHK-TWIM-TASK-NEG",
        obligation: "OB-TWIM-TASK",
        evidence: Evidence::Refuses(task, Wrong::Bus(Fault::TasksStandStill)),
    },
    ContractCheck {
        id: "CHK-TWIM-TASK-OTHER-POS",
        obligation: "OB-TWIM-TASK-OTHER",
        evidence: Evidence::Keeps(task_other),
    },
    ContractCheck {
        id: "CHK-TWIM-TASK-OTHER-NEG",
        obligation: "OB-TWIM-TASK-OTHER",
        evidence: Evidence::Refuses(task_other, Wrong::Bus(Fault::AnyValueStarts)),
    },
    ContractCheck {
        id: "CHK-TWIM-TASK-READ-POS",
        obligation: "OB-TWIM-TASK-READ",
        evidence: Evidence::Keeps(task_read),
    },
    ContractCheck {
        id: "CHK-TWIM-TASK-READ-NEG",
        obligation: "OB-TWIM-TASK-READ",
        evidence: Evidence::Refuses(task_read, Wrong::Bus(Fault::TasksReadOne)),
    },
    ContractCheck {
        id: "CHK-TWIM-EVENT-POS",
        obligation: "OB-TWIM-EVENT",
        evidence: Evidence::Keeps(event),
    },
    ContractCheck {
        id: "CHK-TWIM-EVENT-NEG",
        obligation: "OB-TWIM-EVENT",
        evidence: Evidence::Refuses(event, Wrong::Bus(Fault::EventsFade)),
    },
    ContractCheck {
        id: "CHK-TWIM-EVENT-OTHER-POS",
        obligation: "OB-TWIM-EVENT-OTHER",
        evidence: Evidence::Keeps(event_other),
    },
    ContractCheck {
        id: "CHK-TWIM-EVENT-OTHER-NEG",
        obligation: "OB-TWIM-EVENT-OTHER",
        evidence: Evidence::Refuses(event_other, Wrong::Bus(Fault::AnyValueClears)),
    },
    ContractCheck {
        id: "CHK-TWIM-EVENT-AGAIN-POS",
        obligation: "OB-TWIM-EVENT-AGAIN",
        evidence: Evidence::Keeps(event_again),
    },
    ContractCheck {
        id: "CHK-TWIM-EVENT-AGAIN-NEG",
        obligation: "OB-TWIM-EVENT-AGAIN",
        evidence: Evidence::Refuses(event_again, Wrong::Bus(Fault::KeptEventsAreSilent)),
    },
    ContractCheck {
        id: "CHK-TWIM-INTERRUPT-POS",
        obligation: "OB-TWIM-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-TWIM-INTERRUPT-NEG",
        obligation: "OB-TWIM-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::Bus(Fault::EveryEventInterrupts)),
    },
    ContractCheck {
        id: "CHK-TWIM-INTERRUPT-END-POS",
        obligation: "OB-TWIM-INTERRUPT-END",
        evidence: Evidence::Keeps(interrupt_end),
    },
    ContractCheck {
        id: "CHK-TWIM-INTERRUPT-END-NEG",
        obligation: "OB-TWIM-INTERRUPT-END",
        evidence: Evidence::Refuses(interrupt_end, Wrong::Bus(Fault::InterruptsLinger)),
    },
    ContractCheck {
        id: "CHK-TWIM-ENABLE-POS",
        obligation: "OB-TWIM-ENABLE",
        evidence: Evidence::Keeps(enable),
    },
    ContractCheck {
        id: "CHK-TWIM-ENABLE-NEG",
        obligation: "OB-TWIM-ENABLE",
        evidence: Evidence::Refuses(enable, Wrong::Bus(Fault::SetWritesAll)),
    },
    ContractCheck {
        id: "CHK-TWIM-ENABLE-READ-POS",
        obligation: "OB-TWIM-ENABLE-READ",
        evidence: Evidence::Keeps(enable_read),
    },
    ContractCheck {
        id: "CHK-TWIM-ENABLE-READ-NEG",
        obligation: "OB-TWIM-ENABLE-READ",
        evidence: Evidence::Refuses(enable_read, Wrong::Bus(Fault::EnabledReadsZero)),
    },
    ContractCheck {
        id: "CHK-TWIM-SHORTCUT-POS",
        obligation: "OB-TWIM-SHORTCUT",
        evidence: Evidence::Keeps(shortcut),
    },
    ContractCheck {
        id: "CHK-TWIM-SHORTCUT-NEG",
        obligation: "OB-TWIM-SHORTCUT",
        evidence: Evidence::Refuses(shortcut, Wrong::Bus(Fault::ShortcutsAreOpen)),
    },
    ContractCheck {
        id: "CHK-TWIM-ACCESS-OTHER-POS",
        obligation: "OB-TWIM-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-TWIM-ACCESS-OTHER-NEG",
        obligation: "OB-TWIM-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-TWIM-RESERVED-POS",
        obligation: "OB-TWIM-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-TWIM-RESERVED-NEG",
        obligation: "OB-TWIM-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-TWIM-RESERVED-BITS-POS",
        obligation: "OB-TWIM-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-TWIM-RESERVED-BITS-NEG",
        obligation: "OB-TWIM-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-TWIM-READ-ONLY-POS",
        obligation: "OB-TWIM-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-TWIM-READ-ONLY-NEG",
        obligation: "OB-TWIM-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-TWIM-SWITCH-POS",
        obligation: "OB-TWIM-SWITCH",
        evidence: Evidence::Keeps(switch),
    },
    ContractCheck {
        id: "CHK-TWIM-SWITCH-NEG",
        obligation: "OB-TWIM-SWITCH",
        evidence: Evidence::Refuses(switch, Wrong::PinsAreAlwaysUsed),
    },
    ContractCheck {
        id: "CHK-TWIM-SWITCH-OTHER-POS",
        obligation: "OB-TWIM-SWITCH-OTHER",
        evidence: Evidence::Keeps(switch_other),
    },
    ContractCheck {
        id: "CHK-TWIM-SWITCH-OTHER-NEG",
        obligation: "OB-TWIM-SWITCH-OTHER",
        evidence: Evidence::Refuses(switch_other, Wrong::AnyValueEnables),
    },
    ContractCheck {
        id: "CHK-TWIM-SWITCH-TASKS-POS",
        obligation: "OB-TWIM-SWITCH-TASKS",
        evidence: Evidence::Keeps(switch_tasks),
    },
    ContractCheck {
        id: "CHK-TWIM-SWITCH-TASKS-NEG",
        obligation: "OB-TWIM-SWITCH-TASKS",
        evidence: Evidence::Refuses(switch_tasks, Wrong::TasksWorkAnyway),
    },
    ContractCheck {
        id: "CHK-TWIM-SWITCH-BUSY-POS",
        obligation: "OB-TWIM-SWITCH-BUSY",
        evidence: Evidence::Keeps(switch_busy),
    },
    ContractCheck {
        id: "CHK-TWIM-SWITCH-BUSY-NEG",
        obligation: "OB-TWIM-SWITCH-BUSY",
        evidence: Evidence::Refuses(switch_busy, Wrong::TheTransferOutlivesTheSwitch),
    },
    ContractCheck {
        id: "CHK-TWIM-PINS-POS",
        obligation: "OB-TWIM-PINS",
        evidence: Evidence::Keeps(pins),
    },
    ContractCheck {
        id: "CHK-TWIM-PINS-NEG",
        obligation: "OB-TWIM-PINS",
        evidence: Evidence::Refuses(pins, Wrong::OnePortOfPins),
    },
    ContractCheck {
        id: "CHK-TWIM-PINS-WHEN-POS",
        obligation: "OB-TWIM-PINS-WHEN",
        evidence: Evidence::Keeps(pins_when),
    },
    ContractCheck {
        id: "CHK-TWIM-PINS-WHEN-NEG",
        obligation: "OB-TWIM-PINS-WHEN",
        evidence: Evidence::Refuses(pins_when, Wrong::PinsStayWhileItIsOn),
    },
    ContractCheck {
        id: "CHK-TWIM-PINS-NONE-POS",
        obligation: "OB-TWIM-PINS-NONE",
        evidence: Evidence::Keeps(pins_none),
    },
    ContractCheck {
        id: "CHK-TWIM-PINS-NONE-NEG",
        obligation: "OB-TWIM-PINS-NONE",
        evidence: Evidence::Refuses(pins_none, Wrong::NothingIsZero),
    },
    ContractCheck {
        id: "CHK-TWIM-FRAME-POS",
        obligation: "OB-TWIM-FRAME",
        evidence: Evidence::Keeps(frame),
    },
    ContractCheck {
        id: "CHK-TWIM-FRAME-NEG",
        obligation: "OB-TWIM-FRAME",
        evidence: Evidence::Refuses(frame, Wrong::LowestBitFirst),
    },
    ContractCheck {
        id: "CHK-TWIM-ADDRESS-POS",
        obligation: "OB-TWIM-ADDRESS",
        evidence: Evidence::Keeps(address),
    },
    ContractCheck {
        id: "CHK-TWIM-ADDRESS-NEG",
        obligation: "OB-TWIM-ADDRESS",
        evidence: Evidence::Refuses(address, Wrong::DirectionInverted),
    },
    ContractCheck {
        id: "CHK-TWIM-ADDRESS-WHEN-POS",
        obligation: "OB-TWIM-ADDRESS-WHEN",
        evidence: Evidence::Keeps(address_when),
    },
    ContractCheck {
        id: "CHK-TWIM-ADDRESS-WHEN-NEG",
        obligation: "OB-TWIM-ADDRESS-WHEN",
        evidence: Evidence::Refuses(address_when, Wrong::NewAddressAtOnce),
    },
    ContractCheck {
        id: "CHK-TWIM-BIT-POS",
        obligation: "OB-TWIM-BIT",
        evidence: Evidence::Keeps(bit),
    },
    ContractCheck {
        id: "CHK-TWIM-BIT-NEG",
        obligation: "OB-TWIM-BIT",
        evidence: Evidence::Refuses(bit, Wrong::RoundsTheBit),
    },
    ContractCheck {
        id: "CHK-TWIM-BIT-OTHER-POS",
        obligation: "OB-TWIM-BIT-OTHER",
        evidence: Evidence::Keeps(bit_other),
    },
    ContractCheck {
        id: "CHK-TWIM-BIT-OTHER-NEG",
        obligation: "OB-TWIM-BIT-OTHER",
        evidence: Evidence::Refuses(bit_other, Wrong::TakesTheTableOnly),
    },
    ContractCheck {
        id: "CHK-TWIM-CLOCK-POS",
        obligation: "OB-TWIM-CLOCK",
        evidence: Evidence::Keeps(clock),
    },
    ContractCheck {
        id: "CHK-TWIM-CLOCK-NEG",
        obligation: "OB-TWIM-CLOCK",
        evidence: Evidence::Refuses(clock, Wrong::LongZeros),
    },
    ContractCheck {
        id: "CHK-TWIM-CHANGE-POS",
        obligation: "OB-TWIM-CHANGE",
        evidence: Evidence::Keeps(change),
    },
    ContractCheck {
        id: "CHK-TWIM-CHANGE-NEG",
        obligation: "OB-TWIM-CHANGE",
        evidence: Evidence::Refuses(change, Wrong::SpeedStaysToTheStop),
    },
    ContractCheck {
        id: "CHK-TWIM-TIMING-POS",
        obligation: "OB-TWIM-TIMING",
        evidence: Evidence::Keeps(timing),
    },
    ContractCheck {
        id: "CHK-TWIM-TIMING-NEG",
        obligation: "OB-TWIM-TIMING",
        evidence: Evidence::Refuses(timing, Wrong::DataChangesWithTheClock),
    },
    ContractCheck {
        id: "CHK-TWIM-TIMING-EXACT-POS",
        obligation: "OB-TWIM-TIMING-EXACT",
        evidence: Evidence::Keeps(timing_exact),
    },
    ContractCheck {
        id: "CHK-TWIM-TIMING-EXACT-NEG",
        obligation: "OB-TWIM-TIMING-EXACT",
        evidence: Evidence::Refuses(timing_exact, Wrong::FreeForABit),
    },
    ContractCheck {
        id: "CHK-TWIM-START-TIME-POS",
        obligation: "OB-TWIM-START-TIME",
        evidence: Evidence::Keeps(start_time),
    },
    ContractCheck {
        id: "CHK-TWIM-START-TIME-NEG",
        obligation: "OB-TWIM-START-TIME",
        evidence: Evidence::Refuses(start_time, Wrong::StartsAtOnce),
    },
    ContractCheck {
        id: "CHK-TWIM-WRITE-POS",
        obligation: "OB-TWIM-WRITE",
        evidence: Evidence::Keeps(write),
    },
    ContractCheck {
        id: "CHK-TWIM-WRITE-NEG",
        obligation: "OB-TWIM-WRITE",
        evidence: Evidence::Refuses(write, Wrong::SkipsTheFirstByte),
    },
    ContractCheck {
        id: "CHK-TWIM-READ-POS",
        obligation: "OB-TWIM-READ",
        evidence: Evidence::Keeps(read),
    },
    ContractCheck {
        id: "CHK-TWIM-READ-NEG",
        obligation: "OB-TWIM-READ",
        evidence: Evidence::Refuses(read, Wrong::TakesTheLastByte),
    },
    ContractCheck {
        id: "CHK-TWIM-STARTED-POS",
        obligation: "OB-TWIM-STARTED",
        evidence: Evidence::Keeps(started),
    },
    ContractCheck {
        id: "CHK-TWIM-STARTED-NEG",
        obligation: "OB-TWIM-STARTED",
        evidence: Evidence::Refuses(started, Wrong::NoNewBufferMeanwhile),
    },
    ContractCheck {
        id: "CHK-TWIM-STARTED-WHEN-POS",
        obligation: "OB-TWIM-STARTED-WHEN",
        evidence: Evidence::Keeps(started_when),
    },
    ContractCheck {
        id: "CHK-TWIM-STARTED-WHEN-NEG",
        obligation: "OB-TWIM-STARTED-WHEN",
        evidence: Evidence::Refuses(started_when, Wrong::StartedWithTheTask),
    },
    ContractCheck {
        id: "CHK-TWIM-LAST-TX-POS",
        obligation: "OB-TWIM-LAST-TX",
        evidence: Evidence::Keeps(last_tx),
    },
    ContractCheck {
        id: "CHK-TWIM-LAST-TX-NEG",
        obligation: "OB-TWIM-LAST-TX",
        evidence: Evidence::Refuses(last_tx, Wrong::LastTxAtItsEnd),
    },
    ContractCheck {
        id: "CHK-TWIM-LAST-RX-POS",
        obligation: "OB-TWIM-LAST-RX",
        evidence: Evidence::Keeps(last_rx),
    },
    ContractCheck {
        id: "CHK-TWIM-LAST-RX-NEG",
        obligation: "OB-TWIM-LAST-RX",
        evidence: Evidence::Refuses(last_rx, Wrong::LastRxAtItsEnd),
    },
    ContractCheck {
        id: "CHK-TWIM-NO-STOP-POS",
        obligation: "OB-TWIM-NO-STOP",
        evidence: Evidence::Keeps(no_stop),
    },
    ContractCheck {
        id: "CHK-TWIM-NO-STOP-NEG",
        obligation: "OB-TWIM-NO-STOP",
        evidence: Evidence::Refuses(no_stop, Wrong::StopsByItself),
    },
    ContractCheck {
        id: "CHK-TWIM-WAIT-POS",
        obligation: "OB-TWIM-WAIT",
        evidence: Evidence::Keeps(wait),
    },
    ContractCheck {
        id: "CHK-TWIM-WAIT-NEG",
        obligation: "OB-TWIM-WAIT",
        evidence: Evidence::Refuses(wait, Wrong::WaitingLetsTheClockGo),
    },
    ContractCheck {
        id: "CHK-TWIM-STOP-POS",
        obligation: "OB-TWIM-STOP",
        evidence: Evidence::Keeps(stop),
    },
    ContractCheck {
        id: "CHK-TWIM-STOP-NEG",
        obligation: "OB-TWIM-STOP",
        evidence: Evidence::Refuses(stop, Wrong::StoppedTooEarly),
    },
    ContractCheck {
        id: "CHK-TWIM-STOP-READ-POS",
        obligation: "OB-TWIM-STOP-READ",
        evidence: Evidence::Keeps(stop_read),
    },
    ContractCheck {
        id: "CHK-TWIM-STOP-READ-NEG",
        obligation: "OB-TWIM-STOP-READ",
        evidence: Evidence::Refuses(stop_read, Wrong::StopWaitsForTheBuffer),
    },
    ContractCheck {
        id: "CHK-TWIM-STOP-LATE-POS",
        obligation: "OB-TWIM-STOP-LATE",
        evidence: Evidence::Keeps(stop_late),
    },
    ContractCheck {
        id: "CHK-TWIM-STOP-LATE-NEG",
        obligation: "OB-TWIM-STOP-LATE",
        evidence: Evidence::Refuses(stop_late, Wrong::StopsWithoutANack),
    },
    ContractCheck {
        id: "CHK-TWIM-STOP-EARLY-POS",
        obligation: "OB-TWIM-STOP-EARLY",
        evidence: Evidence::Keeps(stop_early),
    },
    ContractCheck {
        id: "CHK-TWIM-STOP-EARLY-NEG",
        obligation: "OB-TWIM-STOP-EARLY",
        evidence: Evidence::Refuses(stop_early, Wrong::StopCancelsTheStart),
    },
    ContractCheck {
        id: "CHK-TWIM-STOP-IDLE-POS",
        obligation: "OB-TWIM-STOP-IDLE",
        evidence: Evidence::Keeps(stop_idle),
    },
    ContractCheck {
        id: "CHK-TWIM-STOP-IDLE-NEG",
        obligation: "OB-TWIM-STOP-IDLE",
        evidence: Evidence::Refuses(stop_idle, Wrong::IdleStopsAreSilent),
    },
    ContractCheck {
        id: "CHK-TWIM-START-AGAIN-POS",
        obligation: "OB-TWIM-START-AGAIN",
        evidence: Evidence::Keeps(start_again),
    },
    ContractCheck {
        id: "CHK-TWIM-START-AGAIN-NEG",
        obligation: "OB-TWIM-START-AGAIN",
        evidence: Evidence::Refuses(start_again, Wrong::TheFirstStartCounts),
    },
    ContractCheck {
        id: "CHK-TWIM-RESTART-POS",
        obligation: "OB-TWIM-RESTART",
        evidence: Evidence::Keeps(restart),
    },
    ContractCheck {
        id: "CHK-TWIM-RESTART-NEG",
        obligation: "OB-TWIM-RESTART",
        evidence: Evidence::Refuses(restart, Wrong::StopsInBetween),
    },
    ContractCheck {
        id: "CHK-TWIM-START-STOP-POS",
        obligation: "OB-TWIM-START-STOP",
        evidence: Evidence::Keeps(start_stop),
    },
    ContractCheck {
        id: "CHK-TWIM-START-STOP-NEG",
        obligation: "OB-TWIM-START-STOP",
        evidence: Evidence::Refuses(start_stop, Wrong::StopForgetsTheStart),
    },
    ContractCheck {
        id: "CHK-TWIM-SUSPEND-POS",
        obligation: "OB-TWIM-SUSPEND",
        evidence: Evidence::Keeps(suspend),
    },
    ContractCheck {
        id: "CHK-TWIM-SUSPEND-NEG",
        obligation: "OB-TWIM-SUSPEND",
        evidence: Evidence::Refuses(suspend, Wrong::SuspendedTooEarly),
    },
    ContractCheck {
        id: "CHK-TWIM-SUSPEND-IDLE-POS",
        obligation: "OB-TWIM-SUSPEND-IDLE",
        evidence: Evidence::Keeps(suspend_idle),
    },
    ContractCheck {
        id: "CHK-TWIM-SUSPEND-IDLE-NEG",
        obligation: "OB-TWIM-SUSPEND-IDLE",
        evidence: Evidence::Refuses(suspend_idle, Wrong::IdleSuspendsHappen),
    },
    ContractCheck {
        id: "CHK-TWIM-SUSPEND-WAIT-POS",
        obligation: "OB-TWIM-SUSPEND-WAIT",
        evidence: Evidence::Keeps(suspend_wait),
    },
    ContractCheck {
        id: "CHK-TWIM-SUSPEND-WAIT-NEG",
        obligation: "OB-TWIM-SUSPEND-WAIT",
        evidence: Evidence::Refuses(suspend_wait, Wrong::WaitingIsNoTransfer),
    },
    ContractCheck {
        id: "CHK-TWIM-STOP-SUSPENDED-POS",
        obligation: "OB-TWIM-STOP-SUSPENDED",
        evidence: Evidence::Keeps(stop_suspended),
    },
    ContractCheck {
        id: "CHK-TWIM-STOP-SUSPENDED-NEG",
        obligation: "OB-TWIM-STOP-SUSPENDED",
        evidence: Evidence::Refuses(stop_suspended, Wrong::SuspendedOnesStop),
    },
    ContractCheck {
        id: "CHK-TWIM-SUSPEND-START-POS",
        obligation: "OB-TWIM-SUSPEND-START",
        evidence: Evidence::Keeps(suspend_start),
    },
    ContractCheck {
        id: "CHK-TWIM-SUSPEND-START-NEG",
        obligation: "OB-TWIM-SUSPEND-START",
        evidence: Evidence::Refuses(suspend_start, Wrong::StartsWhileSuspended),
    },
    ContractCheck {
        id: "CHK-TWIM-RESUME-OTHER-POS",
        obligation: "OB-TWIM-RESUME-OTHER",
        evidence: Evidence::Keeps(resume_other),
    },
    ContractCheck {
        id: "CHK-TWIM-RESUME-OTHER-NEG",
        obligation: "OB-TWIM-RESUME-OTHER",
        evidence: Evidence::Refuses(resume_other, Wrong::ResumeIsForgotten),
    },
    ContractCheck {
        id: "CHK-TWIM-STOP-SUSPEND-POS",
        obligation: "OB-TWIM-STOP-SUSPEND",
        evidence: Evidence::Keeps(stop_suspend),
    },
    ContractCheck {
        id: "CHK-TWIM-STOP-SUSPEND-NEG",
        obligation: "OB-TWIM-STOP-SUSPEND",
        evidence: Evidence::Refuses(stop_suspend, Wrong::SuspendsBeforeTheStop),
    },
    ContractCheck {
        id: "CHK-TWIM-ERROR-POS",
        obligation: "OB-TWIM-ERROR",
        evidence: Evidence::Keeps(error),
    },
    ContractCheck {
        id: "CHK-TWIM-ERROR-NEG",
        obligation: "OB-TWIM-ERROR",
        evidence: Evidence::Refuses(error, Wrong::NacksAreSilent),
    },
    ContractCheck {
        id: "CHK-TWIM-ERROR-WHICH-POS",
        obligation: "OB-TWIM-ERROR-WHICH",
        evidence: Evidence::Keeps(error_which),
    },
    ContractCheck {
        id: "CHK-TWIM-ERROR-WHICH-NEG",
        obligation: "OB-TWIM-ERROR-WHICH",
        evidence: Evidence::Refuses(error_which, Wrong::OneErrorForAll),
    },
    ContractCheck {
        id: "CHK-TWIM-ERROR-REST-POS",
        obligation: "OB-TWIM-ERROR-REST",
        evidence: Evidence::Keeps(error_rest),
    },
    ContractCheck {
        id: "CHK-TWIM-ERROR-REST-NEG",
        obligation: "OB-TWIM-ERROR-REST",
        evidence: Evidence::Refuses(error_rest, Wrong::SendsTheRest),
    },
    ContractCheck {
        id: "CHK-TWIM-ERROR-START-POS",
        obligation: "OB-TWIM-ERROR-START",
        evidence: Evidence::Keeps(error_start),
    },
    ContractCheck {
        id: "CHK-TWIM-ERROR-START-NEG",
        obligation: "OB-TWIM-ERROR-START",
        evidence: Evidence::Refuses(error_start, Wrong::ErrorsDropTheStart),
    },
    ContractCheck {
        id: "CHK-TWIM-ERRORS-CLEAR-POS",
        obligation: "OB-TWIM-ERRORS-CLEAR",
        evidence: Evidence::Keeps(errors_clear),
    },
    ContractCheck {
        id: "CHK-TWIM-ERRORS-CLEAR-NEG",
        obligation: "OB-TWIM-ERRORS-CLEAR",
        evidence: Evidence::Refuses(errors_clear, Wrong::WritesTheErrors),
    },
    ContractCheck {
        id: "CHK-TWIM-OVERRUN-POS",
        obligation: "OB-TWIM-OVERRUN",
        evidence: Evidence::Keeps(overrun),
    },
    ContractCheck {
        id: "CHK-TWIM-OVERRUN-NEG",
        obligation: "OB-TWIM-OVERRUN",
        evidence: Evidence::Refuses(overrun, Wrong::SlowMemory),
    },
    ContractCheck {
        id: "CHK-TWIM-AMOUNT-POS",
        obligation: "OB-TWIM-AMOUNT",
        evidence: Evidence::Keeps(amount),
    },
    ContractCheck {
        id: "CHK-TWIM-AMOUNT-NEG",
        obligation: "OB-TWIM-AMOUNT",
        evidence: Evidence::Refuses(amount, Wrong::TheRefusedByteIsNotCounted),
    },
    ContractCheck {
        id: "CHK-TWIM-AMOUNT-WHEN-POS",
        obligation: "OB-TWIM-AMOUNT-WHEN",
        evidence: Evidence::Keeps(amount_when),
    },
    ContractCheck {
        id: "CHK-TWIM-AMOUNT-WHEN-NEG",
        obligation: "OB-TWIM-AMOUNT-WHEN",
        evidence: Evidence::Refuses(amount_when, Wrong::AmountGrows),
    },
    ContractCheck {
        id: "CHK-TWIM-EMPTY-POS",
        obligation: "OB-TWIM-EMPTY",
        evidence: Evidence::Keeps(empty),
    },
    ContractCheck {
        id: "CHK-TWIM-EMPTY-NEG",
        obligation: "OB-TWIM-EMPTY",
        evidence: Evidence::Refuses(empty, Wrong::EmptyBuffersAreLast),
    },
    ContractCheck {
        id: "CHK-TWIM-LIST-POS",
        obligation: "OB-TWIM-LIST",
        evidence: Evidence::Keeps(list),
    },
    ContractCheck {
        id: "CHK-TWIM-LIST-NEG",
        obligation: "OB-TWIM-LIST",
        evidence: Evidence::Refuses(list, Wrong::ListsAreIgnored),
    },
    ContractCheck {
        id: "CHK-TWIM-LIST-WHEN-POS",
        obligation: "OB-TWIM-LIST-WHEN",
        evidence: Evidence::Keeps(list_when),
    },
    ContractCheck {
        id: "CHK-TWIM-LIST-WHEN-NEG",
        obligation: "OB-TWIM-LIST-WHEN",
        evidence: Evidence::Refuses(list_when, Wrong::ListsGoOnByTheAmount),
    },
    ContractCheck {
        id: "CHK-TWIM-LIST-OTHER-POS",
        obligation: "OB-TWIM-LIST-OTHER",
        evidence: Evidence::Keeps(list_other),
    },
    ContractCheck {
        id: "CHK-TWIM-LIST-OTHER-NEG",
        obligation: "OB-TWIM-LIST-OTHER",
        evidence: Evidence::Refuses(list_other, Wrong::AnyValueIsAList),
    },
    ContractCheck {
        id: "CHK-TWIM-FETCH-WHEN-POS",
        obligation: "OB-TWIM-FETCH-WHEN",
        evidence: Evidence::Keeps(fetch_when),
    },
    ContractCheck {
        id: "CHK-TWIM-FETCH-WHEN-NEG",
        obligation: "OB-TWIM-FETCH-WHEN",
        evidence: Evidence::Refuses(fetch_when, Wrong::FetchesAllAtOnce),
    },
    ContractCheck {
        id: "CHK-TWIM-STORE-WHEN-POS",
        obligation: "OB-TWIM-STORE-WHEN",
        evidence: Evidence::Keeps(store_when),
    },
    ContractCheck {
        id: "CHK-TWIM-STORE-WHEN-NEG",
        obligation: "OB-TWIM-STORE-WHEN",
        evidence: Evidence::Refuses(store_when, Wrong::StoresAfterTheAnswer),
    },
    ContractCheck {
        id: "CHK-TWIM-OUTSIDE-POS",
        obligation: "OB-TWIM-OUTSIDE",
        evidence: Evidence::Keeps(outside),
    },
    ContractCheck {
        id: "CHK-TWIM-OUTSIDE-NEG",
        obligation: "OB-TWIM-OUTSIDE",
        evidence: Evidence::Refuses(outside, Wrong::OutsideReadsOnes),
    },
    ContractCheck {
        id: "CHK-TWIM-SAMPLE-POS",
        obligation: "OB-TWIM-SAMPLE",
        evidence: Evidence::Keeps(sample),
    },
    ContractCheck {
        id: "CHK-TWIM-SAMPLE-NEG",
        obligation: "OB-TWIM-SAMPLE",
        evidence: Evidence::Refuses(sample, Wrong::ReadsAtTheRise),
    },
    ContractCheck {
        id: "CHK-TWIM-STRETCH-POS",
        obligation: "OB-TWIM-STRETCH",
        evidence: Evidence::Keeps(stretch),
    },
    ContractCheck {
        id: "CHK-TWIM-STRETCH-NEG",
        obligation: "OB-TWIM-STRETCH",
        evidence: Evidence::Refuses(stretch, Wrong::DoesNotWaitForTheClock),
    },
    ContractCheck {
        id: "CHK-TWIM-STRETCH-PULSE-POS",
        obligation: "OB-TWIM-STRETCH-PULSE",
        evidence: Evidence::Keeps(stretch_pulse),
    },
    ContractCheck {
        id: "CHK-TWIM-STRETCH-PULSE-NEG",
        obligation: "OB-TWIM-STRETCH-PULSE",
        evidence: Evidence::Refuses(stretch_pulse, Wrong::ShortPulseAfterAStretch),
    },
    ContractCheck {
        id: "CHK-TWIM-ARBITRATION-POS",
        obligation: "OB-TWIM-ARBITRATION",
        evidence: Evidence::Keeps(arbitration),
    },
    ContractCheck {
        id: "CHK-TWIM-ARBITRATION-NEG",
        obligation: "OB-TWIM-ARBITRATION",
        evidence: Evidence::Refuses(arbitration, Wrong::GivesWay),
    },
    ContractCheck {
        id: "CHK-TWIM-RESET-POS",
        obligation: "OB-TWIM-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-TWIM-RESET-NEG",
        obligation: "OB-TWIM-RESET",
        evidence: Evidence::Refuses(reset, Wrong::ResetKeepsTheSpeed),
    },
];

/// The speeds of the table, with the cycles of a bit.
const SPEEDS: [(u32, u64); 3] = [(0x0198_0000, 160), (0x0400_0000, 64), (0x0640_0000, 40)];

/// Cycles of a bit at the speed after a reset, and of a byte with its answer.
const BIT: u64 = 64;
const BYTE: u64 = 9 * BIT;
/// From a start until the address has been answered.
const HEAD: u64 = START + BIT + BYTE;

const RXD_MAXCNT: u64 = RXD_PTR + 4;
const RXD_AMOUNT: u64 = RXD_PTR + 8;
const RXD_LIST: u64 = RXD_PTR + 12;
const TXD_MAXCNT: u64 = TXD_PTR + 4;
const TXD_AMOUNT: u64 = TXD_PTR + 8;
const TXD_LIST: u64 = TXD_PTR + 12;

/// Shortcuts, by their bits in `SHORTS`.
const LASTTX_STARTRX: u32 = 1 << 7;
const LASTTX_SUSPEND: u32 = 1 << 8;
const LASTTX_STOP: u32 = 1 << 9;
const LASTRX_STARTTX: u32 = 1 << 10;
const LASTRX_STOP: u32 = 1 << 12;

/// The shortest times of the specification for one speed, in cycles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Times {
    /// SDA keeps its level after SCL has fallen.
    hold: u64,
    /// It has the next one before SCL rises.
    setup: u64,
    /// A START condition stands.
    start: u64,
    /// SCL is 1 before a STOP condition.
    stop: u64,
    /// The lines rest between a STOP and a START condition.
    free: u64,
}

impl Port {
    fn runs(&mut self, task: u32) -> Result<(), String> {
        self.writes(4 * u64::from(task), 1)
    }

    /// Which events have happened, and their registers are clear again.
    fn takes(&mut self) -> u32 {
        let kept = self.block.master.signals.kept();
        (0..32)
            .filter(|event| kept >> event & 1 != 0)
            .for_each(|event| self.block.clears(event));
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

    /// This was on the lines since the last look.
    fn says(&mut self, wanted: &str, why: &str) -> Result<(), String> {
        let found = self.block.other.said();
        held(found == wanted, || {
            format!("{why}: {found:?}, not {wanted:?}")
        })
    }

    /// The bytes stand in the memory from `at` on, and are to be written to the other device.
    fn sends(&mut self, at: u32, bytes: &[u8]) -> Result<(), String> {
        self.block.memory.0[at as usize..][..bytes.len()].copy_from_slice(bytes);
        self.writes(TXD_PTR, RAM + at)?;
        self.writes(TXD_MAXCNT, bytes.len() as u32)?;
        self.runs(STARTTX)
    }

    /// The other device gives these bytes, and as many are to be read to address 0x80 of the memory.
    fn reads_all(&mut self, bytes: &[u8]) -> Result<(), String> {
        self.block.other.gives.extend(bytes);
        self.writes(RXD_PTR, RAM + 0x80)?;
        self.writes(RXD_MAXCNT, bytes.len() as u32)?;
        self.runs(STARTRX)
    }

    /// The bytes have come to address 0x80, and nothing behind them.
    fn stored(&self, bytes: &[u8], why: &str) -> Result<(), String> {
        let found = &self.block.memory.0[0x80..=0x80 + bytes.len()];
        held(
            found[..bytes.len()] == *bytes && found[bytes.len()] == 0,
            || format!("{why}: {found:x?}, not {bytes:x?}"),
        )
    }

    /// SCL stays at 0.
    fn is_held(&mut self, why: &str) -> Result<(), String> {
        for cycle in 0..4 * BYTE {
            let is_let_go = self.block.master.scl();
            held(!is_let_go, || {
                format!("{why}: SCL is let go after {cycle} cycles")
            })?;
            self.block.advance(1);
        }
        Ok(())
    }

    /// What the master does with the lines until a STOP condition, or for a long time.
    fn trace(&mut self, stops: usize) -> Vec<(bool, bool)> {
        let mut trace = Vec::new();
        while self.block.other.diary.said.matches('P').count() < stops && trace.len() < 60_000 {
            trace.push((self.block.master.scl(), self.block.master.sda()));
            self.block.advance(1);
        }
        trace
    }

    /// The shortest times of two transfers, one right behind the other.
    fn times(&mut self, frequency: u32) -> Result<Times, String> {
        self.writes(FREQUENCY, frequency)?;
        self.writes(SHORTS, LASTTX_STOP)?;
        self.sends(0, &[0xA6])?;
        while self.block.master.signals.kept() >> LASTTX & 1 == 0 {
            self.block.advance(1);
        }
        self.runs(STARTTX)?;
        let trace = self.trace(2);
        let mut times = Times {
            hold: u64::MAX,
            setup: u64::MAX,
            start: u64::MAX,
            stop: u64::MAX,
            free: u64::MAX,
        };
        let (mut fell, mut rose, mut changed, mut stopped) = (0, 0, 0, 0);
        for (now, pair) in (1..).zip(trace.windows(2)) {
            match (pair[0], pair[1]) {
                ((true, false), (true, true)) => {
                    (times.stop, stopped) = (times.stop.min(now - rose), now);
                }
                ((true, true), (true, false)) => {
                    (times.free, changed) = (times.free.min(now - stopped), now);
                }
                ((true, _), (false, _)) if changed > rose => {
                    (times.start, fell) = (times.start.min(now - changed), now);
                }
                ((true, _), (false, _)) => fell = now,
                ((false, _), (true, _)) => {
                    rose = now;
                    if changed > fell {
                        times.setup = times.setup.min(now - changed);
                    }
                }
                ((_, before), (_, after)) if before != after => {
                    (times.hold, changed) = (times.hold.min(now - fell), now);
                }
                _ => {}
            }
        }
        Ok(times)
    }

    /// Cycles from one fall of SCL to the next, and those of them in which it is 0.
    fn period(&mut self) -> (u64, u64) {
        let mut falls = Vec::new();
        let (mut zeros, mut now) = (0, 0);
        let mut before = true;
        while falls.len() < 2 && now < 100_000 {
            let scl = self.block.master.scl();
            if before && !scl {
                falls.push(now);
            }
            zeros += u64::from(falls.len() == 1 && !scl);
            before = scl;
            now += 1;
            self.block.advance(1);
        }
        (falls[1] - falls[0], zeros)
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
        (FREQUENCY, 0x14),
        (RXD_PTR, 0x15),
        (RXD_MAXCNT, 0x16),
        (RXD_LIST, 2),
        (TXD_PTR, 0x18),
        (TXD_MAXCNT, 0x19),
        (TXD_LIST, 3),
        (ADDRESS, 0x1A),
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
    port.block.master.phase = Phase::Begins(BIT);
    port.takes_its_shortcuts(|odd, task| {
        let next = odd.master.next.take();
        let stops = std::mem::take(&mut odd.master.stops);
        let pauses = std::mem::take(&mut odd.master.pauses);
        match task {
            STARTRX => next == Some(Way::Receives),
            STARTTX => next == Some(Way::Sends),
            STOP => stops,
            _ => pauses,
        }
    })
}

fn switch(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::fresh(wrong);
    port.writes(PSEL, 6)?;
    port.writes(PSEL + 4, 7)?;
    for (enable, wanted) in [
        (0, [None; 2]),
        (6, [Some((6, true)), Some((7, true))]),
        (0, [None; 2]),
    ] {
        port.writes(ENABLE, enable)?;
        let found = port.block.lines();
        held(found == wanted, || format!("ENABLE is {enable}: {found:?}"))?;
    }
    port.writes(ENABLE, 6)?;
    port.runs(STARTTX)?;
    port.block.advance(START);
    port.has(&[TXSTARTED], "it is on")
}

/// The choice: the master is off.
fn switch_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for enable in [1, 4, 5, 7, 8, 9, 15] {
        port.writes(ENABLE, enable)?;
        held(port.block.lines() == [None; 2], || {
            format!("{enable} turns it on")
        })?;
    }
    Ok(())
}

/// The choice: nothing.
fn switch_tasks(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::fresh(wrong);
    for task in [STARTRX, STARTTX, STOP, SUSPEND, RESUME] {
        port.runs(task)?;
        port.block.advance(2 * HEAD);
        port.has(&[], "the master is off")?;
    }
    port.says("", "nothing is on the lines")
}

/// The choice: both lines are let go at once, and there is no event.
fn switch_busy(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.sends(0, &[1, 2, 3])?;
    port.block.advance(HEAD + 10);
    port.takes();
    port.runs(STARTRX)?;
    port.runs(STOP)?;
    port.runs(SUSPEND)?;
    port.writes(ENABLE, 0)?;
    held(port.block.master.scl() && port.block.master.sda(), || {
        "a line is held".to_owned()
    })?;
    port.block.advance(4 * BYTE);
    port.writes(ENABLE, 6)?;
    port.block.advance(4 * BYTE);
    port.has(&[], "nothing goes on")?;
    port.block.other.said();
    // Nothing is left of the three tasks, nor of the buffer.
    port.runs(STARTTX)?;
    port.block.advance(HEAD);
    port.has(&[TXSTARTED], "no stop, and three bytes to send")?;
    port.block.advance(4 * BYTE);
    port.says("S52+01+02+03+", "from the beginning")?;
    // Nor of the time between two transfers.
    port.runs(STOP)?;
    port.block.advance(BIT);
    port.writes(ENABLE, 0)?;
    port.writes(ENABLE, 6)?;
    port.takes();
    port.runs(STARTTX)?;
    port.block.advance(START);
    port.has(&[TXSTARTED], "as after a reset")
}

fn pins(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::fresh(wrong);
    port.writes(ENABLE, 6)?;
    port.writes(PSEL, 0x7FFF_FFE5)?;
    port.writes(PSEL + 4, 0x1F)?;
    let found = port.block.lines();
    let wanted = [Some((37, true)), Some((31, true))];
    held(found == wanted, || format!("{found:?}, not {wanted:?}"))?;
    port.writes(PSEL, 0x8000_0003)?;
    let found = port.block.lines();
    held(found == [None, wanted[1]], || format!("bit 31: {found:?}"))
}

/// The choice: it counts at once.
fn pins_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(PSEL + 4, 21)?;
    let found = port.block.lines();
    held(found[1] == Some((21, true)), || format!("{found:?}"))
}

/// The choice: it is 1 whenever the master lets it go.
fn pins_none(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(PSEL, u32::MAX)?;
    port.writes(PSEL + 4, u32::MAX)?;
    (port.block.other.scl, port.block.other.sda) = (false, false);
    port.sends(0, &[1])?;
    port.block.advance(HEAD);
    port.has(&[TXSTARTED, ERROR], "nobody answers, and nobody waits")
}

fn frame(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    held(port.block.master.scl() && port.block.master.sda(), || {
        "a line is not at rest".to_owned()
    })?;
    port.writes(SHORTS, LASTTX_STOP | LASTRX_STOP)?;
    port.sends(0, &[0xA3, 0x01])?;
    port.block.advance(HEAD + 4 * BYTE);
    port.says("S52+a3+01+P", "written")?;
    port.reads_all(&[0xC5])?;
    port.block.advance(HEAD + 4 * BYTE);
    port.says("S53+c5-P", "read")?;
    port.stored(&[0xC5], "in the memory")
}

fn address(wrong: Option<Wrong>) -> Result<(), String> {
    for (address, write, read) in [
        (0x29, "S52+", "S53+"),
        (0x7F, "Sfe+", "Sff+"),
        (0, "S00+", "S01+"),
    ] {
        for (task, wanted) in [(STARTTX, write), (STARTRX, read)] {
            let mut port = Port::started(wrong);
            port.block.other.address = address;
            port.writes(ADDRESS, address.into())?;
            port.runs(task)?;
            port.block.advance(HEAD + BIT);
            port.says(wanted, &format!("{address:#x}"))?;
        }
    }
    Ok(())
}

/// The choice: it is read with the START condition.
fn address_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(ADDRESS, 0x11)?;
    port.runs(STARTTX)?;
    port.block.advance(START - 1);
    port.writes(ADDRESS, 0x29)?;
    port.block.advance(1);
    port.writes(ADDRESS, 0x11)?;
    port.block.advance(HEAD);
    port.says("S52+", "the one that was there with it")
}

fn bit(wrong: Option<Wrong>) -> Result<(), String> {
    for (data, wanted) in SPEEDS {
        let mut port = Port::started(wrong);
        port.writes(FREQUENCY, data)?;
        port.runs(STARTTX)?;
        let (found, _) = port.period();
        held(found == wanted, || {
            format!("{data:#x}: {found} cycles, not {wanted}")
        })?;
    }
    Ok(())
}

/// The choice: the same rule, 0 is like 1, and no bit is shorter than 20 cycles.
fn bit_other(wrong: Option<Wrong>) -> Result<(), String> {
    for (data, wanted) in [
        (0x0800_0000, 32),
        (0x0123_4567, 225),
        (0x0C30_C30C, 21),
        (0x1000_0000, 20),
        (u32::MAX, 20),
    ] {
        let mut port = Port::started(wrong);
        port.writes(FREQUENCY, data)?;
        port.runs(STARTTX)?;
        let (found, _) = port.period();
        held(found == wanted, || {
            format!("{data:#x}: {found} cycles, not {wanted}")
        })?;
    }
    let mut port = Port::started(wrong);
    port.writes(FREQUENCY, 0)?;
    let bit = port.block.master.bit();
    held(bit == 1 << 32, || format!("0 gives {bit}"))
}

/// The choice: SCL is 0 in the first half, and that has the cycle more of an odd number.
fn clock(wrong: Option<Wrong>) -> Result<(), String> {
    for (data, wanted) in [
        (0x0198_0000, 80),
        (0x0400_0000, 32),
        (0x0640_0000, 20),
        (0x0123_4567, 113),
    ] {
        let mut port = Port::started(wrong);
        port.writes(FREQUENCY, data)?;
        port.runs(STARTTX)?;
        let (_, found) = port.period();
        held(found == wanted, || {
            format!("{data:#x}: SCL is 0 for {found} cycles, not {wanted}")
        })?;
    }
    Ok(())
}

/// The choice: from the next half of a bit on.
fn change(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(STARTTX)?;
    port.block.advance(START + BIT + 10);
    port.writes(FREQUENCY, 0x0198_0000)?;
    port.block.advance(BIT / 2 - 11);
    held(!port.block.master.scl(), || "SCL rises early".to_owned())?;
    port.block.advance(1);
    held(port.block.master.scl(), || "SCL is 0 for longer".to_owned())?;
    port.block.advance(79);
    held(port.block.master.scl(), || "SCL falls early".to_owned())?;
    port.block.advance(1);
    held(!port.block.master.scl(), || {
        "SCL is 1 for longer".to_owned()
    })
}

/// In cycles of 62.5 ns: 300 ns are 4.8, 500 are 8, and so on.
fn timing(wrong: Option<Wrong>) -> Result<(), String> {
    for ((data, _), start, stop, free) in [
        (SPEEDS[0], 159, 80, 93),
        (SPEEDS[1], 63, 32, 44),
        (SPEEDS[2], 39, 20, 34),
    ] {
        let found = Port::started(wrong).times(data)?;
        let is_enough = found.hold >= 8
            && found.setup >= 5
            && found.start >= start
            && found.stop >= stop
            && found.free >= free;
        held(is_enough, || format!("{data:#x}: {found:?}"))?;
    }
    Ok(())
}

/// The choice: 8 cycles, a bit, half a bit, and half a bit with 14 cycles.
fn timing_exact(wrong: Option<Wrong>) -> Result<(), String> {
    for (data, bit) in SPEEDS {
        let found = Port::started(wrong).times(data)?;
        let wanted = Times {
            hold: 8,
            setup: bit / 2 - 8,
            start: bit,
            stop: bit / 2,
            free: bit / 2 + 14,
        };
        held(found == wanted, || {
            format!("{data:#x}: {found:?}, not {wanted:?}")
        })?;
    }
    Ok(())
}

/// The choice: 24 cycles.
fn start_time(wrong: Option<Wrong>) -> Result<(), String> {
    for task in [STARTTX, STARTRX] {
        let mut port = Port::started(wrong);
        port.runs(task)?;
        port.block.advance(23);
        held(port.block.master.sda(), || "SDA falls early".to_owned())?;
        port.block.advance(1);
        held(!port.block.master.sda(), || "SDA is still 1".to_owned())?;
    }
    Ok(())
}

fn write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(SHORTS, LASTTX_STOP)?;
    port.sends(3, &[0xA5, 0x0F, 0x33])?;
    port.block.advance(HEAD + 4 * BYTE);
    port.says("S52+a5+0f+33+P", "the bytes in their order")
}

fn read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(SHORTS, LASTRX_STOP)?;
    port.reads_all(&[0x3C, 0xC1, 0x7E])?;
    port.block.advance(HEAD + 4 * BYTE);
    port.says("S53+3c+c1+7e-P", "the last one has no answer")?;
    port.stored(&[0x3C, 0xC1, 0x7E], "in the memory")
}

fn started(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.sends(0, &[1, 2])?;
    port.block.advance(START);
    port.has(&[TXSTARTED], "the registers are free")?;
    port.sends(0x10, &[3])?;
    port.block.advance(2 * HEAD + 4 * BYTE);
    port.says("S52+01+02+S52+03+", "each buffer as it was with its start")?;
    port.reads(TXD_AMOUNT, 1, "of the second one")
}

/// The choice: with the START condition.
fn started_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(SHORTS, LASTTX_STARTRX)?;
    port.sends(0, &[1])?;
    port.block.advance(START - 1);
    port.has(&[], "SDA is 1 still")?;
    port.block.advance(1);
    port.has(&[TXSTARTED], "SDA has fallen")?;
    port.block.advance(BIT + 2 * BYTE + BIT - 1);
    port.has(&[LASTTX], "the byte is over, and SDA is 1")?;
    port.block.advance(1);
    port.has(&[RXSTARTED], "SDA has fallen again")
}

fn last_tx(wrong: Option<Wrong>) -> Result<(), String> {
    for size in 1..4 {
        let mut port = Port::started(wrong);
        port.sends(0, &[1, 2, 3][..size as usize])?;
        port.block.advance(HEAD + (size - 1) * BYTE - 1);
        port.has(&[TXSTARTED], "the byte before it is not over")?;
        port.block.advance(1);
        port.has(&[LASTTX], &format!("the last one of {size} begins"))?;
        port.block.advance(4 * BYTE);
        port.has(&[], "it is said once")?;
    }
    Ok(())
}

fn last_rx(wrong: Option<Wrong>) -> Result<(), String> {
    for size in 1..4 {
        let mut port = Port::started(wrong);
        port.reads_all(&[1, 2, 3][..size as usize])?;
        port.block.advance(HEAD + (size - 1) * BYTE - 1);
        port.has(&[RXSTARTED], "the byte before it is not over")?;
        port.block.advance(1);
        port.has(&[LASTRX], &format!("the last one of {size} begins"))?;
        port.block.advance(4 * BYTE);
        port.has(&[], "it is said once")?;
    }
    Ok(())
}

fn no_stop(wrong: Option<Wrong>) -> Result<(), String> {
    for (address, wanted) in [(0x29, "S52+01+"), (0x11, "S22-")] {
        let mut port = Port::started(wrong);
        port.writes(ADDRESS, address)?;
        port.sends(0, &[1])?;
        port.block.advance(HEAD + 9 * BYTE);
        port.says(wanted, "no STOP condition")?;
        port.runs(STOP)?;
        port.block.advance(BIT + 1);
        port.says("P", "the task makes it")?;
    }
    Ok(())
}

/// The choice: SCL is 0.
fn wait(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.sends(0, &[1])?;
    port.block.advance(HEAD + BYTE + 1);
    port.is_held("the buffer is done")?;
    let mut port = Port::started(wrong);
    port.writes(ADDRESS, 0x11)?;
    port.sends(0, &[1])?;
    port.block.advance(HEAD + 1);
    port.is_held("nobody has answered")
}

fn stop(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.sends(0, &[1, 2, 3])?;
    port.block.advance(HEAD + 100);
    port.has(&[TXSTARTED], "the first byte is on its way")?;
    port.runs(STOP)?;
    port.block.advance(BYTE - 100 + BIT - 1);
    port.has(&[], "SDA is 0 still")?;
    port.block.advance(1);
    held(port.block.master.sda(), || "SDA has not risen".to_owned())?;
    port.has(&[STOPPED], "this is the STOP condition")?;
    port.block.advance(9 * BYTE);
    port.says("S52+01+P", "the byte is sent to its end, and no other")?;
    port.has(&[], "it is said once")
}

/// The choice: this byte is the last one.
fn stop_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads_all(&[0x3C, 0xC1, 0x55, 0x66])?;
    port.block.advance(HEAD + 100);
    port.runs(STOP)?;
    port.block.advance(9 * BYTE);
    port.says("S53+3c-P", "it is refused")?;
    port.stored(&[0x3C], "and kept")?;
    port.reads(RXD_AMOUNT, 1, "and counted")
}

/// The choice: one byte more is read.
fn stop_late(wrong: Option<Wrong>) -> Result<(), String> {
    for (when, wanted) in [
        (HEAD + BYTE - BIT + HOLD - 1, "S53+3c-P"),
        (HEAD + BYTE - BIT + HOLD, "S53+3c+c1-P"),
        (HEAD - 1, "S53+3c-P"),
    ] {
        let mut port = Port::started(wrong);
        port.reads_all(&[0x3C, 0xC1, 0x55, 0x66])?;
        port.block.advance(when);
        port.runs(STOP)?;
        port.block.advance(9 * BYTE);
        port.says(wanted, &format!("after {when} cycles"))?;
        let last = port.takes() >> LASTRX & 1;
        held(last == 0, || "LASTRX is of a full buffer".to_owned())?;
    }
    Ok(())
}

/// The choice: after the address.
fn stop_early(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.sends(0, &[1, 2])?;
    port.runs(STOP)?;
    port.block.advance(HEAD + 4 * BYTE);
    port.says("S52+P", "no byte")?;
    port.has(&[TXSTARTED, STOPPED], "it has begun and stopped")?;
    port.reads(TXD_AMOUNT, 0, "no byte")
}

/// The choice: `STOPPED` happens at once.
fn stop_idle(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(STOP)?;
    port.has(&[STOPPED], "it rests already")?;
    port.sends(0, &[1])?;
    port.block.advance(HEAD + 2 * BYTE);
    port.says("S52+01+", "nothing of the stop is left")
}

/// The choice: when the buffer is done. The last start counts.
fn start_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.sends(0, &[1, 2])?;
    port.block.advance(HEAD + 100);
    port.runs(STARTRX)?;
    port.runs(STARTTX)?;
    port.block.advance(5 * HEAD);
    port.says("S52+01+02+S52+01+02+", "the same once more")?;
    port.runs(STARTTX)?;
    port.runs(STARTRX)?;
    port.block.advance(HEAD + BIT);
    port.says("S53+", "a master that waits begins at once")
}

/// Figure 164.
fn restart(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(SHORTS, LASTTX_STARTRX | LASTRX_STOP)?;
    port.block.other.gives.extend([0x20, 0x21, 0x22, 0x23]);
    port.writes(RXD_PTR, RAM + 0x80)?;
    port.writes(RXD_MAXCNT, 4)?;
    port.sends(0, &[0x10, 0x11])?;
    port.block.advance(2 * HEAD + 9 * BYTE);
    port.says(
        "S52+10+11+S53+20+21+22+23-P",
        "two are written, and four are read",
    )?;
    port.stored(&[0x20, 0x21, 0x22, 0x23], "in the memory")
}

/// The choice: after the STOP condition.
fn start_stop(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(SHORTS, LASTTX_STOP)?;
    port.sends(0, &[1])?;
    port.block.advance(HEAD + 10);
    port.runs(STARTTX)?;
    port.block.advance(4 * HEAD);
    port.says("S52+01+PS52+01+P", "both")
}

fn suspend(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.sends(0, &[1, 2, 3])?;
    port.block.advance(HEAD + 100);
    port.takes();
    port.runs(SUSPEND)?;
    port.block.advance(BYTE - 101);
    port.has(&[], "the byte is on its way")?;
    port.block.advance(1);
    port.has(&[SUSPENDED], "it is over")?;
    port.is_held("until RESUME")?;
    port.says("S52+01+", "the first byte alone")?;
    port.has(&[], "nothing goes on")?;
    port.runs(RESUME)?;
    port.block.advance(4 * BYTE);
    port.has(&[LASTTX], "the rest follows")?;
    port.says("02+03+", "where it was")?;
    port.reads(TXD_AMOUNT, 3, "one buffer")
}

fn suspend_idle(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(SUSPEND)?;
    port.block.advance(BIT);
    port.has(&[], "nothing is there to be held back")?;
    port.sends(0, &[1, 2])?;
    port.block.advance(HEAD + 4 * BYTE);
    port.says("S52+01+02+", "nor later")
}

/// The choice: it is suspended at once.
fn suspend_wait(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.sends(0, &[1])?;
    port.block.advance(HEAD + 4 * BYTE);
    port.takes();
    port.runs(SUSPEND)?;
    port.has(&[SUSPENDED], "SCL is 0 already")?;
    port.runs(SUSPEND)?;
    port.has(&[], "it is so")
}

/// The choice: nothing.
fn stop_suspended(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(SHORTS, LASTTX_SUSPEND)?;
    port.sends(0, &[1])?;
    port.block.advance(HEAD + 2 * BYTE);
    port.has(&[TXSTARTED, LASTTX, SUSPENDED], "it is suspended")?;
    port.runs(STOP)?;
    port.is_held("a STOP does not end that")?;
    port.runs(RESUME)?;
    port.is_held("nor is it kept")?;
    port.has(&[], "nothing has happened")?;
    port.runs(STOP)?;
    port.block.advance(BIT);
    port.has(&[STOPPED], "now it counts")
}

/// Figure 165.
fn suspend_start(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(SHORTS, LASTTX_SUSPEND)?;
    port.sends(0, &[0xAA])?;
    port.block.advance(HEAD + 2 * BYTE);
    port.has(&[TXSTARTED, LASTTX, SUSPENDED], "it is suspended")?;
    port.writes(SHORTS, LASTRX_STARTTX | LASTTX_STOP)?;
    port.block.memory.0[..2].copy_from_slice(&[0xBB, 0xCC]);
    port.writes(TXD_MAXCNT, 2)?;
    port.reads_all(&[0x20])?;
    port.is_held("a start waits for RESUME")?;
    port.has(&[], "nothing has begun")?;
    port.runs(RESUME)?;
    port.block.advance(3 * HEAD + 4 * BYTE);
    port.says(
        "S52+aa+S53+20-S52+bb+cc+P",
        "three transfers without a STOP between them",
    )
}

/// The choice: it takes back a `SUSPEND` that has had no effect yet, and does nothing else.
fn resume_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(RESUME)?;
    port.block.advance(HEAD);
    port.has(&[], "a master at rest")?;
    port.sends(0, &[1, 2])?;
    port.block.advance(HEAD + 100);
    port.runs(SUSPEND)?;
    port.runs(RESUME)?;
    port.block.advance(4 * BYTE);
    port.has(&[TXSTARTED, LASTTX], "it was not suspended")?;
    port.runs(RESUME)?;
    port.is_held("a master that waits")?;
    port.says("S52+01+02+", "every byte once")
}

/// The choice: the `STOP`.
fn stop_suspend(wrong: Option<Wrong>) -> Result<(), String> {
    for tasks in [[STOP, SUSPEND], [SUSPEND, STOP]] {
        let mut port = Port::started(wrong);
        port.sends(0, &[1, 2])?;
        port.block.advance(HEAD + 100);
        port.takes();
        port.runs(tasks[0])?;
        port.runs(tasks[1])?;
        port.block.advance(4 * BYTE);
        port.has(&[STOPPED], "it is not suspended")?;
        port.sends(0, &[3, 4])?;
        port.block.advance(HEAD + 4 * BYTE);
        port.says("S52+01+PS52+03+04+", "nor is the next transfer")?;
    }
    Ok(())
}

fn error(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.other.takes = 2;
    port.sends(0, &[1, 2, 3])?;
    port.block.advance(HEAD + 2 * BYTE - 1);
    port.has(&[TXSTARTED], "the answer is not over")?;
    port.block.advance(1);
    port.has(&[ERROR], "a byte is refused")?;
    let mut port = Port::started(wrong);
    port.writes(ADDRESS, 0x11)?;
    port.reads_all(&[1])?;
    port.block.advance(HEAD);
    port.has(&[RXSTARTED, ERROR], "nobody has this address")
}

fn error_which(wrong: Option<Wrong>) -> Result<(), String> {
    for (address, takes, wanted) in [(0x11, 9, 2), (0x29, 0, 2), (0x29, 1, 4), (0x29, 3, 0)] {
        let mut port = Port::started(wrong);
        port.block.other.takes = takes;
        port.writes(ADDRESS, address)?;
        port.sends(0, &[1, 2])?;
        port.block.advance(HEAD + 4 * BYTE);
        port.reads(ERRORSRC, wanted, &format!("{address:#x} takes {takes}"))?;
    }
    Ok(())
}

/// The choice: nothing more of it is sent.
fn error_rest(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.other.takes = 2;
    port.sends(0, &[1, 2, 3, 4])?;
    port.block.advance(HEAD + 9 * BYTE);
    port.says("S52+01+02-", "the master waits")
}

/// The choice: it begins all the same.
fn error_start(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(SHORTS, LASTTX_STARTRX)?;
    port.block.other.takes = 1;
    port.sends(0, &[1])?;
    port.block.advance(HEAD + 2 * BYTE);
    port.has(&[TXSTARTED, LASTTX, ERROR, RXSTARTED], "both")?;
    port.block.other.takes = 9;
    port.block.advance(2 * HEAD);
    port.says("S52+01-S53+", "a START condition right behind the NACK")
}

fn errors_clear(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.master.errors = 7;
    for (data, wanted) in [(0, 7), (2, 5), (4, 1), (0xFFFF_FFFE, 1), (1, 0)] {
        port.writes(ERRORSRC, data)?;
        port.reads(ERRORSRC, wanted, &format!("after {data:#x}"))?;
    }
    Ok(())
}

/// The choice: it is.
fn overrun(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(FREQUENCY, 0x0640_0000)?;
    let bytes: Vec<u8> = (1..40).collect();
    port.reads_all(&bytes)?;
    port.block.advance(HEAD + 40 * BYTE);
    port.has(&[RXSTARTED, LASTRX], "no error")?;
    port.reads(ERRORSRC, 0, "nor a trace of one")?;
    port.stored(&bytes, "nothing is lost")
}

fn amount(wrong: Option<Wrong>) -> Result<(), String> {
    for (takes, wanted) in [(0, 0), (1, 1), (2, 2), (9, 3)] {
        let mut port = Port::started(wrong);
        port.block.other.takes = takes;
        port.sends(0, &[1, 2, 3])?;
        port.block.advance(HEAD + 4 * BYTE);
        port.reads(
            TXD_AMOUNT,
            wanted,
            &format!("the other device takes {takes}"),
        )?;
    }
    let mut port = Port::started(wrong);
    port.reads_all(&[1, 2, 3])?;
    port.block.advance(HEAD + 4 * BYTE);
    port.reads(RXD_AMOUNT, 3, "all have been read")
}

/// The choice: with the end of the last answer.
fn amount_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.sends(0, &[1, 2])?;
    for wanted in [0, 2] {
        port.block.advance(HEAD + 2 * BYTE - 1);
        port.reads(TXD_AMOUNT, wanted, "that of the last buffer")?;
        port.block.advance(1);
        port.reads(TXD_AMOUNT, 2, "the answer is over")?;
        // The second START condition comes after a bit, and not after 24 cycles.
        port.runs(STARTTX)?;
        port.block.advance(BIT - START);
    }
    Ok(())
}

/// The choice: only the address is sent, and no byte is the last one.
fn empty(wrong: Option<Wrong>) -> Result<(), String> {
    for (task, event, wanted) in [(STARTTX, TXSTARTED, "S52+P"), (STARTRX, RXSTARTED, "S53+P")] {
        let mut port = Port::started(wrong);
        port.runs(task)?;
        port.block.advance(HEAD + 4 * BYTE);
        port.has(&[event], "nothing else happens")?;
        port.runs(STOP)?;
        port.block.advance(BIT + 1);
        port.says(wanted, "the address alone")?;
        port.has(&[STOPPED], "it is over")?;
    }
    Ok(())
}

fn list(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(SHORTS, LASTTX_STOP | LASTRX_STOP)?;
    port.writes(TXD_LIST, 1)?;
    port.writes(RXD_LIST, 1)?;
    port.sends(0, &[1, 2])?;
    port.block.memory.0[2..4].copy_from_slice(&[3, 4]);
    port.block.advance(HEAD + 4 * BYTE);
    port.runs(STARTTX)?;
    port.block.advance(HEAD + 4 * BYTE);
    port.says(
        "S52+01+02+PS52+03+04+P",
        "the second item follows the first",
    )?;
    port.reads_all(&[5])?;
    port.block.advance(HEAD + 4 * BYTE);
    port.block.other.gives.push_back(6);
    port.runs(STARTRX)?;
    port.block.advance(HEAD + 4 * BYTE);
    port.stored(&[5, 6], "in the other direction too")
}

/// The choice: with the START condition, and by `MAXCNT`.
fn list_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(TXD_LIST, 1)?;
    port.sends(0x10, &[1, 2, 3])?;
    port.block.advance(START - 1);
    port.reads(TXD_PTR, RAM + 0x10, "it has not begun")?;
    port.block.advance(1);
    port.reads(TXD_PTR, RAM + 0x13, "it has")?;
    port.block.advance(HEAD);
    port.runs(STOP)?;
    port.block.advance(4 * BYTE);
    port.reads(TXD_AMOUNT, 1, "it was stopped")?;
    port.reads(TXD_PTR, RAM + 0x13, "that does not matter")
}

/// The choice: they do nothing.
fn list_other(wrong: Option<Wrong>) -> Result<(), String> {
    for value in [0, 2, 3, 4, 5, 6, 7] {
        let mut port = Port::started(wrong);
        port.writes(TXD_LIST, value)?;
        port.sends(0x10, &[1, 2, 3])?;
        port.block.advance(START);
        port.reads(TXD_PTR, RAM + 0x10, &format!("with {value}"))?;
    }
    Ok(())
}

/// The choice: when its first bit goes on the line.
fn fetch_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.sends(0, &[1, 2])?;
    port.block.advance(HEAD + HOLD - 1);
    port.block.memory.0[..2].copy_from_slice(&[3, 4]);
    port.block.advance(1);
    port.block.memory.0[0] = 5;
    port.block.advance(4 * BYTE);
    port.says("S52+03+04+", "as the memory was then")
}

/// The choice: when its last bit has been read.
fn store_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads_all(&[0x3C, 0xC1])?;
    port.block.advance(HEAD + 8 * BIT - 1);
    port.stored(&[], "a bit is missing")?;
    port.block.advance(1);
    port.stored(&[0x3C], "it is complete")
}

/// The choice: a byte that goes there is lost, one from there is 0, and both are counted.
fn outside(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.sends(0xFF, &[0x31])?;
    port.writes(TXD_MAXCNT, 2)?;
    port.block.advance(HEAD + 4 * BYTE);
    port.says("S52+31+00+", "nothing is behind the memory")?;
    port.block.other.gives.push_back(0x55);
    port.writes(RXD_PTR, 0x1000)?;
    port.writes(RXD_MAXCNT, 1)?;
    port.runs(STARTRX)?;
    port.block.advance(HEAD + 4 * BYTE);
    port.reads(RXD_AMOUNT, 1, "it is counted as one")?;
    let strays = port.block.master.strays();
    held(strays == 2, || format!("{strays} are counted"))
}

/// The choice: at the end of the time in which SCL is 1.
fn sample(wrong: Option<Wrong>) -> Result<(), String> {
    for (when, is_taken) in [(HEAD - 1, true), (HEAD, false)] {
        let mut port = Port::started(wrong);
        port.writes(ADDRESS, 0x11)?;
        port.sends(0, &[1, 2])?;
        port.block.advance(when);
        port.block.other.sda = false;
        port.block.advance(1);
        let errors = port.takes() >> ERROR & 1;
        held((errors == 0) == is_taken, || {
            format!("SDA is 0 after {when} cycles: {errors} errors")
        })?;
    }
    Ok(())
}

fn stretch(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(SHORTS, LASTTX_STARTRX | LASTRX_STOP)?;
    port.block.other.holds = 500;
    port.block.other.gives.extend([0x5A, 0x96]);
    port.writes(RXD_PTR, RAM + 0x80)?;
    port.writes(RXD_MAXCNT, 2)?;
    port.sends(0, &[0xA5])?;
    port.block.advance(2 * HEAD + 9 * BYTE);
    port.says("S52+a5+S53+5a+96-P", "the other device takes its time")?;
    port.stored(&[0x5A, 0x96], "nothing is lost")
}

/// The choice: its whole half of a bit.
fn stretch_pulse(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.other.holds = 500;
    port.sends(0, &[1, 2])?;
    port.block.advance(HEAD + 100);
    let mut high = 0;
    for _ in 0..500 {
        high += u64::from(port.block.master.scl() && port.block.other.scl);
        port.block.advance(1);
        if high > 0 && !port.block.master.scl() {
            break;
        }
    }
    held(high == BIT / 2, || format!("SCL is 1 for {high} cycles"))
}

/// The choice: it does not look.
fn arbitration(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.sends(0, &[0xFF])?;
    port.block.advance(HEAD + BIT);
    port.block.other.sda = false;
    port.block.advance(BYTE);
    port.has(&[TXSTARTED, LASTTX], "the byte is sent to its end")?;
    port.reads(TXD_AMOUNT, 1, "and counted")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(FREQUENCY, 0x0198_0000)?;
    port.writes(TXD_LIST, 1)?;
    port.writes(RXD_LIST, 1)?;
    port.writes(INTENSET, u32::MAX)?;
    port.writes(SHORTS, u32::MAX)?;
    port.sends(0, &[1, 2])?;
    port.reads_all(&[1])?;
    port.block.advance(HEAD);
    port.block.reset();
    for (offset, wanted) in [
        (SHORTS, 0),
        (INTENSET, 0),
        (ERRORSRC, 0),
        (ENABLE, 0),
        (PSEL, u32::MAX),
        (PSEL + 4, u32::MAX),
        (FREQUENCY, 0x0400_0000),
        (RXD_PTR, 0),
        (RXD_MAXCNT, 0),
        (RXD_AMOUNT, 0),
        (RXD_LIST, 0),
        (TXD_PTR, 0),
        (TXD_MAXCNT, 0),
        (TXD_AMOUNT, 0),
        (TXD_LIST, 0),
        (ADDRESS, 0),
    ] {
        port.reads(offset, wanted, &format!("{offset:#x} after a reset"))?;
    }
    port.has(&[], "no event is left")?;
    held(port.block.master.scl() && port.block.master.sda(), || {
        "a line is held".to_owned()
    })?;
    port.block.master.pins = [0, 1];
    port.writes(ENABLE, 6)?;
    port.block.advance(4 * HEAD);
    port.has(&[], "nothing goes on")
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/nrf52833-twim-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
