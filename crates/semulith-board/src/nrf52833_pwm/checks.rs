//! The contract checks of a pulse unit, realized (`MCU-NRF52833.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::nrf52_bus`] has the rules that all devices of the chip share, and
//! [`wrong`] has the units that each break one of the contract's obligations.
//!
//! Where the product specification leaves a point open, the examination holds the model to its own choice, which is
//! not a fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::nrf52_bus::tests::Fault;
use crate::nrf52_bus::{INTEN, SHORTS};

mod wrong;
use wrong::{Port, Wrong, RAM, SIZE};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-PWM-MAP-POS",
        obligation: "OB-PWM-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-PWM-MAP-NEG",
        obligation: "OB-PWM-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-PWM-TASK-POS",
        obligation: "OB-PWM-TASK",
        evidence: Evidence::Keeps(task),
    },
    ContractCheck {
        id: "CHK-PWM-TASK-NEG",
        obligation: "OB-PWM-TASK",
        evidence: Evidence::Refuses(task, Wrong::Bus(Fault::TasksStandStill)),
    },
    ContractCheck {
        id: "CHK-PWM-TASK-OTHER-POS",
        obligation: "OB-PWM-TASK-OTHER",
        evidence: Evidence::Keeps(task_other),
    },
    ContractCheck {
        id: "CHK-PWM-TASK-OTHER-NEG",
        obligation: "OB-PWM-TASK-OTHER",
        evidence: Evidence::Refuses(task_other, Wrong::Bus(Fault::AnyValueStarts)),
    },
    ContractCheck {
        id: "CHK-PWM-TASK-READ-POS",
        obligation: "OB-PWM-TASK-READ",
        evidence: Evidence::Keeps(task_read),
    },
    ContractCheck {
        id: "CHK-PWM-TASK-READ-NEG",
        obligation: "OB-PWM-TASK-READ",
        evidence: Evidence::Refuses(task_read, Wrong::Bus(Fault::TasksReadOne)),
    },
    ContractCheck {
        id: "CHK-PWM-EVENT-POS",
        obligation: "OB-PWM-EVENT",
        evidence: Evidence::Keeps(event),
    },
    ContractCheck {
        id: "CHK-PWM-EVENT-NEG",
        obligation: "OB-PWM-EVENT",
        evidence: Evidence::Refuses(event, Wrong::Bus(Fault::EventsFade)),
    },
    ContractCheck {
        id: "CHK-PWM-EVENT-OTHER-POS",
        obligation: "OB-PWM-EVENT-OTHER",
        evidence: Evidence::Keeps(event_other),
    },
    ContractCheck {
        id: "CHK-PWM-EVENT-OTHER-NEG",
        obligation: "OB-PWM-EVENT-OTHER",
        evidence: Evidence::Refuses(event_other, Wrong::Bus(Fault::AnyValueClears)),
    },
    ContractCheck {
        id: "CHK-PWM-EVENT-AGAIN-POS",
        obligation: "OB-PWM-EVENT-AGAIN",
        evidence: Evidence::Keeps(event_again),
    },
    ContractCheck {
        id: "CHK-PWM-EVENT-AGAIN-NEG",
        obligation: "OB-PWM-EVENT-AGAIN",
        evidence: Evidence::Refuses(event_again, Wrong::Bus(Fault::KeptEventsAreSilent)),
    },
    ContractCheck {
        id: "CHK-PWM-INTERRUPT-POS",
        obligation: "OB-PWM-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-PWM-INTERRUPT-NEG",
        obligation: "OB-PWM-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::Bus(Fault::EveryEventInterrupts)),
    },
    ContractCheck {
        id: "CHK-PWM-INTERRUPT-END-POS",
        obligation: "OB-PWM-INTERRUPT-END",
        evidence: Evidence::Keeps(interrupt_end),
    },
    ContractCheck {
        id: "CHK-PWM-INTERRUPT-END-NEG",
        obligation: "OB-PWM-INTERRUPT-END",
        evidence: Evidence::Refuses(interrupt_end, Wrong::Bus(Fault::InterruptsLinger)),
    },
    ContractCheck {
        id: "CHK-PWM-ENABLE-POS",
        obligation: "OB-PWM-ENABLE",
        evidence: Evidence::Keeps(enable),
    },
    ContractCheck {
        id: "CHK-PWM-ENABLE-NEG",
        obligation: "OB-PWM-ENABLE",
        evidence: Evidence::Refuses(enable, Wrong::Bus(Fault::SetWritesAll)),
    },
    ContractCheck {
        id: "CHK-PWM-ENABLE-READ-POS",
        obligation: "OB-PWM-ENABLE-READ",
        evidence: Evidence::Keeps(enable_read),
    },
    ContractCheck {
        id: "CHK-PWM-ENABLE-READ-NEG",
        obligation: "OB-PWM-ENABLE-READ",
        evidence: Evidence::Refuses(enable_read, Wrong::Bus(Fault::EnabledReadsZero)),
    },
    ContractCheck {
        id: "CHK-PWM-SHORTCUT-POS",
        obligation: "OB-PWM-SHORTCUT",
        evidence: Evidence::Keeps(shortcut),
    },
    ContractCheck {
        id: "CHK-PWM-SHORTCUT-NEG",
        obligation: "OB-PWM-SHORTCUT",
        evidence: Evidence::Refuses(shortcut, Wrong::Bus(Fault::ShortcutsAreOpen)),
    },
    ContractCheck {
        id: "CHK-PWM-ACCESS-OTHER-POS",
        obligation: "OB-PWM-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-PWM-ACCESS-OTHER-NEG",
        obligation: "OB-PWM-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-PWM-RESERVED-POS",
        obligation: "OB-PWM-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-PWM-RESERVED-NEG",
        obligation: "OB-PWM-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-PWM-RESERVED-BITS-POS",
        obligation: "OB-PWM-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-PWM-RESERVED-BITS-NEG",
        obligation: "OB-PWM-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-PWM-SWITCH-POS",
        obligation: "OB-PWM-SWITCH",
        evidence: Evidence::Keeps(switch),
    },
    ContractCheck {
        id: "CHK-PWM-SWITCH-NEG",
        obligation: "OB-PWM-SWITCH",
        evidence: Evidence::Refuses(switch, Wrong::IsAlwaysOn),
    },
    ContractCheck {
        id: "CHK-PWM-SWITCH-TASKS-POS",
        obligation: "OB-PWM-SWITCH-TASKS",
        evidence: Evidence::Keeps(switch_tasks),
    },
    ContractCheck {
        id: "CHK-PWM-SWITCH-TASKS-NEG",
        obligation: "OB-PWM-SWITCH-TASKS",
        evidence: Evidence::Refuses(switch_tasks, Wrong::TasksWaitForTheSwitch),
    },
    ContractCheck {
        id: "CHK-PWM-SWITCH-BUSY-POS",
        obligation: "OB-PWM-SWITCH-BUSY",
        evidence: Evidence::Keeps(switch_busy),
    },
    ContractCheck {
        id: "CHK-PWM-SWITCH-BUSY-NEG",
        obligation: "OB-PWM-SWITCH-BUSY",
        evidence: Evidence::Refuses(switch_busy, Wrong::PeriodOutlivesTheSwitch),
    },
    ContractCheck {
        id: "CHK-PWM-CLOCK-POS",
        obligation: "OB-PWM-CLOCK",
        evidence: Evidence::Keeps(clock),
    },
    ContractCheck {
        id: "CHK-PWM-CLOCK-NEG",
        obligation: "OB-PWM-CLOCK",
        evidence: Evidence::Refuses(clock, Wrong::PrescalerIsIgnored),
    },
    ContractCheck {
        id: "CHK-PWM-CLOCK-CHANGE-POS",
        obligation: "OB-PWM-CLOCK-CHANGE",
        evidence: Evidence::Keeps(clock_change),
    },
    ContractCheck {
        id: "CHK-PWM-CLOCK-CHANGE-NEG",
        obligation: "OB-PWM-CLOCK-CHANGE",
        evidence: Evidence::Refuses(clock_change, Wrong::ChangesWaitForThePeriod),
    },
    ContractCheck {
        id: "CHK-PWM-PERIOD-POS",
        obligation: "OB-PWM-PERIOD",
        evidence: Evidence::Keeps(period),
    },
    ContractCheck {
        id: "CHK-PWM-PERIOD-NEG",
        obligation: "OB-PWM-PERIOD",
        evidence: Evidence::Refuses(period, Wrong::PeriodHasAStepMore),
    },
    ContractCheck {
        id: "CHK-PWM-BOTH-WAYS-POS",
        obligation: "OB-PWM-BOTH-WAYS",
        evidence: Evidence::Keeps(both_ways),
    },
    ContractCheck {
        id: "CHK-PWM-BOTH-WAYS-NEG",
        obligation: "OB-PWM-BOTH-WAYS",
        evidence: Evidence::Refuses(both_ways, Wrong::OneWayOnly),
    },
    ContractCheck {
        id: "CHK-PWM-EDGE-POS",
        obligation: "OB-PWM-EDGE",
        evidence: Evidence::Keeps(edge),
    },
    ContractCheck {
        id: "CHK-PWM-EDGE-NEG",
        obligation: "OB-PWM-EDGE",
        evidence: Evidence::Refuses(edge, Wrong::EdgeIsAStepLate),
    },
    ContractCheck {
        id: "CHK-PWM-POLARITY-POS",
        obligation: "OB-PWM-POLARITY",
        evidence: Evidence::Keeps(polarity),
    },
    ContractCheck {
        id: "CHK-PWM-POLARITY-NEG",
        obligation: "OB-PWM-POLARITY",
        evidence: Evidence::Refuses(polarity, Wrong::PolarityIsTurned),
    },
    ContractCheck {
        id: "CHK-PWM-CENTER-POS",
        obligation: "OB-PWM-CENTER",
        evidence: Evidence::Keeps(center),
    },
    ContractCheck {
        id: "CHK-PWM-CENTER-NEG",
        obligation: "OB-PWM-CENTER",
        evidence: Evidence::Refuses(center, Wrong::SecondEdgeIsMissing),
    },
    ContractCheck {
        id: "CHK-PWM-NO-EDGE-POS",
        obligation: "OB-PWM-NO-EDGE",
        evidence: Evidence::Keeps(no_edge),
    },
    ContractCheck {
        id: "CHK-PWM-NO-EDGE-NEG",
        obligation: "OB-PWM-NO-EDGE",
        evidence: Evidence::Refuses(no_edge, Wrong::FullPulseHasAGap),
    },
    ContractCheck {
        id: "CHK-PWM-TOP-WHEN-POS",
        obligation: "OB-PWM-TOP-WHEN",
        evidence: Evidence::Keeps(top_when),
    },
    ContractCheck {
        id: "CHK-PWM-TOP-WHEN-NEG",
        obligation: "OB-PWM-TOP-WHEN",
        evidence: Evidence::Refuses(top_when, Wrong::TopCountsAtOnce),
    },
    ContractCheck {
        id: "CHK-PWM-TOP-SMALL-POS",
        obligation: "OB-PWM-TOP-SMALL",
        evidence: Evidence::Keeps(top_small),
    },
    ContractCheck {
        id: "CHK-PWM-TOP-SMALL-NEG",
        obligation: "OB-PWM-TOP-SMALL",
        evidence: Evidence::Refuses(top_small, Wrong::SmallTopsAreLong),
    },
    ContractCheck {
        id: "CHK-PWM-PINS-POS",
        obligation: "OB-PWM-PINS",
        evidence: Evidence::Keeps(pins),
    },
    ContractCheck {
        id: "CHK-PWM-PINS-NEG",
        obligation: "OB-PWM-PINS",
        evidence: Evidence::Refuses(pins, Wrong::OnePortOfPins),
    },
    ContractCheck {
        id: "CHK-PWM-IDLE-POS",
        obligation: "OB-PWM-IDLE",
        evidence: Evidence::Keeps(idle),
    },
    ContractCheck {
        id: "CHK-PWM-IDLE-NEG",
        obligation: "OB-PWM-IDLE",
        evidence: Evidence::Refuses(idle, Wrong::PinsAreHeld),
    },
    ContractCheck {
        id: "CHK-PWM-START-POS",
        obligation: "OB-PWM-START",
        evidence: Evidence::Keeps(start),
    },
    ContractCheck {
        id: "CHK-PWM-START-NEG",
        obligation: "OB-PWM-START",
        evidence: Evidence::Refuses(start, Wrong::SequencesExchanged),
    },
    ContractCheck {
        id: "CHK-PWM-START-TIME-POS",
        obligation: "OB-PWM-START-TIME",
        evidence: Evidence::Keeps(start_time),
    },
    ContractCheck {
        id: "CHK-PWM-START-TIME-NEG",
        obligation: "OB-PWM-START-TIME",
        evidence: Evidence::Refuses(start_time, Wrong::StartTakesAMicrosecond),
    },
    ContractCheck {
        id: "CHK-PWM-START-BUSY-POS",
        obligation: "OB-PWM-START-BUSY",
        evidence: Evidence::Keeps(start_busy),
    },
    ContractCheck {
        id: "CHK-PWM-START-BUSY-NEG",
        obligation: "OB-PWM-START-BUSY",
        evidence: Evidence::Refuses(start_busy, Wrong::StartWaitsForTheEnd),
    },
    ContractCheck {
        id: "CHK-PWM-STARTED-POS",
        obligation: "OB-PWM-STARTED",
        evidence: Evidence::Keeps(started),
    },
    ContractCheck {
        id: "CHK-PWM-STARTED-NEG",
        obligation: "OB-PWM-STARTED",
        evidence: Evidence::Refuses(started, Wrong::StartedComesAPeriodLate),
    },
    ContractCheck {
        id: "CHK-PWM-POINTER-WHEN-POS",
        obligation: "OB-PWM-POINTER-WHEN",
        evidence: Evidence::Keeps(pointer_when),
    },
    ContractCheck {
        id: "CHK-PWM-POINTER-WHEN-NEG",
        obligation: "OB-PWM-POINTER-WHEN",
        evidence: Evidence::Refuses(pointer_when, Wrong::PointerIsLive),
    },
    ContractCheck {
        id: "CHK-PWM-COMMON-POS",
        obligation: "OB-PWM-COMMON",
        evidence: Evidence::Keeps(common),
    },
    ContractCheck {
        id: "CHK-PWM-COMMON-NEG",
        obligation: "OB-PWM-COMMON",
        evidence: Evidence::Refuses(common, Wrong::CommonIsForOne),
    },
    ContractCheck {
        id: "CHK-PWM-GROUPED-POS",
        obligation: "OB-PWM-GROUPED",
        evidence: Evidence::Keeps(grouped),
    },
    ContractCheck {
        id: "CHK-PWM-GROUPED-NEG",
        obligation: "OB-PWM-GROUPED",
        evidence: Evidence::Refuses(grouped, Wrong::GroupsAreMixed),
    },
    ContractCheck {
        id: "CHK-PWM-SINGLE-POS",
        obligation: "OB-PWM-SINGLE",
        evidence: Evidence::Keeps(single),
    },
    ContractCheck {
        id: "CHK-PWM-SINGLE-NEG",
        obligation: "OB-PWM-SINGLE",
        evidence: Evidence::Refuses(single, Wrong::SinglesAreTurned),
    },
    ContractCheck {
        id: "CHK-PWM-WAVE-POS",
        obligation: "OB-PWM-WAVE",
        evidence: Evidence::Keeps(wave),
    },
    ContractCheck {
        id: "CHK-PWM-WAVE-NEG",
        obligation: "OB-PWM-WAVE",
        evidence: Evidence::Refuses(wave, Wrong::TopComesFromTheRegister),
    },
    ContractCheck {
        id: "CHK-PWM-WAVE-FOURTH-POS",
        obligation: "OB-PWM-WAVE-FOURTH",
        evidence: Evidence::Keeps(wave_fourth),
    },
    ContractCheck {
        id: "CHK-PWM-WAVE-FOURTH-NEG",
        obligation: "OB-PWM-WAVE-FOURTH",
        evidence: Evidence::Refuses(wave_fourth, Wrong::FourthHasTheTop),
    },
    ContractCheck {
        id: "CHK-PWM-DECODER-CHANGE-POS",
        obligation: "OB-PWM-DECODER-CHANGE",
        evidence: Evidence::Keeps(decoder_change),
    },
    ContractCheck {
        id: "CHK-PWM-DECODER-CHANGE-NEG",
        obligation: "OB-PWM-DECODER-CHANGE",
        evidence: Evidence::Refuses(decoder_change, Wrong::NewSpreadCountsAtOnce),
    },
    ContractCheck {
        id: "CHK-PWM-REFRESH-POS",
        obligation: "OB-PWM-REFRESH",
        evidence: Evidence::Keeps(refresh),
    },
    ContractCheck {
        id: "CHK-PWM-REFRESH-NEG",
        obligation: "OB-PWM-REFRESH",
        evidence: Evidence::Refuses(refresh, Wrong::RefreshIsIgnored),
    },
    ContractCheck {
        id: "CHK-PWM-SEQUENCE-POS",
        obligation: "OB-PWM-SEQUENCE",
        evidence: Evidence::Keeps(sequence),
    },
    ContractCheck {
        id: "CHK-PWM-SEQUENCE-NEG",
        obligation: "OB-PWM-SEQUENCE",
        evidence: Evidence::Refuses(sequence, Wrong::CountIsInGroups),
    },
    ContractCheck {
        id: "CHK-PWM-COUNT-REST-POS",
        obligation: "OB-PWM-COUNT-REST",
        evidence: Evidence::Keeps(count_rest),
    },
    ContractCheck {
        id: "CHK-PWM-COUNT-REST-NEG",
        obligation: "OB-PWM-COUNT-REST",
        evidence: Evidence::Refuses(count_rest, Wrong::RestIsPlayed),
    },
    ContractCheck {
        id: "CHK-PWM-FIRST-VALUE-POS",
        obligation: "OB-PWM-FIRST-VALUE",
        evidence: Evidence::Keeps(first_value),
    },
    ContractCheck {
        id: "CHK-PWM-FIRST-VALUE-NEG",
        obligation: "OB-PWM-FIRST-VALUE",
        evidence: Evidence::Refuses(first_value, Wrong::FirstPulseIsFull),
    },
    ContractCheck {
        id: "CHK-PWM-FETCH-WHEN-POS",
        obligation: "OB-PWM-FETCH-WHEN",
        evidence: Evidence::Keeps(fetch_when),
    },
    ContractCheck {
        id: "CHK-PWM-FETCH-WHEN-NEG",
        obligation: "OB-PWM-FETCH-WHEN",
        evidence: Evidence::Refuses(fetch_when, Wrong::FetchesAPeriodAhead),
    },
    ContractCheck {
        id: "CHK-PWM-END-POS",
        obligation: "OB-PWM-END",
        evidence: Evidence::Keeps(end),
    },
    ContractCheck {
        id: "CHK-PWM-END-NEG",
        obligation: "OB-PWM-END",
        evidence: Evidence::Refuses(end, Wrong::EndComesAPeriodLate),
    },
    ContractCheck {
        id: "CHK-PWM-HOLD-POS",
        obligation: "OB-PWM-HOLD",
        evidence: Evidence::Keeps(hold),
    },
    ContractCheck {
        id: "CHK-PWM-HOLD-NEG",
        obligation: "OB-PWM-HOLD",
        evidence: Evidence::Refuses(hold, Wrong::PulsesEndWithTheSequence),
    },
    ContractCheck {
        id: "CHK-PWM-DELAY-POS",
        obligation: "OB-PWM-DELAY",
        evidence: Evidence::Keeps(delay),
    },
    ContractCheck {
        id: "CHK-PWM-DELAY-NEG",
        obligation: "OB-PWM-DELAY",
        evidence: Evidence::Refuses(delay, Wrong::DelayIsIgnored),
    },
    ContractCheck {
        id: "CHK-PWM-LOOPS-POS",
        obligation: "OB-PWM-LOOPS",
        evidence: Evidence::Keeps(loops),
    },
    ContractCheck {
        id: "CHK-PWM-LOOPS-NEG",
        obligation: "OB-PWM-LOOPS",
        evidence: Evidence::Refuses(loops, Wrong::OneLoopTooMany),
    },
    ContractCheck {
        id: "CHK-PWM-LOOP-SECOND-POS",
        obligation: "OB-PWM-LOOP-SECOND",
        evidence: Evidence::Keeps(loop_second),
    },
    ContractCheck {
        id: "CHK-PWM-LOOP-SECOND-NEG",
        obligation: "OB-PWM-LOOP-SECOND",
        evidence: Evidence::Refuses(loop_second, Wrong::SecondStartsARoundOfItsOwn),
    },
    ContractCheck {
        id: "CHK-PWM-LOOPS-DONE-POS",
        obligation: "OB-PWM-LOOPS-DONE",
        evidence: Evidence::Keeps(loops_done),
    },
    ContractCheck {
        id: "CHK-PWM-LOOPS-DONE-NEG",
        obligation: "OB-PWM-LOOPS-DONE",
        evidence: Evidence::Refuses(loops_done, Wrong::LoopsDoneAfterEachRound),
    },
    ContractCheck {
        id: "CHK-PWM-LOOP-END-POS",
        obligation: "OB-PWM-LOOP-END",
        evidence: Evidence::Keeps(loop_end),
    },
    ContractCheck {
        id: "CHK-PWM-LOOP-END-NEG",
        obligation: "OB-PWM-LOOP-END",
        evidence: Evidence::Refuses(loop_end, Wrong::DelayHoldsTheNextStart),
    },
    ContractCheck {
        id: "CHK-PWM-CHAIN-WHEN-POS",
        obligation: "OB-PWM-CHAIN-WHEN",
        evidence: Evidence::Keeps(chain_when),
    },
    ContractCheck {
        id: "CHK-PWM-CHAIN-WHEN-NEG",
        obligation: "OB-PWM-CHAIN-WHEN",
        evidence: Evidence::Refuses(chain_when, Wrong::ChainIsReadAtTheStart),
    },
    ContractCheck {
        id: "CHK-PWM-STEP-POS",
        obligation: "OB-PWM-STEP",
        evidence: Evidence::Keeps(step),
    },
    ContractCheck {
        id: "CHK-PWM-STEP-NEG",
        obligation: "OB-PWM-STEP",
        evidence: Evidence::Refuses(step, Wrong::StepsByItself),
    },
    ContractCheck {
        id: "CHK-PWM-STEP-NO-REFRESH-POS",
        obligation: "OB-PWM-STEP-NO-REFRESH",
        evidence: Evidence::Keeps(step_no_refresh),
    },
    ContractCheck {
        id: "CHK-PWM-STEP-NO-REFRESH-NEG",
        obligation: "OB-PWM-STEP-NO-REFRESH",
        evidence: Evidence::Refuses(step_no_refresh, Wrong::StepsWaitForTheRefresh),
    },
    ContractCheck {
        id: "CHK-PWM-STEP-IDLE-POS",
        obligation: "OB-PWM-STEP-IDLE",
        evidence: Evidence::Keeps(step_idle),
    },
    ContractCheck {
        id: "CHK-PWM-STEP-IDLE-NEG",
        obligation: "OB-PWM-STEP-IDLE",
        evidence: Evidence::Refuses(step_idle, Wrong::StepIsAStart),
    },
    ContractCheck {
        id: "CHK-PWM-STEP-TWICE-POS",
        obligation: "OB-PWM-STEP-TWICE",
        evidence: Evidence::Keeps(step_twice),
    },
    ContractCheck {
        id: "CHK-PWM-STEP-TWICE-NEG",
        obligation: "OB-PWM-STEP-TWICE",
        evidence: Evidence::Refuses(step_twice, Wrong::StepsAreCounted),
    },
    ContractCheck {
        id: "CHK-PWM-STOP-POS",
        obligation: "OB-PWM-STOP",
        evidence: Evidence::Keeps(stop),
    },
    ContractCheck {
        id: "CHK-PWM-STOP-NEG",
        obligation: "OB-PWM-STOP",
        evidence: Evidence::Refuses(stop, Wrong::StopCutsThePeriod),
    },
    ContractCheck {
        id: "CHK-PWM-STOP-IDLE-POS",
        obligation: "OB-PWM-STOP-IDLE",
        evidence: Evidence::Keeps(stop_idle),
    },
    ContractCheck {
        id: "CHK-PWM-STOP-IDLE-NEG",
        obligation: "OB-PWM-STOP-IDLE",
        evidence: Evidence::Refuses(stop_idle, Wrong::IdleStopIsSilent),
    },
    ContractCheck {
        id: "CHK-PWM-STOP-START-POS",
        obligation: "OB-PWM-STOP-START",
        evidence: Evidence::Keeps(stop_start),
    },
    ContractCheck {
        id: "CHK-PWM-STOP-START-NEG",
        obligation: "OB-PWM-STOP-START",
        evidence: Evidence::Refuses(stop_start, Wrong::StopSwallowsTheStart),
    },
    ContractCheck {
        id: "CHK-PWM-PERIOD-END-POS",
        obligation: "OB-PWM-PERIOD-END",
        evidence: Evidence::Keeps(period_end),
    },
    ContractCheck {
        id: "CHK-PWM-PERIOD-END-NEG",
        obligation: "OB-PWM-PERIOD-END",
        evidence: Evidence::Refuses(period_end, Wrong::LastPeriodIsSilent),
    },
    ContractCheck {
        id: "CHK-PWM-RESET-POS",
        obligation: "OB-PWM-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-PWM-RESET-NEG",
        obligation: "OB-PWM-RESET",
        evidence: Evidence::Refuses(reset, Wrong::PinsSurvive),
    },
    ContractCheck {
        id: "CHK-PWM-OUTSIDE-POS",
        obligation: "OB-PWM-OUTSIDE",
        evidence: Evidence::Keeps(outside),
    },
    ContractCheck {
        id: "CHK-PWM-OUTSIDE-NEG",
        obligation: "OB-PWM-OUTSIDE",
        evidence: Evidence::Refuses(outside, Wrong::OutsideReadsOnes),
    },
];

/// Longer than anything that goes on.
const LONG: u64 = 2_000;
/// Cycles of a period of [`Port::started`].
const PERIOD: u32 = 100;
/// `NEXTSTEP` decides when the next values count.
const BY_STEP: u32 = 0x100;

const PTR: u64 = SEQ;
const CNT: u64 = SEQ + 0x4;
const REFRESH: u64 = SEQ + 0x8;
const ENDDELAY: u64 = SEQ + 0xC;

/// A register of a sequence.
const fn of(register: u64, which: u64) -> u64 {
    register + 0x20 * which
}

/// Events as bits.
const fn bits(events: &[u32]) -> u32 {
    let (mut bits, mut n) = (0, 0);
    while n < events.len() {
        bits |= 1 << events[n];
        n += 1;
    }
    bits
}
/// A sequence that begins with its last values.
const SHORT: u32 = bits(&[SEQSTARTED, SEQEND]);

/// A value whose pin is high for so many steps at the beginning of a period.
const fn high(steps: u16) -> u16 {
    FALLS | steps
}

impl Port {
    fn task(&mut self, task: u32) -> Result<(), String> {
        self.writes(4 * u64::from(task), 1)
    }

    fn waits(&mut self, cycles: u64) {
        self.block.advance(cycles);
    }

    /// A sequence has these values, at its own place.
    fn holds(&mut self, which: u64, values: &[u16]) -> Result<(), String> {
        self.values(16 * which as usize, values);
        self.writes(of(CNT, which), values.len() as u32)
    }

    fn plays(&mut self, which: u32) -> Result<(), String> {
        self.task(SEQSTART + which)
    }

    /// The events since the last call are these and no others.
    fn saw(&mut self, wanted: u32, why: &str) -> Result<(), String> {
        let found = self.passed_on(0);
        held(found == wanted, || {
            format!("{why}: the events are {found:#x}, not {wanted:#x}")
        })
    }

    /// Nothing happens until the last of these cycles, and then these events do.
    fn after(&mut self, cycles: u64, wanted: u32, why: &str) -> Result<(), String> {
        self.waits(cycles - 1);
        self.saw(0, why)?;
        self.waits(1);
        self.saw(wanted, why)
    }

    fn level(&self, channel: usize) -> Option<bool> {
        self.block.outputs()[channel].map(|(_, level)| level)
    }

    /// The levels of the first channel after these cycles, each counted from the one before.
    fn edges(&mut self, wanted: &[(u64, bool)], why: &str) -> Result<(), String> {
        let mut at = 0;
        wanted.iter().try_for_each(|(cycles, level)| {
            self.waits(*cycles);
            at += cycles;
            let found = self.level(0);
            held(found == Some(*level), || {
                format!("{why}: after {at} cycles the pin is {found:?}")
            })
        })
    }

    /// For how many cycles the pin of a channel is high in each of these periods, which are so long.
    fn widths(&mut self, channel: usize, lengths: &[u32]) -> Vec<u32> {
        let mut width = |length: u32| {
            let is_high = |_: &u32| {
                // Before the first cycle there is no level yet. It is that of the first one.
                let now = self.level(channel);
                self.waits(1);
                now.or(self.level(channel)) == Some(true)
            };
            (0..length).filter(is_high).count() as u32
        };
        lengths.iter().map(|length| width(*length)).collect()
    }

    /// The same for the first channel, in periods of 100 cycles.
    fn gives(&mut self, wanted: &[u32], why: &str) -> Result<(), String> {
        let found = self.widths(0, &vec![PERIOD; wanted.len()]);
        held(found == wanted, || {
            format!("{why}: the pin is high for {found:?} cycles, not {wanted:?}")
        })
    }

    /// For how many cycles each channel is high in the next period.
    fn all(&self, wanted: [u32; CHANNELS], why: &str) -> Result<(), String> {
        let mut found = [0; CHANNELS];
        let mut later = self.block.clone();
        for _ in 0..PERIOD {
            later.advance(1);
            for (count, output) in found.iter_mut().zip(later.outputs()) {
                *count += u32::from(output.is_some_and(|(_, level)| level));
            }
        }
        held(found == wanted, || {
            format!("{why}: the pins are high for {found:?} cycles, not {wanted:?}")
        })
    }

    /// Whether the unit has its pins.
    fn drives(&self, wanted: bool, why: &str) -> Result<(), String> {
        let found = self.block.outputs();
        held(
            found.iter().all(|output| output.is_some() == wanted),
            || format!("{why}: the outputs are {found:?}"),
        )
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
fn shortcut(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.plays(0)?;
    port.waits(1);
    port.takes_its_shortcuts(|odd, task| {
        let has_stopped = std::mem::take(&mut odd.pulses.is_stopping);
        let started = odd
            .pulses
            .next
            .take()
            .map(|part| SEQSTART + part.which as u32);
        if task == STOP {
            has_stopped
        } else {
            started == Some(task)
        }
    })
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let mut registers = vec![
        (SHORTS, 0x15),
        (INTEN, 0xA4),
        (ENABLE, 1),
        (MODE, 1),
        (COUNTERTOP, 0x1234),
        (PRESCALER, 5),
        (DECODER, 0x102),
        (LOOP, 0xBEEF),
    ];
    for which in 0..2 {
        let more = 0x1111 * which as u32;
        registers.extend([
            (of(PTR, which), 0x2000_0013 + more),
            (of(CNT, which), 0x2ABC + more),
            (of(REFRESH, which), 0x12_3456 + more),
            (of(ENDDELAY, which), 0x65_4321 + more),
        ]);
    }
    registers.extend((0..4).map(|channel| (PSEL + 4 * channel, 0x21 + channel as u32)));
    for (offset, data) in &registers {
        port.writes(*offset, *data)?;
    }
    registers
        .into_iter()
        .try_for_each(|(offset, data)| port.reads(offset, data, "each one has its own"))
}

fn switch(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.plays(0)?;
    port.gives(&[25, 25], "it is on")?;
    port.task(STOP)?;
    port.waits(LONG);
    port.passed_on(0);
    port.writes(ENABLE, 0)?;
    port.plays(0)?;
    port.waits(LONG);
    port.saw(0, "it is off")?;
    port.writes(ENABLE, 1)?;
    port.plays(0)?;
    port.gives(&[25, 25], "it is on again")
}

/// The choice: nothing.
fn switch_tasks(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(ENABLE, 0)?;
    [STOP, SEQSTART, SEQSTART + 1, NEXTSTEP]
        .into_iter()
        .try_for_each(|task| port.task(task))?;
    port.saw(0, "it is off")?;
    port.writes(ENABLE, 1)?;
    port.waits(LONG);
    port.saw(0, "no task has been kept")
}

/// The choice: the pins are free at once, and there is no event.
fn switch_busy(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.plays(0)?;
    port.waits(10);
    port.passed_on(0);
    port.plays(1)?;
    port.writes(ENABLE, 0)?;
    port.drives(false, "it is off")?;
    port.waits(LONG);
    port.writes(ENABLE, 1)?;
    port.waits(LONG);
    port.saw(0, "nothing is left of it")
}

fn clock(wrong: Option<Wrong>) -> Result<(), String> {
    for prescaler in 0..8 {
        let mut port = Port::started(wrong);
        port.writes(PRESCALER, prescaler)?;
        port.plays(0)?;
        let edges = [
            ((25 << prescaler) - 1, true),
            (1, false),
            ((75 << prescaler) - 1, false),
            (1, true),
        ];
        port.edges(&edges, &format!("steps of 2^{prescaler} cycles"))?;
    }
    Ok(())
}

/// The choice: the new value counts at once, and the counter stays where it is.
fn clock_change(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.plays(0)?;
    port.waits(10);
    port.writes(PRESCALER, 1)?;
    port.edges(&[(29, true), (1, false)], "15 steps of two cycles are left")?;
    port.passed_on(0);
    port.writes(MODE, 1)?;
    port.after(350, 1 << PWMPERIODEND, "and then 175")
}

fn period(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.plays(0)?;
    port.waits(1);
    port.passed_on(0);
    port.after(99, 1 << PWMPERIODEND, "100 cycles since the start")?;
    port.after(100, 1 << PWMPERIODEND, "and 100 more")
}

fn both_ways(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(MODE, 1)?;
    port.plays(0)?;
    port.waits(1);
    port.passed_on(0);
    port.after(199, 1 << PWMPERIODEND, "200 cycles since the start")?;
    port.after(200, 1 << PWMPERIODEND, "and 200 more")
}

fn edge(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.plays(0)?;
    port.edges(
        &[(24, true), (1, false), (74, false), (1, true)],
        "a value of 25",
    )
}

fn polarity(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.holds(0, &[high(25), 25])?;
    port.plays(0)?;
    port.gives(&[25, 75, 75], "first with bit 15, and then without")
}

fn center(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(MODE, 1)?;
    port.plays(0)?;
    let edges = [(24, true), (1, false), (149, false), (1, true), (24, true)];
    port.edges(&edges, "high around the lowest value")?;
    port.holds(0, &[25])?;
    port.plays(0)?;
    port.waits(1);
    let edges = [(24, false), (1, true), (149, true), (1, false), (24, false)];
    port.edges(&edges, "high around the highest one")
}

fn no_edge(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in 0..2 {
        for (value, wanted) in [
            (high(0), 0),
            (high(100), 100),
            (high(101), 100),
            (high(COMPARE), 100),
            (0, 100),
            (100, 0),
            (COMPARE, 0),
        ] {
            let mut port = Port::started(wrong);
            port.writes(MODE, mode)?;
            port.holds(0, &[value])?;
            port.plays(0)?;
            port.gives(&[wanted; 4], &format!("{value:#06x} in mode {mode}"))?;
        }
    }
    Ok(())
}

fn top_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.plays(0)?;
    port.waits(10);
    port.passed_on(0);
    port.writes(COUNTERTOP, 50)?;
    port.after(90, 1 << PWMPERIODEND, "this period has 100 cycles")?;
    port.after(50, 1 << PWMPERIODEND, "and the next one 50")
}

/// The choice: like 3.
fn top_small(wrong: Option<Wrong>) -> Result<(), String> {
    for top in 0..4 {
        let mut port = Port::started(wrong);
        port.writes(COUNTERTOP, top)?;
        port.plays(0)?;
        port.waits(3);
        port.passed_on(0);
        port.after(3, 1 << PWMPERIODEND, "three cycles")?;
    }
    Ok(())
}

fn pins(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(PSEL, 0x25)?;
    port.writes(PSEL + 8, 0x8000_0006)?;
    port.plays(0)?;
    port.waits(1);
    let found = port
        .block
        .outputs()
        .map(|output| output.map(|(pin, _)| pin));
    held(found == [Some(37), Some(3), None, Some(5)], || {
        format!("the pins are {found:?}")
    })
}

fn idle(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.drives(false, "it is on, and nothing has been started")?;
    port.plays(0)?;
    port.waits(1);
    port.drives(true, "there are pulses")?;
    port.task(STOP)?;
    port.waits(98);
    port.drives(true, "the last period")?;
    port.waits(1);
    port.drives(false, "it is over")
}

fn start(wrong: Option<Wrong>) -> Result<(), String> {
    for (which, width) in [(0, 25), (1, 70)] {
        let mut port = Port::started(wrong);
        port.plays(which)?;
        port.waits(1);
        port.saw(SHORT << which, "its own events")?;
        let found = port.widths(0, &[PERIOD]);
        held(found == [width], || format!("sequence {which}: {found:?}"))?;
    }
    Ok(())
}

/// The choice: with the next cycle.
fn start_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.plays(0)?;
    port.drives(false, "no cycle has passed")?;
    port.waits(1);
    port.drives(true, "one cycle has")?;
    port.saw(SHORT, "one cycle has")
}

/// The choice: with the next period, and the sequence before is over.
fn start_busy(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.holds(0, &[high(10), high(20), high(30)])?;
    port.plays(0)?;
    port.waits(50);
    port.passed_on(0);
    port.plays(1)?;
    port.after(
        50,
        bits(&[PWMPERIODEND, SEQSTARTED + 1, SEQEND + 1]),
        "the next period",
    )?;
    port.gives(&[70, 70, 70], "the other sequence")
}

fn started(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.holds(0, &[high(10), high(20), high(30)])?;
    port.plays(0)?;
    port.waits(1);
    port.saw(1 << SEQSTARTED, "the first period")?;
    port.after(99, 1 << PWMPERIODEND, "the second one")
}

fn pointer_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.holds(0, &[high(10), high(20)])?;
    port.values(8, &[high(30), high(40), high(50)]);
    port.plays(0)?;
    port.waits(1);
    port.saw(1 << SEQSTARTED, "the first period")?;
    port.writes(PTR, RAM + 16)?;
    port.writes(CNT, 3)?;
    port.waits(99);
    port.gives(&[20, 20], "the values of the sequence that was started")?;
    port.plays(0)?;
    port.waits(100);
    port.gives(&[30, 40, 50, 50], "the next start takes the others")
}

fn spread(wrong: Option<Wrong>, decoder: u32, wanted: [u32; CHANNELS]) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(DECODER, decoder)?;
    port.holds(0, &[high(10), high(20), high(30), high(40)])?;
    port.writes(CNT, [1, 2, 4][decoder as usize])?;
    port.plays(0)?;
    port.waits(100);
    port.all(wanted, "each channel has its value")
}

fn common(wrong: Option<Wrong>) -> Result<(), String> {
    spread(wrong, 0, [10; CHANNELS])
}

fn grouped(wrong: Option<Wrong>) -> Result<(), String> {
    spread(wrong, 1, [10, 10, 20, 20])
}

fn single(wrong: Option<Wrong>) -> Result<(), String> {
    spread(wrong, 2, [10, 20, 30, 40])
}

fn wave(wrong: Option<Wrong>) -> Result<(), String> {
    for channel in 0..3 {
        let mut port = Port::started(wrong);
        port.writes(DECODER, 3)?;
        let first = [high(10), high(20), high(30), 50];
        port.holds(0, &[first, [high(1), high(2), high(3), high(20)]].concat())?;
        port.plays(0)?;
        let found = port.widths(channel, &[50, 20, 20]);
        let n = channel as u32 + 1;
        held(found == [10 * n, n, n], || {
            format!("channel {channel}: {found:?}")
        })?;
    }
    Ok(())
}

/// The choice: it keeps its last value.
fn wave_fourth(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(DECODER, 2)?;
    port.holds(0, &[high(10), high(20), high(30), high(40)])?;
    port.plays(0)?;
    port.waits(1);
    port.task(STOP)?;
    port.waits(99);
    port.writes(DECODER, 3)?;
    port.holds(0, &[high(50), high(60), high(70), 100])?;
    port.plays(0)?;
    let found = port.widths(3, &[PERIOD; 2]);
    held(found == [40; 2], || {
        format!("the fourth channel: {found:?}")
    })
}

/// The choice: the next values that are read are spread in the new way.
fn decoder_change(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(DECODER, 2)?;
    port.holds(0, &[high(10), high(20), high(30), high(40)])?;
    port.plays(0)?;
    port.waits(50);
    port.writes(DECODER, 0)?;
    port.waits(50);
    port.all([10, 20, 30, 40], "no value has been read since")?;
    port.plays(0)?;
    port.waits(100);
    port.all([10; CHANNELS], "one has")
}

fn refresh(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.holds(0, &[high(10), high(20)])?;
    port.writes(REFRESH, 2)?;
    port.plays(0)?;
    port.gives(&[10, 10, 10, 20, 20, 20, 20], "three periods for each")
}

fn sequence(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(DECODER, 2)?;
    let groups = [[high(10); 4], [high(20); 4], [high(30); 4]].concat();
    port.values(1, &groups);
    port.writes(PTR, RAM + 2)?;
    port.writes(CNT, 8)?;
    port.plays(0)?;
    port.gives(&[10, 20, 20], "eight values are two groups")
}

/// The choice: a rest is not played, and without a whole group the pulses stay as they are.
fn count_rest(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(DECODER, 2)?;
    port.values(0, &[[high(10); 4], [high(20); 4]].concat());
    port.writes(CNT, 6)?;
    port.plays(0)?;
    port.waits(1);
    port.saw(SHORT, "the first group is the last one")?;
    port.waits(99);
    port.gives(&[10, 10], "and stays")?;
    for count in [0, 3] {
        port.writes(of(CNT, 1), count)?;
        port.passed_on(0);
        port.plays(1)?;
        port.after(
            100,
            bits(&[PWMPERIODEND, SEQSTARTED + 1, SEQEND + 1]),
            "no group",
        )?;
        port.gives(&[10, 10], "nothing else is played")?;
    }
    Ok(())
}

/// The choice: the pins are low.
fn first_value(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CNT, 0)?;
    port.plays(0)?;
    port.waits(1);
    port.drives(true, "the unit has its pins")?;
    port.gives(&[0, 0], "no value has been read")
}

/// The choice: when its period begins.
fn fetch_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.holds(0, &[high(10), high(20), high(30)])?;
    port.plays(0)?;
    port.waits(99);
    port.values(0, &[high(40), high(50), high(60)]);
    port.waits(1);
    port.values(0, &[high(45), high(55), high(65)]);
    port.gives(&[50, 65, 65], "what stands there then")
}

fn end(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.holds(0, &[high(10), high(20)])?;
    port.plays(0)?;
    port.waits(1);
    port.saw(1 << SEQSTARTED, "the first value")?;
    port.after(99, bits(&[PWMPERIODEND, SEQEND]), "the second one")
}

fn hold(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.holds(0, &[high(10), high(20)])?;
    port.plays(0)?;
    port.gives(&[10, 20, 20, 20, 20], "the last value stays")
}

fn delay(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(LOOP, 1)?;
    port.holds(0, &[high(10), high(20)])?;
    port.writes(ENDDELAY, 2)?;
    port.plays(0)?;
    port.gives(
        &[10, 20, 20, 20, 70, 70],
        "two more periods for the second value",
    )
}

fn loops(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(LOOP, 1)?;
    port.plays(0)?;
    port.gives(&[25, 70, 70, 70], "once")?;
    port.writes(LOOP, 3)?;
    port.plays(0)?;
    port.waits(100);
    port.gives(&[25, 70, 25, 70, 25, 70, 70, 70], "three times")
}

fn loop_second(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(LOOP, 2)?;
    port.plays(1)?;
    port.gives(
        &[70, 25, 70, 70, 70],
        "the first round has sequence 1 alone",
    )
}

fn loops_done(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(LOOP, 2)?;
    port.plays(0)?;
    port.waits(1);
    port.saw(SHORT, "sequence 0")?;
    let (first, second) = (1 << PWMPERIODEND | SHORT, 1 << PWMPERIODEND | SHORT << 1);
    port.after(99, second, "sequence 1")?;
    port.after(100, first, "sequence 0 again")?;
    port.after(100, second | 1 << LOOPSDONE, "and sequence 1")?;
    port.after(100, 1 << PWMPERIODEND, "once only")
}

fn loop_end(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(LOOP, 1)?;
    port.writes(of(REFRESH, 1), 1)?;
    port.writes(of(ENDDELAY, 1), 3)?;
    port.holds(1, &[high(70), high(80)])?;
    port.writes(SHORTS, 1 << 2)?;
    port.plays(0)?;
    port.gives(
        &[25, 70, 70, 80, 25, 70, 70, 80, 25],
        "the last value has one period",
    )
}

/// The choice: when it begins.
fn chain_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(LOOP, 1)?;
    port.values(24, &[high(80), high(90)]);
    port.plays(0)?;
    port.waits(50);
    port.writes(of(PTR, 1), RAM + 48)?;
    port.writes(of(CNT, 1), 2)?;
    port.waits(50);
    port.gives(&[80, 90, 90], "the values of the new place")
}

/// The first sequence has three values, and `NEXTSTEP` lets the next one count.
fn stepped(wrong: Option<Wrong>) -> Result<Port, String> {
    let mut port = Port::started(wrong);
    port.writes(DECODER, BY_STEP)?;
    port.holds(0, &[high(10), high(20), high(30)])?;
    port.plays(0)?;
    Ok(port)
}

fn step(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = stepped(wrong)?;
    port.gives(&[10, 10, 10], "no step")?;
    port.task(NEXTSTEP)?;
    port.gives(&[10, 20, 20], "a step counts from the next period on")?;
    port.task(NEXTSTEP)?;
    port.gives(&[20, 30, 30], "and another one")
}

fn step_no_refresh(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = stepped(wrong)?;
    port.writes(REFRESH, 5)?;
    port.writes(ENDDELAY, 5)?;
    port.writes(LOOP, 1)?;
    port.gives(&[10], "the first value")?;
    for (now, wanted) in [(10, 20), (20, 30), (30, 70)] {
        port.task(NEXTSTEP)?;
        port.gives(&[now, wanted], "each step counts")?;
    }
    Ok(())
}

fn step_idle(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(DECODER, BY_STEP)?;
    port.holds(0, &[high(10), high(20)])?;
    port.task(NEXTSTEP)?;
    port.waits(LONG);
    port.saw(0, "it is no start")?;
    port.plays(0)?;
    port.gives(&[10, 10], "and nothing is left of it")?;
    port.writes(DECODER, 0)?;
    port.writes(REFRESH, 2)?;
    port.plays(0)?;
    port.waits(100);
    port.task(NEXTSTEP)?;
    port.gives(&[10, 10, 10, 20], "it does nothing in the other mode")
}

/// The choice: they are like one.
fn step_twice(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = stepped(wrong)?;
    port.waits(10);
    port.task(NEXTSTEP)?;
    port.waits(10);
    port.task(NEXTSTEP)?;
    port.waits(80);
    port.gives(&[20, 20, 20], "one step")
}

fn stop(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.plays(0)?;
    port.waits(10);
    port.passed_on(0);
    port.task(STOP)?;
    port.edges(&[(14, true), (1, false)], "the period goes on")?;
    port.after(75, bits(&[PWMPERIODEND, STOPPED]), "to its end")?;
    port.waits(LONG);
    port.saw(0, "there are no pulses any more")?;
    port.plays(0)?;
    port.gives(&[25, 25], "a start begins them again")
}

/// The choice: it happens at once.
fn stop_idle(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.task(STOP)?;
    port.saw(1 << STOPPED, "there are no pulses")?;
    port.waits(LONG);
    port.saw(0, "once")
}

/// The choice: the last one of them counts, and a start after a stop begins anew.
fn stop_start(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.plays(0)?;
    port.waits(10);
    port.passed_on(0);
    port.plays(1)?;
    port.task(STOP)?;
    let last = bits(&[PWMPERIODEND, STOPPED]);
    port.after(90, last, "a stop takes the start back")?;
    port.waits(LONG);
    port.saw(0, "for good")?;
    port.plays(0)?;
    port.waits(10);
    port.passed_on(0);
    port.task(STOP)?;
    port.plays(1)?;
    port.after(90, last | SHORT << 1, "a start after it counts")?;
    port.gives(&[70, 70], "the new sequence")
}

fn period_end(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.plays(0)?;
    port.waits(1);
    port.passed_on(0);
    port.after(99, 1 << PWMPERIODEND, "the first period")?;
    port.after(100, 1 << PWMPERIODEND, "the second one")?;
    port.task(STOP)?;
    port.after(100, bits(&[PWMPERIODEND, STOPPED]), "and the last one")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (offset, data) in [
        (SHORTS, 0x1F),
        (INTEN, 0xFE),
        (MODE, 1),
        (PRESCALER, 1),
        (DECODER, 0x102),
        (LOOP, 1),
        (REFRESH, 7),
        (ENDDELAY, 7),
        (of(ENDDELAY, 1), 7),
    ] {
        port.writes(offset, data)?;
    }
    port.plays(0)?;
    port.waits(10);
    port.block.reset();
    port.drives(false, "there are no pulses")?;
    for event in STOPPED..=LOOPSDONE {
        port.reads(0x100 + 4 * u64::from(event), 0, "no event is kept")?;
    }
    for (offset, wanted) in [
        (SHORTS, 0),
        (INTEN, 0),
        (ENABLE, 0),
        (MODE, 0),
        (COUNTERTOP, 0x3FF),
        (PRESCALER, 0),
        (DECODER, 0),
        (LOOP, 0),
    ] {
        port.reads(offset, wanted, "after the reset")?;
    }
    for which in 0..2 {
        for (register, wanted) in [(PTR, 0), (CNT, 0), (REFRESH, 1), (ENDDELAY, 0)] {
            port.reads(of(register, which), wanted, "after the reset")?;
        }
    }
    (0..4).try_for_each(|channel| port.reads(PSEL + 4 * channel, u32::MAX, "no pin"))
}

/// The choice: 0, and counted.
fn outside(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.values(SIZE / 2 - 1, &[50 << 8]);
    port.writes(PTR, RAM + SIZE as u32 - 1)?;
    port.plays(0)?;
    port.gives(
        &[50, 50],
        "the low half of the value is there, and the high one is 0",
    )?;
    let strays = port.block.pulses.strays();
    held(strays == 1, || format!("{strays} bytes are counted"))
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/nrf52833-pwm-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
