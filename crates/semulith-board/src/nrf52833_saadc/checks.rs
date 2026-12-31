//! The contract checks of the analog-to-digital converter, realized (`MCU-NRF52833.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::nrf52_bus`] has the rules that all devices of the chip share, and
//! [`wrong`] has the converters that each break one of the contract's obligations.
//!
//! Where the product specification leaves a point open, the examination holds the model to its own choice, which is
//! not a fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::nrf52_bus::tests::Fault;
use crate::nrf52_bus::INTEN;

mod wrong;
use wrong::{Port, Wrong, BLANK, RAM};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-SAADC-MAP-POS",
        obligation: "OB-SAADC-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-SAADC-MAP-NEG",
        obligation: "OB-SAADC-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-SAADC-TASK-POS",
        obligation: "OB-SAADC-TASK",
        evidence: Evidence::Keeps(task),
    },
    ContractCheck {
        id: "CHK-SAADC-TASK-NEG",
        obligation: "OB-SAADC-TASK",
        evidence: Evidence::Refuses(task, Wrong::Bus(Fault::TasksStandStill)),
    },
    ContractCheck {
        id: "CHK-SAADC-TASK-OTHER-POS",
        obligation: "OB-SAADC-TASK-OTHER",
        evidence: Evidence::Keeps(task_other),
    },
    ContractCheck {
        id: "CHK-SAADC-TASK-OTHER-NEG",
        obligation: "OB-SAADC-TASK-OTHER",
        evidence: Evidence::Refuses(task_other, Wrong::Bus(Fault::AnyValueStarts)),
    },
    ContractCheck {
        id: "CHK-SAADC-TASK-READ-POS",
        obligation: "OB-SAADC-TASK-READ",
        evidence: Evidence::Keeps(task_read),
    },
    ContractCheck {
        id: "CHK-SAADC-TASK-READ-NEG",
        obligation: "OB-SAADC-TASK-READ",
        evidence: Evidence::Refuses(task_read, Wrong::Bus(Fault::TasksReadOne)),
    },
    ContractCheck {
        id: "CHK-SAADC-EVENT-POS",
        obligation: "OB-SAADC-EVENT",
        evidence: Evidence::Keeps(event),
    },
    ContractCheck {
        id: "CHK-SAADC-EVENT-NEG",
        obligation: "OB-SAADC-EVENT",
        evidence: Evidence::Refuses(event, Wrong::Bus(Fault::EventsFade)),
    },
    ContractCheck {
        id: "CHK-SAADC-EVENT-OTHER-POS",
        obligation: "OB-SAADC-EVENT-OTHER",
        evidence: Evidence::Keeps(event_other),
    },
    ContractCheck {
        id: "CHK-SAADC-EVENT-OTHER-NEG",
        obligation: "OB-SAADC-EVENT-OTHER",
        evidence: Evidence::Refuses(event_other, Wrong::Bus(Fault::AnyValueClears)),
    },
    ContractCheck {
        id: "CHK-SAADC-EVENT-AGAIN-POS",
        obligation: "OB-SAADC-EVENT-AGAIN",
        evidence: Evidence::Keeps(event_again),
    },
    ContractCheck {
        id: "CHK-SAADC-EVENT-AGAIN-NEG",
        obligation: "OB-SAADC-EVENT-AGAIN",
        evidence: Evidence::Refuses(event_again, Wrong::Bus(Fault::KeptEventsAreSilent)),
    },
    ContractCheck {
        id: "CHK-SAADC-INTERRUPT-POS",
        obligation: "OB-SAADC-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-SAADC-INTERRUPT-NEG",
        obligation: "OB-SAADC-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::Bus(Fault::EveryEventInterrupts)),
    },
    ContractCheck {
        id: "CHK-SAADC-INTERRUPT-END-POS",
        obligation: "OB-SAADC-INTERRUPT-END",
        evidence: Evidence::Keeps(interrupt_end),
    },
    ContractCheck {
        id: "CHK-SAADC-INTERRUPT-END-NEG",
        obligation: "OB-SAADC-INTERRUPT-END",
        evidence: Evidence::Refuses(interrupt_end, Wrong::Bus(Fault::InterruptsLinger)),
    },
    ContractCheck {
        id: "CHK-SAADC-ENABLE-POS",
        obligation: "OB-SAADC-ENABLE",
        evidence: Evidence::Keeps(enable),
    },
    ContractCheck {
        id: "CHK-SAADC-ENABLE-NEG",
        obligation: "OB-SAADC-ENABLE",
        evidence: Evidence::Refuses(enable, Wrong::Bus(Fault::SetWritesAll)),
    },
    ContractCheck {
        id: "CHK-SAADC-ENABLE-READ-POS",
        obligation: "OB-SAADC-ENABLE-READ",
        evidence: Evidence::Keeps(enable_read),
    },
    ContractCheck {
        id: "CHK-SAADC-ENABLE-READ-NEG",
        obligation: "OB-SAADC-ENABLE-READ",
        evidence: Evidence::Refuses(enable_read, Wrong::Bus(Fault::EnabledReadsZero)),
    },
    ContractCheck {
        id: "CHK-SAADC-ACCESS-OTHER-POS",
        obligation: "OB-SAADC-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-SAADC-ACCESS-OTHER-NEG",
        obligation: "OB-SAADC-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-SAADC-RESERVED-POS",
        obligation: "OB-SAADC-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-SAADC-RESERVED-NEG",
        obligation: "OB-SAADC-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-SAADC-RESERVED-BITS-POS",
        obligation: "OB-SAADC-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-SAADC-RESERVED-BITS-NEG",
        obligation: "OB-SAADC-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-SAADC-READ-ONLY-POS",
        obligation: "OB-SAADC-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-SAADC-READ-ONLY-NEG",
        obligation: "OB-SAADC-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-SAADC-SWITCH-POS",
        obligation: "OB-SAADC-SWITCH",
        evidence: Evidence::Keeps(switch),
    },
    ContractCheck {
        id: "CHK-SAADC-SWITCH-NEG",
        obligation: "OB-SAADC-SWITCH",
        evidence: Evidence::Refuses(switch, Wrong::IsAlwaysOn),
    },
    ContractCheck {
        id: "CHK-SAADC-SWITCH-TASKS-POS",
        obligation: "OB-SAADC-SWITCH-TASKS",
        evidence: Evidence::Keeps(switch_tasks),
    },
    ContractCheck {
        id: "CHK-SAADC-SWITCH-TASKS-NEG",
        obligation: "OB-SAADC-SWITCH-TASKS",
        evidence: Evidence::Refuses(switch_tasks, Wrong::TasksWaitForTheSwitch),
    },
    ContractCheck {
        id: "CHK-SAADC-SWITCH-BUSY-POS",
        obligation: "OB-SAADC-SWITCH-BUSY",
        evidence: Evidence::Keeps(switch_busy),
    },
    ContractCheck {
        id: "CHK-SAADC-SWITCH-BUSY-NEG",
        obligation: "OB-SAADC-SWITCH-BUSY",
        evidence: Evidence::Refuses(switch_busy, Wrong::WorkOutlivesTheSwitch),
    },
    ContractCheck {
        id: "CHK-SAADC-START-POS",
        obligation: "OB-SAADC-START",
        evidence: Evidence::Keeps(start),
    },
    ContractCheck {
        id: "CHK-SAADC-START-NEG",
        obligation: "OB-SAADC-START",
        evidence: Evidence::Refuses(start, Wrong::StartKeepsTheOldBuffer),
    },
    ContractCheck {
        id: "CHK-SAADC-START-TIME-POS",
        obligation: "OB-SAADC-START-TIME",
        evidence: Evidence::Keeps(start_time),
    },
    ContractCheck {
        id: "CHK-SAADC-START-TIME-NEG",
        obligation: "OB-SAADC-START-TIME",
        evidence: Evidence::Refuses(start_time, Wrong::StartedComesLater),
    },
    ContractCheck {
        id: "CHK-SAADC-START-NEXT-POS",
        obligation: "OB-SAADC-START-NEXT",
        evidence: Evidence::Keeps(start_next),
    },
    ContractCheck {
        id: "CHK-SAADC-START-NEXT-NEG",
        obligation: "OB-SAADC-START-NEXT",
        evidence: Evidence::Refuses(start_next, Wrong::NextBufferCountsAtOnce),
    },
    ContractCheck {
        id: "CHK-SAADC-START-AGAIN-POS",
        obligation: "OB-SAADC-START-AGAIN",
        evidence: Evidence::Keeps(start_again),
    },
    ContractCheck {
        id: "CHK-SAADC-START-AGAIN-NEG",
        obligation: "OB-SAADC-START-AGAIN",
        evidence: Evidence::Refuses(start_again, Wrong::StartWaitsForTheBuffer),
    },
    ContractCheck {
        id: "CHK-SAADC-CHANNEL-POS",
        obligation: "OB-SAADC-CHANNEL",
        evidence: Evidence::Keeps(channel),
    },
    ContractCheck {
        id: "CHK-SAADC-CHANNEL-NEG",
        obligation: "OB-SAADC-CHANNEL",
        evidence: Evidence::Refuses(channel, Wrong::EveryChannelIsThere),
    },
    ContractCheck {
        id: "CHK-SAADC-ORDER-POS",
        obligation: "OB-SAADC-ORDER",
        evidence: Evidence::Keeps(order),
    },
    ContractCheck {
        id: "CHK-SAADC-ORDER-NEG",
        obligation: "OB-SAADC-ORDER",
        evidence: Evidence::Refuses(order, Wrong::HighestChannelFirst),
    },
    ContractCheck {
        id: "CHK-SAADC-SAMPLE-IDLE-POS",
        obligation: "OB-SAADC-SAMPLE-IDLE",
        evidence: Evidence::Keeps(sample_idle),
    },
    ContractCheck {
        id: "CHK-SAADC-SAMPLE-IDLE-NEG",
        obligation: "OB-SAADC-SAMPLE-IDLE",
        evidence: Evidence::Refuses(sample_idle, Wrong::SamplesWithoutABuffer),
    },
    ContractCheck {
        id: "CHK-SAADC-SAMPLE-BUSY-POS",
        obligation: "OB-SAADC-SAMPLE-BUSY",
        evidence: Evidence::Keeps(sample_busy),
    },
    ContractCheck {
        id: "CHK-SAADC-SAMPLE-BUSY-NEG",
        obligation: "OB-SAADC-SAMPLE-BUSY",
        evidence: Evidence::Refuses(sample_busy, Wrong::SampleWaitsForTheLast),
    },
    ContractCheck {
        id: "CHK-SAADC-LISTEN-POS",
        obligation: "OB-SAADC-LISTEN",
        evidence: Evidence::Keeps(listen),
    },
    ContractCheck {
        id: "CHK-SAADC-LISTEN-NEG",
        obligation: "OB-SAADC-LISTEN",
        evidence: Evidence::Refuses(listen, Wrong::ListensForThreeMicroseconds),
    },
    ContractCheck {
        id: "CHK-SAADC-CONVERSION-TIME-POS",
        obligation: "OB-SAADC-CONVERSION-TIME",
        evidence: Evidence::Keeps(conversion_time),
    },
    ContractCheck {
        id: "CHK-SAADC-CONVERSION-TIME-NEG",
        obligation: "OB-SAADC-CONVERSION-TIME",
        evidence: Evidence::Refuses(conversion_time, Wrong::ConvertsInAMicrosecond),
    },
    ContractCheck {
        id: "CHK-SAADC-SETTINGS-WHEN-POS",
        obligation: "OB-SAADC-SETTINGS-WHEN",
        evidence: Evidence::Keeps(settings_when),
    },
    ContractCheck {
        id: "CHK-SAADC-SETTINGS-WHEN-NEG",
        obligation: "OB-SAADC-SETTINGS-WHEN",
        evidence: Evidence::Refuses(settings_when, Wrong::ReadsAtTheBeginning),
    },
    ContractCheck {
        id: "CHK-SAADC-SETTING-OTHER-POS",
        obligation: "OB-SAADC-SETTING-OTHER",
        evidence: Evidence::Keeps(setting_other),
    },
    ContractCheck {
        id: "CHK-SAADC-SETTING-OTHER-NEG",
        obligation: "OB-SAADC-SETTING-OTHER",
        evidence: Evidence::Refuses(setting_other, Wrong::OtherValuesAreLikeZero),
    },
    ContractCheck {
        id: "CHK-SAADC-INPUT-POS",
        obligation: "OB-SAADC-INPUT",
        evidence: Evidence::Keeps(input),
    },
    ContractCheck {
        id: "CHK-SAADC-INPUT-NEG",
        obligation: "OB-SAADC-INPUT",
        evidence: Evidence::Refuses(input, Wrong::InputsAreShifted),
    },
    ContractCheck {
        id: "CHK-SAADC-SINGLE-POS",
        obligation: "OB-SAADC-SINGLE",
        evidence: Evidence::Keeps(single),
    },
    ContractCheck {
        id: "CHK-SAADC-SINGLE-NEG",
        obligation: "OB-SAADC-SINGLE",
        evidence: Evidence::Refuses(single, Wrong::NegativeInputAlwaysCounts),
    },
    ContractCheck {
        id: "CHK-SAADC-DIFFERENCE-POS",
        obligation: "OB-SAADC-DIFFERENCE",
        evidence: Evidence::Keeps(difference),
    },
    ContractCheck {
        id: "CHK-SAADC-DIFFERENCE-NEG",
        obligation: "OB-SAADC-DIFFERENCE",
        evidence: Evidence::Refuses(difference, Wrong::DifferenceIsTurned),
    },
    ContractCheck {
        id: "CHK-SAADC-LADDER-POS",
        obligation: "OB-SAADC-LADDER",
        evidence: Evidence::Keeps(ladder),
    },
    ContractCheck {
        id: "CHK-SAADC-LADDER-NEG",
        obligation: "OB-SAADC-LADDER",
        evidence: Evidence::Refuses(ladder, Wrong::LadderIsMissing),
    },
    ContractCheck {
        id: "CHK-SAADC-LADDER-DRIVEN-POS",
        obligation: "OB-SAADC-LADDER-DRIVEN",
        evidence: Evidence::Keeps(ladder_driven),
    },
    ContractCheck {
        id: "CHK-SAADC-LADDER-DRIVEN-NEG",
        obligation: "OB-SAADC-LADDER-DRIVEN",
        evidence: Evidence::Refuses(ladder_driven, Wrong::LadderWeighsOnThePin),
    },
    ContractCheck {
        id: "CHK-SAADC-LOOSE-POS",
        obligation: "OB-SAADC-LOOSE",
        evidence: Evidence::Keeps(loose),
    },
    ContractCheck {
        id: "CHK-SAADC-LOOSE-NEG",
        obligation: "OB-SAADC-LOOSE",
        evidence: Evidence::Refuses(loose, Wrong::LooseInputsAreHigh),
    },
    ContractCheck {
        id: "CHK-SAADC-FORMULA-POS",
        obligation: "OB-SAADC-FORMULA",
        evidence: Evidence::Keeps(formula),
    },
    ContractCheck {
        id: "CHK-SAADC-FORMULA-NEG",
        obligation: "OB-SAADC-FORMULA",
        evidence: Evidence::Refuses(formula, Wrong::ScaleIsShort),
    },
    ContractCheck {
        id: "CHK-SAADC-GAIN-POS",
        obligation: "OB-SAADC-GAIN",
        evidence: Evidence::Keeps(gain),
    },
    ContractCheck {
        id: "CHK-SAADC-GAIN-NEG",
        obligation: "OB-SAADC-GAIN",
        evidence: Evidence::Refuses(gain, Wrong::GainsAreTurned),
    },
    ContractCheck {
        id: "CHK-SAADC-REFERENCE-POS",
        obligation: "OB-SAADC-REFERENCE",
        evidence: Evidence::Keeps(reference),
    },
    ContractCheck {
        id: "CHK-SAADC-REFERENCE-NEG",
        obligation: "OB-SAADC-REFERENCE",
        evidence: Evidence::Refuses(reference, Wrong::ReferencesExchanged),
    },
    ContractCheck {
        id: "CHK-SAADC-RESOLUTION-POS",
        obligation: "OB-SAADC-RESOLUTION",
        evidence: Evidence::Keeps(resolution),
    },
    ContractCheck {
        id: "CHK-SAADC-RESOLUTION-NEG",
        obligation: "OB-SAADC-RESOLUTION",
        evidence: Evidence::Refuses(resolution, Wrong::TenBitsAlways),
    },
    ContractCheck {
        id: "CHK-SAADC-DIFFERENCE-BITS-POS",
        obligation: "OB-SAADC-DIFFERENCE-BITS",
        evidence: Evidence::Keeps(difference_bits),
    },
    ContractCheck {
        id: "CHK-SAADC-DIFFERENCE-BITS-NEG",
        obligation: "OB-SAADC-DIFFERENCE-BITS",
        evidence: Evidence::Refuses(difference_bits, Wrong::SignIsOneMore),
    },
    ContractCheck {
        id: "CHK-SAADC-EXACT-POS",
        obligation: "OB-SAADC-EXACT",
        evidence: Evidence::Keeps(exact),
    },
    ContractCheck {
        id: "CHK-SAADC-EXACT-NEG",
        obligation: "OB-SAADC-EXACT",
        evidence: Evidence::Refuses(exact, Wrong::HasAnOffset),
    },
    ContractCheck {
        id: "CHK-SAADC-ROUND-POS",
        obligation: "OB-SAADC-ROUND",
        evidence: Evidence::Keeps(round),
    },
    ContractCheck {
        id: "CHK-SAADC-ROUND-NEG",
        obligation: "OB-SAADC-ROUND",
        evidence: Evidence::Refuses(round, Wrong::RoundsToTheNearest),
    },
    ContractCheck {
        id: "CHK-SAADC-RANGE-POS",
        obligation: "OB-SAADC-RANGE",
        evidence: Evidence::Keeps(range),
    },
    ContractCheck {
        id: "CHK-SAADC-RANGE-NEG",
        obligation: "OB-SAADC-RANGE",
        evidence: Evidence::Refuses(range, Wrong::RangeWrapsAround),
    },
    ContractCheck {
        id: "CHK-SAADC-STORE-POS",
        obligation: "OB-SAADC-STORE",
        evidence: Evidence::Keeps(store),
    },
    ContractCheck {
        id: "CHK-SAADC-STORE-NEG",
        obligation: "OB-SAADC-STORE",
        evidence: Evidence::Refuses(store, Wrong::HighByteFirst),
    },
    ContractCheck {
        id: "CHK-SAADC-PLACE-POS",
        obligation: "OB-SAADC-PLACE",
        evidence: Evidence::Keeps(place),
    },
    ContractCheck {
        id: "CHK-SAADC-PLACE-NEG",
        obligation: "OB-SAADC-PLACE",
        evidence: Evidence::Refuses(place, Wrong::EachResultHasAWord),
    },
    ContractCheck {
        id: "CHK-SAADC-DONE-POS",
        obligation: "OB-SAADC-DONE",
        evidence: Evidence::Keeps(done),
    },
    ContractCheck {
        id: "CHK-SAADC-DONE-NEG",
        obligation: "OB-SAADC-DONE",
        evidence: Evidence::Refuses(done, Wrong::DoneComesWithTheResult),
    },
    ContractCheck {
        id: "CHK-SAADC-END-POS",
        obligation: "OB-SAADC-END",
        evidence: Evidence::Keeps(end),
    },
    ContractCheck {
        id: "CHK-SAADC-END-NEG",
        obligation: "OB-SAADC-END",
        evidence: Evidence::Refuses(end, Wrong::EndComesWithEachResult),
    },
    ContractCheck {
        id: "CHK-SAADC-END-WITHIN-POS",
        obligation: "OB-SAADC-END-WITHIN",
        evidence: Evidence::Keeps(end_within),
    },
    ContractCheck {
        id: "CHK-SAADC-END-WITHIN-NEG",
        obligation: "OB-SAADC-END-WITHIN",
        evidence: Evidence::Refuses(end_within, Wrong::RoundGoesOn),
    },
    ContractCheck {
        id: "CHK-SAADC-EMPTY-POS",
        obligation: "OB-SAADC-EMPTY",
        evidence: Evidence::Keeps(empty),
    },
    ContractCheck {
        id: "CHK-SAADC-EMPTY-NEG",
        obligation: "OB-SAADC-EMPTY",
        evidence: Evidence::Refuses(empty, Wrong::EmptyNeverEnds),
    },
    ContractCheck {
        id: "CHK-SAADC-AMOUNT-POS",
        obligation: "OB-SAADC-AMOUNT",
        evidence: Evidence::Keeps(amount),
    },
    ContractCheck {
        id: "CHK-SAADC-AMOUNT-NEG",
        obligation: "OB-SAADC-AMOUNT",
        evidence: Evidence::Refuses(amount, Wrong::AmountCountsBytes),
    },
    ContractCheck {
        id: "CHK-SAADC-AMOUNT-WHEN-POS",
        obligation: "OB-SAADC-AMOUNT-WHEN",
        evidence: Evidence::Keeps(amount_when),
    },
    ContractCheck {
        id: "CHK-SAADC-AMOUNT-WHEN-NEG",
        obligation: "OB-SAADC-AMOUNT-WHEN",
        evidence: Evidence::Refuses(amount_when, Wrong::AmountFollowsTheBuffer),
    },
    ContractCheck {
        id: "CHK-SAADC-AVERAGE-POS",
        obligation: "OB-SAADC-AVERAGE",
        evidence: Evidence::Keeps(average),
    },
    ContractCheck {
        id: "CHK-SAADC-AVERAGE-NEG",
        obligation: "OB-SAADC-AVERAGE",
        evidence: Evidence::Refuses(average, Wrong::ResultIsTheLastOne),
    },
    ContractCheck {
        id: "CHK-SAADC-AVERAGE-CHANNELS-POS",
        obligation: "OB-SAADC-AVERAGE-CHANNELS",
        evidence: Evidence::Keeps(average_channels),
    },
    ContractCheck {
        id: "CHK-SAADC-AVERAGE-CHANNELS-NEG",
        obligation: "OB-SAADC-AVERAGE-CHANNELS",
        evidence: Evidence::Refuses(average_channels, Wrong::EachChannelHasItsOwnAverage),
    },
    ContractCheck {
        id: "CHK-SAADC-AVERAGE-ROUND-POS",
        obligation: "OB-SAADC-AVERAGE-ROUND",
        evidence: Evidence::Keeps(average_round),
    },
    ContractCheck {
        id: "CHK-SAADC-AVERAGE-ROUND-NEG",
        obligation: "OB-SAADC-AVERAGE-ROUND",
        evidence: Evidence::Refuses(average_round, Wrong::AverageIsRoundedUp),
    },
    ContractCheck {
        id: "CHK-SAADC-BURST-POS",
        obligation: "OB-SAADC-BURST",
        evidence: Evidence::Keeps(burst),
    },
    ContractCheck {
        id: "CHK-SAADC-BURST-NEG",
        obligation: "OB-SAADC-BURST",
        evidence: Evidence::Refuses(burst, Wrong::BurstIsIgnored),
    },
    ContractCheck {
        id: "CHK-SAADC-LIMIT-POS",
        obligation: "OB-SAADC-LIMIT",
        evidence: Evidence::Keeps(limit),
    },
    ContractCheck {
        id: "CHK-SAADC-LIMIT-NEG",
        obligation: "OB-SAADC-LIMIT",
        evidence: Evidence::Refuses(limit, Wrong::LimitItselfIsInside),
    },
    ContractCheck {
        id: "CHK-SAADC-LIMIT-AVERAGE-POS",
        obligation: "OB-SAADC-LIMIT-AVERAGE",
        evidence: Evidence::Keeps(limit_average),
    },
    ContractCheck {
        id: "CHK-SAADC-LIMIT-AVERAGE-NEG",
        obligation: "OB-SAADC-LIMIT-AVERAGE",
        evidence: Evidence::Refuses(limit_average, Wrong::LimitsSeeEachPart),
    },
    ContractCheck {
        id: "CHK-SAADC-STOP-POS",
        obligation: "OB-SAADC-STOP",
        evidence: Evidence::Keeps(stop),
    },
    ContractCheck {
        id: "CHK-SAADC-STOP-NEG",
        obligation: "OB-SAADC-STOP",
        evidence: Evidence::Refuses(stop, Wrong::StopLetsItFinish),
    },
    ContractCheck {
        id: "CHK-SAADC-STOP-IDLE-POS",
        obligation: "OB-SAADC-STOP-IDLE",
        evidence: Evidence::Keeps(stop_idle),
    },
    ContractCheck {
        id: "CHK-SAADC-STOP-IDLE-NEG",
        obligation: "OB-SAADC-STOP-IDLE",
        evidence: Evidence::Refuses(stop_idle, Wrong::IdleStopIsSilent),
    },
    ContractCheck {
        id: "CHK-SAADC-TIMER-POS",
        obligation: "OB-SAADC-TIMER",
        evidence: Evidence::Keeps(timer),
    },
    ContractCheck {
        id: "CHK-SAADC-TIMER-NEG",
        obligation: "OB-SAADC-TIMER",
        evidence: Evidence::Refuses(timer, Wrong::TimerIsSlow),
    },
    ContractCheck {
        id: "CHK-SAADC-TIMER-FIRST-POS",
        obligation: "OB-SAADC-TIMER-FIRST",
        evidence: Evidence::Keeps(timer_first),
    },
    ContractCheck {
        id: "CHK-SAADC-TIMER-FIRST-NEG",
        obligation: "OB-SAADC-TIMER-FIRST",
        evidence: Evidence::Refuses(timer_first, Wrong::TimerBeginsAtOnce),
    },
    ContractCheck {
        id: "CHK-SAADC-TIMER-FULL-POS",
        obligation: "OB-SAADC-TIMER-FULL",
        evidence: Evidence::Keeps(timer_full),
    },
    ContractCheck {
        id: "CHK-SAADC-TIMER-FULL-NEG",
        obligation: "OB-SAADC-TIMER-FULL",
        evidence: Evidence::Refuses(timer_full, Wrong::TimerEndsWithTheBuffer),
    },
    ContractCheck {
        id: "CHK-SAADC-TIMER-TASK-POS",
        obligation: "OB-SAADC-TIMER-TASK",
        evidence: Evidence::Keeps(timer_task),
    },
    ContractCheck {
        id: "CHK-SAADC-TIMER-TASK-NEG",
        obligation: "OB-SAADC-TIMER-TASK",
        evidence: Evidence::Refuses(timer_task, Wrong::TimerTakesTheTaskAway),
    },
    ContractCheck {
        id: "CHK-SAADC-TIMER-SHORT-POS",
        obligation: "OB-SAADC-TIMER-SHORT",
        evidence: Evidence::Keeps(timer_short),
    },
    ContractCheck {
        id: "CHK-SAADC-TIMER-SHORT-NEG",
        obligation: "OB-SAADC-TIMER-SHORT",
        evidence: Evidence::Refuses(timer_short, Wrong::TimerRunsFaster),
    },
    ContractCheck {
        id: "CHK-SAADC-CALIBRATE-POS",
        obligation: "OB-SAADC-CALIBRATE",
        evidence: Evidence::Keeps(calibrate),
    },
    ContractCheck {
        id: "CHK-SAADC-CALIBRATE-NEG",
        obligation: "OB-SAADC-CALIBRATE",
        evidence: Evidence::Refuses(calibrate, Wrong::CalibrationIsSilent),
    },
    ContractCheck {
        id: "CHK-SAADC-CALIBRATE-TIME-POS",
        obligation: "OB-SAADC-CALIBRATE-TIME",
        evidence: Evidence::Keeps(calibrate_time),
    },
    ContractCheck {
        id: "CHK-SAADC-CALIBRATE-TIME-NEG",
        obligation: "OB-SAADC-CALIBRATE-TIME",
        evidence: Evidence::Refuses(calibrate_time, Wrong::CalibratesAtOnce),
    },
    ContractCheck {
        id: "CHK-SAADC-CALIBRATE-BUSY-POS",
        obligation: "OB-SAADC-CALIBRATE-BUSY",
        evidence: Evidence::Keeps(calibrate_busy),
    },
    ContractCheck {
        id: "CHK-SAADC-CALIBRATE-BUSY-NEG",
        obligation: "OB-SAADC-CALIBRATE-BUSY",
        evidence: Evidence::Refuses(calibrate_busy, Wrong::CalibrationTakesOver),
    },
    ContractCheck {
        id: "CHK-SAADC-STATUS-POS",
        obligation: "OB-SAADC-STATUS",
        evidence: Evidence::Keeps(status),
    },
    ContractCheck {
        id: "CHK-SAADC-STATUS-NEG",
        obligation: "OB-SAADC-STATUS",
        evidence: Evidence::Refuses(status, Wrong::StatusSaysOn),
    },
    ContractCheck {
        id: "CHK-SAADC-STATUS-CALIBRATE-POS",
        obligation: "OB-SAADC-STATUS-CALIBRATE",
        evidence: Evidence::Keeps(status_calibrate),
    },
    ContractCheck {
        id: "CHK-SAADC-STATUS-CALIBRATE-NEG",
        obligation: "OB-SAADC-STATUS-CALIBRATE",
        evidence: Evidence::Refuses(status_calibrate, Wrong::CalibrationLooksReady),
    },
    ContractCheck {
        id: "CHK-SAADC-OUTSIDE-POS",
        obligation: "OB-SAADC-OUTSIDE",
        evidence: Evidence::Keeps(outside),
    },
    ContractCheck {
        id: "CHK-SAADC-OUTSIDE-NEG",
        obligation: "OB-SAADC-OUTSIDE",
        evidence: Evidence::Refuses(outside, Wrong::OutsideWrapsAround),
    },
    ContractCheck {
        id: "CHK-SAADC-RESET-POS",
        obligation: "OB-SAADC-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-SAADC-RESET-NEG",
        obligation: "OB-SAADC-RESET",
        evidence: Evidence::Refuses(reset, Wrong::ChannelsSurvive),
    },
];

/// Cycles of the shortest conversion.
const CONVERSION: u64 = 80;
/// Longer than anything that goes on.
const LONG: u64 = 2_000;
/// The settings for a difference, with a range of 0.6 volts to both sides.
const DIFFERENCE: u32 = 0x0010_0500;
const BURST: u32 = 1 << 24;
const MAXCNT: u64 = RESULT_PTR + 4;
const AMOUNT: u64 = RESULT_PTR + 8;
/// A place in the memory where no result is.
const NOTHING: i16 = i16::from_le_bytes([BLANK; 2]);

/// Events as bits.
const fn bits(events: &[u32]) -> u32 {
    let (mut bits, mut n) = (0, 0);
    while n < events.len() {
        bits |= 1 << events[n];
        n += 1;
    }
    bits
}
/// What a result makes.
const RESULT: u32 = bits(&[DONE, RESULTDONE]);

fn of(register: u64, channel: u64) -> u64 {
    register + 16 * channel
}

impl Port {
    fn task(&mut self, task: u32) -> Result<(), String> {
        self.writes(4 * u64::from(task), 1)
    }

    fn waits(&mut self, cycles: u64) {
        self.block.advance(cycles);
    }

    fn volts(&mut self, pin: usize, microvolts: i32) {
        self.block.converter.set_pin(pin, Some(microvolts));
    }

    /// A buffer at this place, counted in results, is taken over.
    fn buffer(&mut self, place: u32, size: u32) -> Result<(), String> {
        self.writes(RESULT_PTR, RAM + 2 * place)?;
        self.writes(MAXCNT, size)?;
        self.task(START)
    }

    /// Each channel is converted once.
    fn samples(&mut self) -> Result<(), String> {
        self.task(SAMPLE)?;
        self.waits(LONG);
        Ok(())
    }

    /// The events since the last call are these and no others.
    fn saw(&mut self, wanted: u32, why: &str) -> Result<(), String> {
        let found = self.passed_on(0);
        held(found == wanted, || {
            format!("{why}: the events are {found:#x}, not {wanted:#x}")
        })
    }

    fn result(&self, place: usize) -> i16 {
        i16::from_le_bytes([
            self.block.memory[2 * place],
            self.block.memory[2 * place + 1],
        ])
    }

    /// The first results in the memory are these, and there is nothing behind them.
    fn has(&self, wanted: &[i16], why: &str) -> Result<(), String> {
        let found: Vec<_> = (0..=wanted.len()).map(|place| self.result(place)).collect();
        held(found == [wanted, &[NOTHING]].concat(), || {
            format!("{why}: {found:?} is in the memory, not {wanted:?}")
        })
    }

    /// One conversion with a buffer of its own.
    fn gives(&mut self, wanted: i16, why: &str) -> Result<(), String> {
        self.buffer(0, 1)?;
        self.samples()?;
        self.has(&[wanted], why)
    }

    /// Nothing happens until the last of these cycles, and then these events do.
    fn after(&mut self, cycles: u64, wanted: u32, why: &str) -> Result<(), String> {
        self.waits(cycles - 1);
        self.saw(0, why)?;
        self.waits(1);
        self.saw(wanted, why)
    }

    /// The timer has this value, and a new buffer begins.
    fn timed(&mut self, cc: u32, size: u32) -> Result<(), String> {
        self.task(STOP)?;
        self.writes(SAMPLERATE, 0x1000 | cc)?;
        self.buffer(0, size)?;
        self.passed_on(0);
        Ok(())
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
    let mut port = Port::started(wrong);
    let mut registers = vec![
        (INTEN, 0x15_5555),
        (RESOLUTION, 2),
        (OVERSAMPLE, 5),
        (SAMPLERATE, 0x1123),
        (RESULT_PTR, 0x2000_0013),
        (MAXCNT, 0x7ABC),
    ];
    for channel in 0..8 {
        let data = channel as u32 + 1;
        registers.extend([
            (of(PSELP, channel), data),
            (of(PSELN, channel), 9 - data),
            (of(CONFIG, channel), data << 8 & 0x700 | data & 3),
            (of(LIMIT, channel), data << 20 | data),
        ]);
    }
    for (offset, data) in &registers {
        port.writes(*offset, *data)?;
    }
    for (offset, data) in registers {
        port.reads(offset, data, "each one has its own")?;
    }
    port.reads(STATUS, 0, "nothing goes on")?;
    port.reads(ENABLE, 1, "it is on")
}

fn switch(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.gives(512, "it is on")?;
    port.passed_on(0);
    port.writes(ENABLE, 0)?;
    port.buffer(4, 1)?;
    port.samples()?;
    port.saw(0, "it is off")?;
    port.writes(ENABLE, 1)?;
    port.gives(512, "it is on again")
}

/// The choice: nothing.
fn switch_tasks(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::fresh(wrong);
    (START..=CALIBRATEOFFSET).try_for_each(|task| port.task(task))?;
    port.writes(ENABLE, 1)?;
    port.waits(LONG);
    port.saw(0, "no task has been kept")
}

/// The choice: the conversion is dropped, without an event.
fn switch_busy(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.task(SAMPLE)?;
    port.waits(40);
    port.writes(ENABLE, 0)?;
    port.reads(STATUS, 0, "nothing goes on")?;
    port.waits(LONG);
    port.writes(ENABLE, 1)?;
    port.samples()?;
    port.saw(0, "the buffer is gone too")?;
    port.has(&[], "no result")
}

fn start(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.buffer(0, 1)?;
    port.waits(16);
    port.saw(bits(&[STARTED]), "the buffer is taken over")?;
    port.samples()?;
    port.saw(RESULT | bits(&[END]), "it has room for one result")?;
    port.buffer(2, 2)?;
    port.samples()?;
    port.saw(RESULT | bits(&[STARTED]), "the next one has room for two")?;
    port.has(&[512], "the first buffer")?;
    held(port.result(2) == 512, || {
        "the second buffer is empty".into()
    })
}

/// The choice: at once.
fn start_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.task(START)?;
    port.saw(bits(&[STARTED]), "at once")
}

fn start_next(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(RESULT_PTR, RAM + 16)?;
    port.writes(MAXCNT, 1)?;
    port.samples()?;
    port.saw(RESULT, "the buffer in use has room for four")?;
    port.has(&[512], "and its own place")?;
    port.task(START)?;
    port.samples()?;
    port.saw(RESULT | bits(&[STARTED, END]), "the next one")?;
    held(port.result(8) == 512, || "it is somewhere else".into())
}

/// The choice: what goes on is dropped, and the new buffer begins.
fn start_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.samples()?;
    port.task(SAMPLE)?;
    port.waits(40);
    port.passed_on(0);
    port.buffer(8, 1)?;
    port.waits(LONG);
    port.saw(bits(&[STARTED]), "the conversion is dropped")?;
    port.samples()?;
    port.saw(RESULT | bits(&[END]), "one result is enough")?;
    held(port.result(8) == 512, || "the new buffer is empty".into())
}

fn channel(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(of(PSELP, 3), 4)?;
    port.writes(of(CONFIG, 3), 0)?;
    port.volts(3, 900_000);
    port.samples()?;
    port.has(&[512, 256], "two channels have an input")?;
    port.writes(PSELP, 0)?;
    port.samples()?;
    port.has(&[512, 256, 256], "and then one")
}

fn order(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (channel, input) in [(6, 1), (2, 2), (4, 3)] {
        port.writes(of(PSELP, channel), input + 1)?;
        port.volts(input as usize, 450_000 * input as i32);
    }
    port.samples()?;
    port.has(&[512, 256, 384, 128], "the channels 0, 2, 4 and 6")
}

/// The choice: nothing.
fn sample_idle(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::fresh(wrong);
    port.writes(PSELP, 1)?;
    port.writes(ENABLE, 1)?;
    port.samples()?;
    port.saw(0, "there was no start")?;
    port.gives(512, "a buffer")?;
    port.passed_on(0);
    port.samples()?;
    port.saw(0, "the buffer is full")
}

/// The choice: nothing.
fn sample_busy(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.task(SAMPLE)?;
    port.waits(40);
    port.samples()?;
    port.has(&[512], "one conversion")
}

fn listen(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (value, time) in [3, 5, 10, 15, 20, 40].into_iter().enumerate() {
        port.writes(CONFIG, (value as u32) << 16)?;
        port.buffer(0, 1)?;
        port.passed_on(0);
        port.task(SAMPLE)?;
        port.after(16 * (time + 2), RESULT | bits(&[END]), "microseconds")?;
    }
    Ok(())
}

/// The choice: 2 microseconds.
fn conversion_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.task(SAMPLE)?;
    port.after(CONVERSION, RESULT, "3 microseconds to listen, and 2 more")
}

/// The choice: they count when the channel has listened. Its time counts from the beginning.
fn settings_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (cycles, wanted) in [(47, 256), (48, 512)] {
        port.volts(0, 1_800_000);
        port.writes(CONFIG, 0)?;
        port.buffer(0, 1)?;
        port.task(SAMPLE)?;
        port.waits(cycles);
        port.volts(0, 900_000);
        port.writes(CONFIG, 5 << 16)?;
        port.waits(CONVERSION - cycles);
        port.has(&[wanted], "another voltage after so many cycles")?;
    }
    Ok(())
}

/// The choice: like the highest one that is named, and an input that nothing drives.
fn setting_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for value in [6, 7] {
        port.writes(CONFIG, value << 16)?;
        port.buffer(0, 1)?;
        port.passed_on(0);
        port.task(SAMPLE)?;
        port.after(42 * 16, RESULT | bits(&[END]), "40 microseconds to listen")?;
    }
    for value in 4..8 {
        port.writes(RESOLUTION, value)?;
        port.gives(8192, "14 bits")?;
    }
    port.writes(RESOLUTION, 1)?;
    port.writes(CONFIG, BURST)?;
    for value in 9..16 {
        port.writes(OVERSAMPLE, value)?;
        port.buffer(0, 1)?;
        port.passed_on(0);
        port.task(SAMPLE)?;
        port.waits(256 * CONVERSION - 1);
        port.saw(bits(&[DONE]), "256 conversions")?;
        port.waits(1);
        port.saw(RESULT | bits(&[END]), "and then the result")?;
    }
    port.writes(OVERSAMPLE, 0)?;
    for value in (10..32).filter(|value| *value != VDDH) {
        for (config, wanted) in [(0, 0), (2, 853)] {
            port.writes(PSELP, value)?;
            port.writes(CONFIG, config)?;
            port.gives(wanted, "nothing drives it")?;
        }
    }
    Ok(())
}

fn input(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.converter.set_supply(3_000_000, 5_000_000);
    for pin in 0..PINS {
        port.volts(pin, 300_000 * (pin as i32 + 1));
    }
    let pins = [85, 170, 256, 341, 426, 512, 597, 682];
    for (value, wanted) in (1..).zip(pins).chain([(9, 853), (13, 284)]) {
        port.writes(PSELP, value)?;
        port.writes(CONFIG, 0)?;
        port.gives(wanted, "a positive input")?;
        // Against 3 volts the difference has 9 bits and a sign.
        port.writes(PSELP, 9)?;
        port.writes(PSELN, value)?;
        port.writes(CONFIG, 1 << 20)?;
        let volts = [300, 600, 900, 1200, 1500, 1800, 2100, 2400, 3000, 1000];
        let volts = volts[if value == 13 { 9 } else { value as usize - 1 }];
        port.gives(((3000 - volts) * 512 / 3600) as i16, "a negative input")?;
    }
    Ok(())
}

fn single(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.volts(1, 900_000);
    port.writes(PSELN, 2)?;
    port.gives(512, "the ground")
}

fn difference(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.volts(1, 900_000);
    port.writes(PSELN, 2)?;
    port.writes(CONFIG, 1 << 20)?;
    port.gives(128, "0.9 volts")?;
    port.volts(1, 2_700_000);
    port.gives(-128, "-0.9 volts")
}

fn ladder(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    (0..PINS).for_each(|pin| port.block.converter.set_pin(pin, None));
    for (value, wanted, less) in [(1, 0, 426), (2, 853, 0), (3, 426, 213)] {
        port.writes(CONFIG, value)?;
        port.gives(wanted, "the positive input")?;
        port.writes(PSELP, 9)?;
        port.writes(PSELN, 1)?;
        port.writes(CONFIG, 1 << 20 | value << 4)?;
        port.gives(less, "the negative one, from 3 volts")?;
        port.writes(PSELP, 1)?;
    }
    Ok(())
}

/// The choice: not at all.
fn ladder_driven(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for value in 0..4 {
        port.writes(CONFIG, value)?;
        port.gives(512, "the pin has its own voltage")?;
    }
    Ok(())
}

/// The choice: 0 volts.
fn loose(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.converter.set_pin(0, None);
    port.gives(0, "nothing drives it")?;
    port.volts(1, 0);
    port.writes(PSELP, 2)?;
    port.writes(PSELN, 1)?;
    port.writes(CONFIG, DIFFERENCE)?;
    port.gives(0, "the negative input has no voltage either")
}

fn formula(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (microvolts, config, resolution, wanted) in [
        (1_800_000, 0, 1, 512),
        (900_000, 0, 2, 1024),
        (2_700_000, 0, 3, 12_288),
        (300_000, 5 << 8, 0, 128),
        (75_000, 7 << 8, 1, 512),
        (1_500_000, 2 << 8 | 1 << 12, 2, 2048),
    ] {
        port.volts(0, microvolts);
        port.writes(CONFIG, config)?;
        port.writes(RESOLUTION, resolution)?;
        port.gives(wanted, "voltage, gain, reference and bits")?;
    }
    Ok(())
}

fn gain(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.volts(0, 100_000);
    port.writes(RESOLUTION, 2)?;
    for (value, wanted) in (0..).zip([113, 136, 170, 227, 341, 682, 1365, 2730]) {
        port.writes(CONFIG, value << 8)?;
        port.gives(wanted, "0.1 volts of 0.6, times 4096, times the gain")?;
    }
    Ok(())
}

fn reference(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.volts(0, 450_000);
    for (supply, own, quarter) in [(3_000_000, 768, 614), (2_000_000, 768, 921)] {
        port.block.converter.set_supply(supply, supply);
        port.writes(CONFIG, 5 << 8)?;
        port.gives(own, "of 0.6 volts")?;
        port.writes(CONFIG, 5 << 8 | 1 << 12)?;
        port.gives(quarter, "of a quarter of the supply")?;
    }
    Ok(())
}

fn resolution(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (value, wanted) in (0..).zip([128, 512, 2048, 8192]) {
        port.writes(RESOLUTION, value)?;
        port.gives(wanted, "the half")?;
    }
    Ok(())
}

fn difference_bits(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.volts(1, 1_500_000);
    port.writes(PSELN, 2)?;
    port.writes(CONFIG, DIFFERENCE)?;
    for (value, wanted) in (0..).zip([64, 256, 1024, 4096]) {
        port.writes(RESOLUTION, value)?;
        port.gives(wanted, "the half of what is above 0")?;
    }
    Ok(())
}

/// The choice: not at all.
fn exact(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for _ in 0..20 {
        port.volts(0, 0);
        port.gives(0, "0 volts")?;
        port.volts(0, 1_800_000);
        port.gives(512, "the half")?;
    }
    Ok(())
}

/// The choice: down.
fn round(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.volts(0, 1_500_000);
    port.gives(426, "426.67")?;
    port.volts(1, 1_600_000);
    port.writes(PSELN, 2)?;
    port.writes(CONFIG, DIFFERENCE)?;
    port.gives(-86, "-85.33")
}

/// The choice: the lowest or the highest result.
fn range(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (value, highest) in (0..).zip([255, 1023, 4095, 16_383]) {
        port.writes(RESOLUTION, value)?;
        port.writes(CONFIG, 5 << 8)?;
        port.gives(highest, "three times the range")?;
        port.writes(CONFIG, DIFFERENCE)?;
        port.gives(highest / 2, "the same above the ground")?;
        port.writes(PSELP, 31)?;
        port.writes(PSELN, 1)?;
        port.gives(-highest / 2 - 1, "and below it")?;
        port.writes(PSELP, 1)?;
        port.writes(PSELN, 0)?;
    }
    Ok(())
}

fn store(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(RESOLUTION, 2)?;
    port.samples()?;
    port.volts(0, 900_000);
    port.writes(PSELN, 2)?;
    port.writes(CONFIG, 1 << 20)?;
    port.samples()?;
    let found = &port.block.memory[..4];
    held(found == [0x00, 0x08, 0x00, 0xFE], || {
        format!("2048 and -512 are {found:x?}")
    })
}

fn place(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(PSELP, 0)?;
    for (n, channel) in [1, 2, 5].into_iter().enumerate() {
        port.writes(of(PSELP, channel), n as u32 + 2)?;
        port.volts(n + 1, 450_000 * (n as i32 + 1));
    }
    port.buffer(0, 6)?;
    port.samples()?;
    port.volts(1, 1_800_000);
    port.samples()?;
    port.has(
        &[128, 256, 384, 512, 256, 384],
        "two rounds of three channels",
    )
}

fn done(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(OVERSAMPLE, 1)?;
    for _ in 0..2 {
        port.samples()?;
        port.saw(bits(&[DONE]), "a conversion")?;
        port.samples()?;
        port.saw(RESULT, "and the result")?;
    }
    Ok(())
}

fn end(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for wanted in [RESULT, RESULT, RESULT, RESULT | bits(&[END])] {
        port.samples()?;
        port.saw(wanted, "four results")?;
    }
    Ok(())
}

/// The choice: they are not converted.
fn end_within(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for channel in 1..4 {
        port.writes(of(PSELP, channel), 1)?;
        port.writes(of(CONFIG, channel), 0)?;
    }
    port.buffer(0, 2)?;
    port.passed_on(0);
    port.task(SAMPLE)?;
    port.waits(2 * CONVERSION);
    port.saw(RESULT | bits(&[END]), "the buffer is full")?;
    port.reads(STATUS, 0, "nothing goes on")?;
    port.waits(LONG);
    port.saw(0, "nothing comes behind it")
}

/// The choice: it is full with its start.
fn empty(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.buffer(0, 0)?;
    port.saw(bits(&[STARTED, END]), "at once")?;
    port.reads(AMOUNT, 0, "no result")?;
    port.samples()?;
    port.saw(0, "there is no room")
}

fn amount(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    (0..4).try_for_each(|_| port.samples())?;
    port.reads(AMOUNT, 4, "after END")?;
    port.buffer(0, 4)?;
    port.samples()?;
    port.samples()?;
    port.task(STOP)?;
    port.reads(AMOUNT, 2, "after STOPPED")
}

/// The choice: the number of the last buffer.
fn amount_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    (0..4).try_for_each(|_| port.samples())?;
    port.buffer(0, 4)?;
    port.reads(AMOUNT, 4, "after a start")?;
    port.samples()?;
    port.reads(AMOUNT, 4, "after a result")
}

fn average(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (value, count) in [(1, 2), (2, 4), (4, 16), (8, 256)] {
        port.writes(OVERSAMPLE, value)?;
        port.buffer(0, 1)?;
        port.passed_on(0);
        for n in 0..count {
            port.saw(if n == 0 { 0 } else { bits(&[DONE]) }, "it needs them all")?;
            port.volts(0, if n < count / 2 { 1_800_000 } else { 900_000 });
            port.samples()?;
        }
        port.saw(RESULT | bits(&[END]), "the last one")?;
        port.has(&[384], "the average of 512 and 256")?;
    }
    Ok(())
}

fn average_channels(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(of(PSELP, 1), 2)?;
    port.volts(1, 900_000);
    port.writes(OVERSAMPLE, 1)?;
    port.samples()?;
    port.has(&[384], "one average of both")
}

/// The choice: down.
fn average_round(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(OVERSAMPLE, 1)?;
    port.volts(0, 300_000);
    port.samples()?;
    port.volts(0, 303_000);
    port.samples()?;
    port.has(&[85], "85 and 86")?;
    // The same below the ground: -43 and -44.
    port.writes(PSELP, 31)?;
    port.writes(PSELN, 1)?;
    port.writes(CONFIG, 1 << 20)?;
    port.volts(0, 300_000);
    port.samples()?;
    port.volts(0, 306_000);
    port.samples()?;
    port.has(&[85, -44], "-43 and -44")
}

fn burst(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(OVERSAMPLE, 2)?;
    port.writes(CONFIG, BURST)?;
    port.writes(of(PSELP, 1), 2)?;
    port.writes(of(CONFIG, 1), BURST)?;
    port.volts(1, 900_000);
    port.buffer(0, 2)?;
    port.passed_on(0);
    port.task(SAMPLE)?;
    port.waits(4 * CONVERSION - 1);
    port.saw(bits(&[DONE]), "three of them")?;
    port.waits(1);
    port.saw(RESULT, "and the fourth")?;
    port.waits(4 * CONVERSION);
    port.saw(RESULT | bits(&[END]), "the other channel")?;
    port.has(&[512, 256], "each has its average")
}

fn limit(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(PSELP, 0)?;
    for channel in 0..8 {
        port.writes(of(PSELP, channel), 1)?;
        port.writes(of(CONFIG, channel), 0)?;
        port.writes(of(LIMIT, channel), 512 << 16 | 100)?;
        let (high, low) = (LIMITH + 2 * channel as u32, LIMITH + 2 * channel as u32 + 1);
        for (microvolts, wanted) in [
            (1_800_000, bits(&[high])),
            (1_799_000, 0),
            (3_000_000, bits(&[high])),
            (356_000, 0),
            (352_000, bits(&[low])),
            (0, bits(&[low])),
        ] {
            port.volts(0, microvolts);
            port.buffer(0, 2)?;
            port.passed_on(0);
            port.samples()?;
            port.saw(RESULT | wanted, "the limits 512 and 100")?;
        }
        port.writes(of(PSELP, channel), 0)?;
    }
    Ok(())
}

/// The choice: with the average.
fn limit_average(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(OVERSAMPLE, 1)?;
    port.writes(LIMIT, 600 << 16 | 300)?;
    port.volts(0, 2_400_000);
    port.samples()?;
    port.volts(0, 900_000);
    port.samples()?;
    port.saw(RESULT, "682 and 256 are 469 on average")?;
    port.has(&[469], "it is between the limits")
}

fn stop(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.task(SAMPLE)?;
    port.waits(40);
    port.task(STOP)?;
    port.saw(bits(&[STOPPED]), "it has stopped")?;
    port.waits(LONG);
    port.saw(0, "and nothing goes on")?;
    port.has(&[], "no result")?;
    port.timed(200, 8)?;
    port.waits(500);
    port.task(STOP)?;
    port.passed_on(0);
    port.waits(LONG);
    port.saw(0, "the timer stands")
}

/// The choice: at once.
fn stop_idle(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::fresh(wrong);
    port.writes(ENABLE, 1)?;
    port.task(STOP)?;
    port.saw(bits(&[STOPPED]), "nothing went on")
}

fn timer(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for cc in [200, 80, 1000] {
        port.timed(cc, 20)?;
        port.waits(u64::from(cc) + CONVERSION);
        port.passed_on(0);
        for _ in 0..8 {
            port.after(cc.into(), RESULT, "a sample in each period")?;
        }
    }
    Ok(())
}

/// The choice: after a period.
fn timer_first(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.timed(200, 8)?;
    port.after(200 + CONVERSION, RESULT, "the first period")
}

/// The choice: it goes on in its beat.
fn timer_full(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.timed(200, 1)?;
    port.after(
        200 + CONVERSION,
        RESULT | bits(&[END]),
        "the buffer is full",
    )?;
    port.waits(420);
    port.saw(0, "nothing is taken without a buffer")?;
    port.buffer(0, 4)?;
    port.passed_on(0);
    port.after(180, RESULT, "a sample at 800")
}

/// The choice: it takes a sample too.
fn timer_task(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.timed(400, 8)?;
    port.task(SAMPLE)?;
    port.after(CONVERSION, RESULT, "the task")?;
    port.after(400, RESULT, "and the timer")
}

/// The choice: like 80.
fn timer_short(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for cc in [0, 1, 40, 79] {
        port.timed(cc, 8)?;
        port.after(80 + CONVERSION, RESULT, "the first period")?;
        port.after(80, RESULT, "and the next")?;
    }
    Ok(())
}

fn calibrate(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.task(CALIBRATEOFFSET)?;
    port.waits(LONG);
    port.saw(bits(&[CALIBRATEDONE]), "it is done")?;
    port.samples()?;
    port.has(&[512], "the buffer is still there")
}

/// The choice: 42 microseconds.
fn calibrate_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.task(CALIBRATEOFFSET)?;
    port.after(
        42 * 16,
        bits(&[CALIBRATEDONE]),
        "as long as the longest conversion",
    )
}

/// The choice: the one that goes on is finished, and the other one does not begin.
fn calibrate_busy(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.task(SAMPLE)?;
    port.waits(40);
    port.task(CALIBRATEOFFSET)?;
    port.waits(LONG);
    port.saw(RESULT, "the conversion")?;
    port.task(CALIBRATEOFFSET)?;
    port.waits(40);
    port.samples()?;
    port.saw(bits(&[CALIBRATEDONE]), "the calibration")
}

fn status(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(STATUS, 0, "it waits for a task")?;
    port.task(SAMPLE)?;
    port.reads(STATUS, 1, "it listens")?;
    port.waits(CONVERSION - 1);
    port.reads(STATUS, 1, "it converts")?;
    port.waits(1);
    port.reads(STATUS, 0, "it is done")
}

/// The choice: 1.
fn status_calibrate(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.task(CALIBRATEOFFSET)?;
    port.reads(STATUS, 1, "something goes on")?;
    port.waits(LONG);
    port.reads(STATUS, 0, "it is done")
}

/// The choice: a result is lost there, and counted by its bytes.
fn outside(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.buffer(31, 2)?;
    port.passed_on(0);
    port.samples()?;
    port.samples()?;
    port.saw(RESULT | bits(&[END]), "the program sees nothing of it")?;
    port.reads(AMOUNT, 2, "both have been sent")?;
    held(port.result(31) == 512 && port.result(0) == NOTHING, || {
        format!(
            "{} at the end, and {} at the beginning",
            port.result(31),
            port.result(0)
        )
    })?;
    let strays = port.block.converter.strays();
    held(strays == 2, || format!("{strays} bytes are counted"))
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(PSELN, 5)?;
    port.writes(CONFIG, 0x700)?;
    port.writes(LIMIT, 1)?;
    port.writes(RESOLUTION, 3)?;
    port.writes(OVERSAMPLE, 0)?;
    port.writes(SAMPLERATE, 0x1100)?;
    port.writes(INTEN, 2)?;
    port.task(START)?;
    port.samples()?;
    port.block.reset();
    for (offset, wanted) in [
        (ENABLE, 0),
        (STATUS, 0),
        (INTEN, 0),
        (PSELP, 0),
        (PSELN, 0),
        (CONFIG, 0x0002_0000),
        (LIMIT, 0x7FFF_8000),
        (RESOLUTION, 1),
        (OVERSAMPLE, 0),
        (SAMPLERATE, 0),
        (RESULT_PTR, 0),
        (MAXCNT, 0),
        (AMOUNT, 0),
        (0x100, 0),
        (0x108, 0),
    ] {
        port.reads(offset, wanted, "after a reset")?;
    }
    port.passed_on(0);
    port.waits(LONG);
    port.saw(0, "nothing goes on")
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/nrf52833-saadc-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
