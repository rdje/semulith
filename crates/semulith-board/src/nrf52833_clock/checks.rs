//! The clock control's contract checks, realized (`MCU-NRF52833.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::nrf52_bus`] has the rules that all devices of the chip share, and
//! [`wrong`] has the clock controls that each break one of the contract's obligations.
//!
//! Where the product specification leaves a point open, the examination holds the model to its own choice, which is
//! not a fact about the chip: the first line of each says so.
//!
//! The crystal of the slow clock needs four million cycles. The examinations look at how many are left and then go on
//! near the end. The dossier's expected steps go through all of them.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::nrf52833_power::Waker;
use crate::nrf52_bus::tests::Fault;
use crate::nrf52_bus::{INTENCLR, INTENSET};
use Reset::{Lockup, Soft, Watchdog};

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-CLOCK-MAP-POS",
        obligation: "OB-CLOCK-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-CLOCK-MAP-NEG",
        obligation: "OB-CLOCK-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-CLOCK-TASK-POS",
        obligation: "OB-CLOCK-TASK",
        evidence: Evidence::Keeps(task),
    },
    ContractCheck {
        id: "CHK-CLOCK-TASK-NEG",
        obligation: "OB-CLOCK-TASK",
        evidence: Evidence::Refuses(task, Wrong::Bus(Fault::TasksStandStill)),
    },
    ContractCheck {
        id: "CHK-CLOCK-TASK-OTHER-POS",
        obligation: "OB-CLOCK-TASK-OTHER",
        evidence: Evidence::Keeps(task_other),
    },
    ContractCheck {
        id: "CHK-CLOCK-TASK-OTHER-NEG",
        obligation: "OB-CLOCK-TASK-OTHER",
        evidence: Evidence::Refuses(task_other, Wrong::Bus(Fault::AnyValueStarts)),
    },
    ContractCheck {
        id: "CHK-CLOCK-TASK-READ-POS",
        obligation: "OB-CLOCK-TASK-READ",
        evidence: Evidence::Keeps(task_read),
    },
    ContractCheck {
        id: "CHK-CLOCK-TASK-READ-NEG",
        obligation: "OB-CLOCK-TASK-READ",
        evidence: Evidence::Refuses(task_read, Wrong::Bus(Fault::TasksReadOne)),
    },
    ContractCheck {
        id: "CHK-CLOCK-EVENT-POS",
        obligation: "OB-CLOCK-EVENT",
        evidence: Evidence::Keeps(event),
    },
    ContractCheck {
        id: "CHK-CLOCK-EVENT-NEG",
        obligation: "OB-CLOCK-EVENT",
        evidence: Evidence::Refuses(event, Wrong::Bus(Fault::EventsFade)),
    },
    ContractCheck {
        id: "CHK-CLOCK-EVENT-OTHER-POS",
        obligation: "OB-CLOCK-EVENT-OTHER",
        evidence: Evidence::Keeps(event_other),
    },
    ContractCheck {
        id: "CHK-CLOCK-EVENT-OTHER-NEG",
        obligation: "OB-CLOCK-EVENT-OTHER",
        evidence: Evidence::Refuses(event_other, Wrong::Bus(Fault::AnyValueClears)),
    },
    ContractCheck {
        id: "CHK-CLOCK-EVENT-AGAIN-POS",
        obligation: "OB-CLOCK-EVENT-AGAIN",
        evidence: Evidence::Keeps(event_again),
    },
    ContractCheck {
        id: "CHK-CLOCK-EVENT-AGAIN-NEG",
        obligation: "OB-CLOCK-EVENT-AGAIN",
        evidence: Evidence::Refuses(event_again, Wrong::Bus(Fault::KeptEventsAreSilent)),
    },
    ContractCheck {
        id: "CHK-CLOCK-INTERRUPT-POS",
        obligation: "OB-CLOCK-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-CLOCK-INTERRUPT-NEG",
        obligation: "OB-CLOCK-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::Bus(Fault::EveryEventInterrupts)),
    },
    ContractCheck {
        id: "CHK-CLOCK-INTERRUPT-END-POS",
        obligation: "OB-CLOCK-INTERRUPT-END",
        evidence: Evidence::Keeps(interrupt_end),
    },
    ContractCheck {
        id: "CHK-CLOCK-INTERRUPT-END-NEG",
        obligation: "OB-CLOCK-INTERRUPT-END",
        evidence: Evidence::Refuses(interrupt_end, Wrong::Bus(Fault::InterruptsLinger)),
    },
    ContractCheck {
        id: "CHK-CLOCK-ENABLE-POS",
        obligation: "OB-CLOCK-ENABLE",
        evidence: Evidence::Keeps(enable),
    },
    ContractCheck {
        id: "CHK-CLOCK-ENABLE-NEG",
        obligation: "OB-CLOCK-ENABLE",
        evidence: Evidence::Refuses(enable, Wrong::Bus(Fault::SetWritesAll)),
    },
    ContractCheck {
        id: "CHK-CLOCK-ENABLE-READ-POS",
        obligation: "OB-CLOCK-ENABLE-READ",
        evidence: Evidence::Keeps(enable_read),
    },
    ContractCheck {
        id: "CHK-CLOCK-ENABLE-READ-NEG",
        obligation: "OB-CLOCK-ENABLE-READ",
        evidence: Evidence::Refuses(enable_read, Wrong::Bus(Fault::EnabledReadsZero)),
    },
    ContractCheck {
        id: "CHK-CLOCK-ACCESS-OTHER-POS",
        obligation: "OB-CLOCK-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-CLOCK-ACCESS-OTHER-NEG",
        obligation: "OB-CLOCK-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-CLOCK-RESERVED-POS",
        obligation: "OB-CLOCK-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-CLOCK-RESERVED-NEG",
        obligation: "OB-CLOCK-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-CLOCK-RESERVED-BITS-POS",
        obligation: "OB-CLOCK-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-CLOCK-RESERVED-BITS-NEG",
        obligation: "OB-CLOCK-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-CLOCK-READ-ONLY-POS",
        obligation: "OB-CLOCK-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-CLOCK-READ-ONLY-NEG",
        obligation: "OB-CLOCK-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-CLOCK-FAST-START-POS",
        obligation: "OB-CLOCK-FAST-START",
        evidence: Evidence::Keeps(fast_start),
    },
    ContractCheck {
        id: "CHK-CLOCK-FAST-START-NEG",
        obligation: "OB-CLOCK-FAST-START",
        evidence: Evidence::Refuses(fast_start, Wrong::StartsAtOnce),
    },
    ContractCheck {
        id: "CHK-CLOCK-FAST-POWER-UP-POS",
        obligation: "OB-CLOCK-FAST-POWER-UP",
        evidence: Evidence::Keeps(fast_power_up),
    },
    ContractCheck {
        id: "CHK-CLOCK-FAST-POWER-UP-NEG",
        obligation: "OB-CLOCK-FAST-POWER-UP",
        evidence: Evidence::Refuses(fast_power_up, Wrong::PowersUpAtOnce),
    },
    ContractCheck {
        id: "CHK-CLOCK-SETTLE-POS",
        obligation: "OB-CLOCK-SETTLE",
        evidence: Evidence::Keeps(settle),
    },
    ContractCheck {
        id: "CHK-CLOCK-SETTLE-NEG",
        obligation: "OB-CLOCK-SETTLE",
        evidence: Evidence::Refuses(settle, Wrong::SettlesInHalfTheTime),
    },
    ContractCheck {
        id: "CHK-CLOCK-SETTLE-ZERO-POS",
        obligation: "OB-CLOCK-SETTLE-ZERO",
        evidence: Evidence::Keeps(settle_zero),
    },
    ContractCheck {
        id: "CHK-CLOCK-SETTLE-ZERO-NEG",
        obligation: "OB-CLOCK-SETTLE-ZERO",
        evidence: Evidence::Refuses(settle_zero, Wrong::ZeroCountsAsOne),
    },
    ContractCheck {
        id: "CHK-CLOCK-SETTLE-LATE-POS",
        obligation: "OB-CLOCK-SETTLE-LATE",
        evidence: Evidence::Keeps(settle_late),
    },
    ContractCheck {
        id: "CHK-CLOCK-SETTLE-LATE-NEG",
        obligation: "OB-CLOCK-SETTLE-LATE",
        evidence: Evidence::Refuses(settle_late, Wrong::NewTimeCountsAtOnce),
    },
    ContractCheck {
        id: "CHK-CLOCK-FAST-STOP-POS",
        obligation: "OB-CLOCK-FAST-STOP",
        evidence: Evidence::Keeps(fast_stop),
    },
    ContractCheck {
        id: "CHK-CLOCK-FAST-STOP-NEG",
        obligation: "OB-CLOCK-FAST-STOP",
        evidence: Evidence::Refuses(fast_stop, Wrong::CrystalGoesOn),
    },
    ContractCheck {
        id: "CHK-CLOCK-START-AGAIN-POS",
        obligation: "OB-CLOCK-START-AGAIN",
        evidence: Evidence::Keeps(start_again),
    },
    ContractCheck {
        id: "CHK-CLOCK-START-AGAIN-NEG",
        obligation: "OB-CLOCK-START-AGAIN",
        evidence: Evidence::Refuses(start_again, Wrong::SecondStartIsSilent),
    },
    ContractCheck {
        id: "CHK-CLOCK-STOP-EARLY-POS",
        obligation: "OB-CLOCK-STOP-EARLY",
        evidence: Evidence::Keeps(stop_early),
    },
    ContractCheck {
        id: "CHK-CLOCK-STOP-EARLY-NEG",
        obligation: "OB-CLOCK-STOP-EARLY",
        evidence: Evidence::Refuses(stop_early, Wrong::EventAfterTheStop),
    },
    ContractCheck {
        id: "CHK-CLOCK-FAST-RUN-POS",
        obligation: "OB-CLOCK-FAST-RUN",
        evidence: Evidence::Keeps(fast_run),
    },
    ContractCheck {
        id: "CHK-CLOCK-FAST-RUN-NEG",
        obligation: "OB-CLOCK-FAST-RUN",
        evidence: Evidence::Refuses(fast_run, Wrong::RunWaitsForTheCrystal),
    },
    ContractCheck {
        id: "CHK-CLOCK-RUN-END-POS",
        obligation: "OB-CLOCK-RUN-END",
        evidence: Evidence::Keeps(run_end),
    },
    ContractCheck {
        id: "CHK-CLOCK-RUN-END-NEG",
        obligation: "OB-CLOCK-RUN-END",
        evidence: Evidence::Refuses(run_end, Wrong::RunStays),
    },
    ContractCheck {
        id: "CHK-CLOCK-FAST-STATE-POS",
        obligation: "OB-CLOCK-FAST-STATE",
        evidence: Evidence::Keeps(fast_state),
    },
    ContractCheck {
        id: "CHK-CLOCK-FAST-STATE-NEG",
        obligation: "OB-CLOCK-FAST-STATE",
        evidence: Evidence::Refuses(fast_state, Wrong::StateSaysInternal),
    },
    ContractCheck {
        id: "CHK-CLOCK-FAST-INTERNAL-POS",
        obligation: "OB-CLOCK-FAST-INTERNAL",
        evidence: Evidence::Keeps(fast_internal),
    },
    ContractCheck {
        id: "CHK-CLOCK-FAST-INTERNAL-NEG",
        obligation: "OB-CLOCK-FAST-INTERNAL",
        evidence: Evidence::Refuses(fast_internal, Wrong::InternalOneRuns),
    },
    ContractCheck {
        id: "CHK-CLOCK-SLOW-START-POS",
        obligation: "OB-CLOCK-SLOW-START",
        evidence: Evidence::Keeps(slow_start),
    },
    ContractCheck {
        id: "CHK-CLOCK-SLOW-START-NEG",
        obligation: "OB-CLOCK-SLOW-START",
        evidence: Evidence::Refuses(slow_start, Wrong::AlwaysTheRc),
    },
    ContractCheck {
        id: "CHK-CLOCK-RC-FIRST-POS",
        obligation: "OB-CLOCK-RC-FIRST",
        evidence: Evidence::Keeps(rc_first),
    },
    ContractCheck {
        id: "CHK-CLOCK-RC-FIRST-NEG",
        obligation: "OB-CLOCK-RC-FIRST",
        evidence: Evidence::Refuses(rc_first, Wrong::SilentUntilTheCrystal),
    },
    ContractCheck {
        id: "CHK-CLOCK-CRYSTAL-TIME-POS",
        obligation: "OB-CLOCK-CRYSTAL-TIME",
        evidence: Evidence::Keeps(crystal_time),
    },
    ContractCheck {
        id: "CHK-CLOCK-CRYSTAL-TIME-NEG",
        obligation: "OB-CLOCK-CRYSTAL-TIME",
        evidence: Evidence::Refuses(crystal_time, Wrong::LongTimeIsShort),
    },
    ContractCheck {
        id: "CHK-CLOCK-RC-TIME-POS",
        obligation: "OB-CLOCK-RC-TIME",
        evidence: Evidence::Keeps(rc_time),
    },
    ContractCheck {
        id: "CHK-CLOCK-RC-TIME-NEG",
        obligation: "OB-CLOCK-RC-TIME",
        evidence: Evidence::Refuses(rc_time, Wrong::RcAtOnce),
    },
    ContractCheck {
        id: "CHK-CLOCK-SYNTH-TIME-POS",
        obligation: "OB-CLOCK-SYNTH-TIME",
        evidence: Evidence::Keeps(synth_time),
    },
    ContractCheck {
        id: "CHK-CLOCK-SYNTH-TIME-NEG",
        obligation: "OB-CLOCK-SYNTH-TIME",
        evidence: Evidence::Refuses(synth_time, Wrong::MadeALittleLater),
    },
    ContractCheck {
        id: "CHK-CLOCK-OUTSIDE-TIME-POS",
        obligation: "OB-CLOCK-OUTSIDE-TIME",
        evidence: Evidence::Keeps(outside_time),
    },
    ContractCheck {
        id: "CHK-CLOCK-OUTSIDE-TIME-NEG",
        obligation: "OB-CLOCK-OUTSIDE-TIME",
        evidence: Evidence::Refuses(outside_time, Wrong::OutsideAtOnce),
    },
    ContractCheck {
        id: "CHK-CLOCK-SOURCE-OTHER-POS",
        obligation: "OB-CLOCK-SOURCE-OTHER",
        evidence: Evidence::Keeps(source_other),
    },
    ContractCheck {
        id: "CHK-CLOCK-SOURCE-OTHER-NEG",
        obligation: "OB-CLOCK-SOURCE-OTHER",
        evidence: Evidence::Refuses(source_other, Wrong::ThreeIsTheRc),
    },
    ContractCheck {
        id: "CHK-CLOCK-SOURCE-LATE-POS",
        obligation: "OB-CLOCK-SOURCE-LATE",
        evidence: Evidence::Keeps(source_late),
    },
    ContractCheck {
        id: "CHK-CLOCK-SOURCE-LATE-NEG",
        obligation: "OB-CLOCK-SOURCE-LATE",
        evidence: Evidence::Refuses(source_late, Wrong::NewSourceCountsAtOnce),
    },
    ContractCheck {
        id: "CHK-CLOCK-COPY-POS",
        obligation: "OB-CLOCK-COPY",
        evidence: Evidence::Keeps(copy),
    },
    ContractCheck {
        id: "CHK-CLOCK-COPY-NEG",
        obligation: "OB-CLOCK-COPY",
        evidence: Evidence::Refuses(copy, Wrong::CopyFollows),
    },
    ContractCheck {
        id: "CHK-CLOCK-SLOW-STATE-POS",
        obligation: "OB-CLOCK-SLOW-STATE",
        evidence: Evidence::Keeps(slow_state),
    },
    ContractCheck {
        id: "CHK-CLOCK-SLOW-STATE-NEG",
        obligation: "OB-CLOCK-SLOW-STATE",
        evidence: Evidence::Refuses(slow_state, Wrong::StateSaysTheWantedOne),
    },
    ContractCheck {
        id: "CHK-CLOCK-SLOW-RUN-POS",
        obligation: "OB-CLOCK-SLOW-RUN",
        evidence: Evidence::Keeps(slow_run),
    },
    ContractCheck {
        id: "CHK-CLOCK-SLOW-RUN-NEG",
        obligation: "OB-CLOCK-SLOW-RUN",
        evidence: Evidence::Refuses(slow_run, Wrong::RunWaitsForTheClock),
    },
    ContractCheck {
        id: "CHK-CLOCK-SLOW-STOP-POS",
        obligation: "OB-CLOCK-SLOW-STOP",
        evidence: Evidence::Keeps(slow_stop),
    },
    ContractCheck {
        id: "CHK-CLOCK-SLOW-STOP-NEG",
        obligation: "OB-CLOCK-SLOW-STOP",
        evidence: Evidence::Refuses(slow_stop, Wrong::SlowClockGoesOn),
    },
    ContractCheck {
        id: "CHK-CLOCK-RATE-POS",
        obligation: "OB-CLOCK-RATE",
        evidence: Evidence::Keeps(rate),
    },
    ContractCheck {
        id: "CHK-CLOCK-RATE-NEG",
        obligation: "OB-CLOCK-RATE",
        evidence: Evidence::Refuses(rate, Wrong::RoundsThePeriod),
    },
    ContractCheck {
        id: "CHK-CLOCK-RATE-ERROR-POS",
        obligation: "OB-CLOCK-RATE-ERROR",
        evidence: Evidence::Keeps(rate_error),
    },
    ContractCheck {
        id: "CHK-CLOCK-RATE-ERROR-NEG",
        obligation: "OB-CLOCK-RATE-ERROR",
        evidence: Evidence::Refuses(rate_error, Wrong::RcIsSlow),
    },
    ContractCheck {
        id: "CHK-CLOCK-SWITCH-POS",
        obligation: "OB-CLOCK-SWITCH",
        evidence: Evidence::Keeps(switch),
    },
    ContractCheck {
        id: "CHK-CLOCK-SWITCH-NEG",
        obligation: "OB-CLOCK-SWITCH",
        evidence: Evidence::Refuses(switch, Wrong::SwitchBeginsAnew),
    },
    ContractCheck {
        id: "CHK-CLOCK-NEEDED-POS",
        obligation: "OB-CLOCK-NEEDED",
        evidence: Evidence::Keeps(needed),
    },
    ContractCheck {
        id: "CHK-CLOCK-NEEDED-NEG",
        obligation: "OB-CLOCK-NEEDED",
        evidence: Evidence::Refuses(needed, Wrong::WatchdogWaits),
    },
    ContractCheck {
        id: "CHK-CLOCK-NEEDED-RESET-POS",
        obligation: "OB-CLOCK-NEEDED-RESET",
        evidence: Evidence::Keeps(needed_reset),
    },
    ContractCheck {
        id: "CHK-CLOCK-NEEDED-RESET-NEG",
        obligation: "OB-CLOCK-NEEDED-RESET",
        evidence: Evidence::Refuses(needed_reset, Wrong::ResetStopsTheRc),
    },
    ContractCheck {
        id: "CHK-CLOCK-OFF-POS",
        obligation: "OB-CLOCK-OFF",
        evidence: Evidence::Keeps(off),
    },
    ContractCheck {
        id: "CHK-CLOCK-OFF-NEG",
        obligation: "OB-CLOCK-OFF",
        evidence: Evidence::Refuses(off, Wrong::RunsInSystemOff),
    },
    ContractCheck {
        id: "CHK-CLOCK-CAL-POS",
        obligation: "OB-CLOCK-CAL",
        evidence: Evidence::Keeps(cal),
    },
    ContractCheck {
        id: "CHK-CLOCK-CAL-NEG",
        obligation: "OB-CLOCK-CAL",
        evidence: Evidence::Refuses(cal, Wrong::NeverDone),
    },
    ContractCheck {
        id: "CHK-CLOCK-CAL-TIME-POS",
        obligation: "OB-CLOCK-CAL-TIME",
        evidence: Evidence::Keeps(cal_time),
    },
    ContractCheck {
        id: "CHK-CLOCK-CAL-TIME-NEG",
        obligation: "OB-CLOCK-CAL-TIME",
        evidence: Evidence::Refuses(cal_time, Wrong::CalibratesLonger),
    },
    ContractCheck {
        id: "CHK-CLOCK-CAL-WITHOUT-POS",
        obligation: "OB-CLOCK-CAL-WITHOUT",
        evidence: Evidence::Keeps(cal_without),
    },
    ContractCheck {
        id: "CHK-CLOCK-CAL-WITHOUT-NEG",
        obligation: "OB-CLOCK-CAL-WITHOUT",
        evidence: Evidence::Refuses(cal_without, Wrong::DoneWithoutTheCrystal),
    },
    ContractCheck {
        id: "CHK-CLOCK-CAL-AGAIN-POS",
        obligation: "OB-CLOCK-CAL-AGAIN",
        evidence: Evidence::Keeps(cal_again),
    },
    ContractCheck {
        id: "CHK-CLOCK-CAL-AGAIN-NEG",
        obligation: "OB-CLOCK-CAL-AGAIN",
        evidence: Evidence::Refuses(cal_again, Wrong::CalibrationBeginsAnew),
    },
    ContractCheck {
        id: "CHK-CLOCK-CAL-END-POS",
        obligation: "OB-CLOCK-CAL-END",
        evidence: Evidence::Keeps(cal_end),
    },
    ContractCheck {
        id: "CHK-CLOCK-CAL-END-NEG",
        obligation: "OB-CLOCK-CAL-END",
        evidence: Evidence::Refuses(cal_end, Wrong::DoneAtTheStop),
    },
    ContractCheck {
        id: "CHK-CLOCK-TIMER-POS",
        obligation: "OB-CLOCK-TIMER",
        evidence: Evidence::Keeps(timer),
    },
    ContractCheck {
        id: "CHK-CLOCK-TIMER-NEG",
        obligation: "OB-CLOCK-TIMER",
        evidence: Evidence::Refuses(timer, Wrong::TimerCountsHalf),
    },
    ContractCheck {
        id: "CHK-CLOCK-TIMER-READY-POS",
        obligation: "OB-CLOCK-TIMER-READY",
        evidence: Evidence::Keeps(timer_ready),
    },
    ContractCheck {
        id: "CHK-CLOCK-TIMER-READY-NEG",
        obligation: "OB-CLOCK-TIMER-READY",
        evidence: Evidence::Refuses(timer_ready, Wrong::TakesEveryTask),
    },
    ContractCheck {
        id: "CHK-CLOCK-TIMER-STOP-POS",
        obligation: "OB-CLOCK-TIMER-STOP",
        evidence: Evidence::Keeps(timer_stop),
    },
    ContractCheck {
        id: "CHK-CLOCK-TIMER-STOP-NEG",
        obligation: "OB-CLOCK-TIMER-STOP",
        evidence: Evidence::Refuses(timer_stop, Wrong::TimerCannotBeStopped),
    },
    ContractCheck {
        id: "CHK-CLOCK-TIMER-AT-ONCE-POS",
        obligation: "OB-CLOCK-TIMER-AT-ONCE",
        evidence: Evidence::Keeps(timer_at_once),
    },
    ContractCheck {
        id: "CHK-CLOCK-TIMER-AT-ONCE-NEG",
        obligation: "OB-CLOCK-TIMER-AT-ONCE",
        evidence: Evidence::Refuses(timer_at_once, Wrong::SecondTaskIsSilent),
    },
    ContractCheck {
        id: "CHK-CLOCK-TIMER-AGAIN-POS",
        obligation: "OB-CLOCK-TIMER-AGAIN",
        evidence: Evidence::Keeps(timer_again),
    },
    ContractCheck {
        id: "CHK-CLOCK-TIMER-AGAIN-NEG",
        obligation: "OB-CLOCK-TIMER-AGAIN",
        evidence: Evidence::Refuses(timer_again, Wrong::TimerBeginsAnew),
    },
    ContractCheck {
        id: "CHK-CLOCK-TIMER-DELAY-POS",
        obligation: "OB-CLOCK-TIMER-DELAY",
        evidence: Evidence::Keeps(timer_delay),
    },
    ContractCheck {
        id: "CHK-CLOCK-TIMER-DELAY-NEG",
        obligation: "OB-CLOCK-TIMER-DELAY",
        evidence: Evidence::Refuses(timer_delay, Wrong::AnswersAtOnce),
    },
    ContractCheck {
        id: "CHK-CLOCK-TIMER-CLOCK-POS",
        obligation: "OB-CLOCK-TIMER-CLOCK",
        evidence: Evidence::Keeps(timer_clock),
    },
    ContractCheck {
        id: "CHK-CLOCK-TIMER-CLOCK-NEG",
        obligation: "OB-CLOCK-TIMER-CLOCK",
        evidence: Evidence::Refuses(timer_clock, Wrong::CountsWithoutAClock),
    },
    ContractCheck {
        id: "CHK-CLOCK-TIMER-ZERO-POS",
        obligation: "OB-CLOCK-TIMER-ZERO",
        evidence: Evidence::Keeps(timer_zero),
    },
    ContractCheck {
        id: "CHK-CLOCK-TIMER-ZERO-NEG",
        obligation: "OB-CLOCK-TIMER-ZERO",
        evidence: Evidence::Refuses(timer_zero, Wrong::ZeroIsAWholeRound),
    },
    ContractCheck {
        id: "CHK-CLOCK-TRACE-POS",
        obligation: "OB-CLOCK-TRACE",
        evidence: Evidence::Keeps(trace),
    },
    ContractCheck {
        id: "CHK-CLOCK-TRACE-NEG",
        obligation: "OB-CLOCK-TRACE",
        evidence: Evidence::Refuses(trace, Wrong::TraceForgets),
    },
    ContractCheck {
        id: "CHK-CLOCK-RETAINED-POS",
        obligation: "OB-CLOCK-RETAINED",
        evidence: Evidence::Keeps(retained),
    },
    ContractCheck {
        id: "CHK-CLOCK-RETAINED-NEG",
        obligation: "OB-CLOCK-RETAINED",
        evidence: Evidence::Refuses(retained, Wrong::IntervalIsCleared),
    },
    ContractCheck {
        id: "CHK-CLOCK-RESET-POS",
        obligation: "OB-CLOCK-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-CLOCK-RESET-NEG",
        obligation: "OB-CLOCK-RESET",
        evidence: Evidence::Refuses(reset, Wrong::SettingsSurvive),
    },
];

/// Every kind of reset.
const RESETS: [Reset; 7] = [
    Reset::PowerOn,
    Reset::Brownout,
    Reset::Pin,
    Watchdog,
    Soft,
    Lockup,
    Reset::WakeUp(Waker::Pin),
];
/// 128 half periods of the slow clock.
const HALVES: u32 = 2 * HALF_PERIOD;

/// The register of an event.
const fn place(event: u32) -> u64 {
    0x100 + 4 * event as u64
}

impl Port {
    fn task(&mut self, task: u32) -> Result<(), String> {
        self.writes(u64::from(4 * task), 1)
    }

    /// So many cycles. The answer is how many periods of the slow clock have begun.
    fn ticks(&mut self, cycles: u32) -> usize {
        let edges = (0..cycles).filter_map(|_| self.block.tick());
        edges.filter(|is_rising| *is_rising).count()
    }

    /// Whether an event has come since the last call.
    fn came(&mut self, event: u32, wanted: bool, why: &str) -> Result<(), String> {
        self.reads(place(event), wanted.into(), why)?;
        self.writes(place(event), 0)
    }

    /// An event comes after so many cycles, and not one earlier.
    fn comes_after(&mut self, event: u32, cycles: u32, why: &str) -> Result<(), String> {
        self.ticks(cycles - 1);
        self.came(event, false, &format!("{why}, one cycle before {cycles}"))?;
        self.ticks(1);
        self.came(event, true, &format!("{why}, after {cycles} cycles"))
    }

    /// The crystal of the slow clock has so many cycles left.
    fn crystal_needs(&mut self, cycles: u32, why: &str) -> Result<(), String> {
        let found = self.block.clock.crystal;
        held(found == Oscillator::Starts(cycles), || {
            format!("{why}: {found:?}, not {cycles} cycles")
        })
    }

    /// Everything that starts is there in two cycles.
    fn hurries(&mut self) {
        let it = &mut self.block.clock;
        for oscillator in [&mut it.fast, &mut it.crystal, &mut it.rc] {
            if let Oscillator::Starts(left) = oscillator {
                *left = 2.min(*left);
            }
        }
        self.ticks(2);
    }

    /// The slow clock is started from a source.
    fn begins_with(&mut self, source: u32) -> Result<(), String> {
        self.writes(LFCLKSRC, source)?;
        self.task(LFCLKSTART)
    }

    /// The same, and it runs. Its event is cleared.
    fn runs_with(&mut self, source: u32) -> Result<(), String> {
        self.begins_with(source)?;
        self.hurries();
        self.writes(place(LFCLKSTARTED), 0)
    }

    /// The crystal of the fast clock runs. Its event is cleared.
    fn has_fast_crystal(&mut self) -> Result<(), String> {
        self.task(HFCLKSTART)?;
        self.hurries();
        self.writes(place(HFCLKSTARTED), 0)
    }

    /// So many steps of the slow clock, for the calibration timer alone.
    fn steps(&mut self, count: u32) {
        (0..count).for_each(|_| self.block.step());
    }

    /// The calibration timer runs, and its events are cleared.
    fn times(&mut self, interval: u32) -> Result<(), String> {
        self.writes(CTIV, interval)?;
        self.task(CTSTART)?;
        self.steps(1);
        self.came(CTSTARTED, true, "the timer begins")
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
    for (offset, data) in [
        (LFCLKSRC, 2),
        (HFXODEBOUNCE, 0x21),
        (LFXODEBOUNCE, 1),
        (CTIV, 0x12),
        (TRACECONFIG, 0x1_0001),
        (INTENSET, 0x10),
    ] {
        port.writes(offset, data)?;
    }
    for (offset, wanted) in [
        (LFCLKSRC, 2),
        (HFXODEBOUNCE, 0x21),
        (LFXODEBOUNCE, 1),
        (CTIV, 0x12),
        (TRACECONFIG, 0x1_0001),
        (INTENCLR, 0x10),
        (HFCLKRUN, 0),
        (HFCLKSTAT, 0),
        (LFCLKRUN, 0),
        (LFCLKSTAT, 0),
        (LFCLKSRCCOPY, 0),
    ] {
        port.reads(offset, wanted, "each has its own")?;
    }
    Ok(())
}

fn fast_start(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.ticks(6000);
    port.came(HFCLKSTARTED, false, "nobody has started it")?;
    port.task(HFCLKSTART)?;
    port.comes_after(HFCLKSTARTED, 16 * (60 + 256), "60 and 256 microseconds")?;
    held(port.block.has_crystal(), || "the radio can use it".into())?;
    port.ticks(6000);
    port.came(HFCLKSTARTED, false, "it starts once")
}

/// The choice: the board says it.
fn fast_power_up(wrong: Option<Wrong>) -> Result<(), String> {
    for power_up in [60, 200] {
        let mut port = Port::with_crystal(wrong, power_up);
        port.task(HFCLKSTART)?;
        let cycles = 16 * (power_up + 256);
        port.comes_after(HFCLKSTARTED, cycles, "what the board says")?;
    }
    Ok(())
}

fn settle(wrong: Option<Wrong>) -> Result<(), String> {
    for value in [1, 0x40, 0xFF] {
        let mut port = Port::started(wrong);
        port.writes(HFXODEBOUNCE, value)?;
        port.task(HFCLKSTART)?;
        let cycles = 16 * (60 + 16 * value);
        port.comes_after(HFCLKSTARTED, cycles, &format!("HFXODEBOUNCE {value:#x}"))?;
    }
    Ok(())
}

/// The choice: no time at all.
fn settle_zero(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(HFXODEBOUNCE, 0)?;
    port.task(HFCLKSTART)?;
    port.comes_after(HFCLKSTARTED, 16 * 60, "only the time to power up")
}

/// The choice: the start goes on with the value that it began with.
fn settle_late(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.task(HFCLKSTART)?;
    port.ticks(100);
    port.writes(HFXODEBOUNCE, 1)?;
    port.comes_after(HFCLKSTARTED, 16 * (60 + 256) - 100, "the old value")?;
    port.writes(LFXODEBOUNCE, 1)?;
    port.begins_with(CRYSTAL)?;
    port.writes(LFXODEBOUNCE, 0)?;
    port.crystal_needs(8_000_000, "the old value")
}

fn fast_stop(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.has_fast_crystal()?;
    port.task(HFCLKSTOP)?;
    held(!port.block.has_crystal(), || "it is stopped".into())?;
    port.reads(HFCLKSTAT, 0, "the oscillator inside the chip")?;
    port.ticks(6000);
    held(!port.block.has_crystal(), || "it stays so".into())
}

/// The choice: at once if the clock runs, and nothing while it starts.
fn start_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.task(HFCLKSTART)?;
    port.ticks(56);
    port.task(HFCLKSTART)?;
    port.comes_after(HFCLKSTARTED, 16 * (60 + 256) - 56, "the first start")?;
    port.task(HFCLKSTART)?;
    port.came(HFCLKSTARTED, true, "the crystal runs already")?;
    port.begins_with(RC)?;
    port.ticks(100);
    port.task(LFCLKSTART)?;
    port.comes_after(LFCLKSTARTED, 16_000 - 100, "the first start")?;
    port.task(LFCLKSTART)?;
    port.came(LFCLKSTARTED, true, "the slow clock runs already")
}

/// The choice: no event.
fn stop_early(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.task(HFCLKSTART)?;
    port.begins_with(RC)?;
    port.ticks(100);
    port.task(HFCLKSTOP)?;
    port.task(LFCLKSTOP)?;
    port.ticks(17_000);
    port.came(HFCLKSTARTED, false, "the crystal was stopped")?;
    port.came(LFCLKSTARTED, false, "the slow clock was stopped")
}

fn fast_run(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(HFCLKRUN, 0, "nobody has started it")?;
    port.task(HFCLKSTART)?;
    port.reads(HFCLKRUN, 1, "from the task on")?;
    port.hurries();
    port.reads(HFCLKRUN, 1, "while it runs")
}

/// The choice: 0.
fn run_end(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.has_fast_crystal()?;
    port.task(HFCLKSTOP)?;
    port.reads(HFCLKRUN, 0, "it is stopped")?;
    port.runs_with(RC)?;
    port.task(LFCLKSTOP)?;
    port.reads(LFCLKRUN, 0, "it is stopped")
}

fn fast_state(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.has_fast_crystal()?;
    port.reads(HFCLKSTAT, 0x1_0001, "the crystal runs")
}

/// The choice: 0.
fn fast_internal(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(HFCLKSTAT, 0, "at first")?;
    port.task(HFCLKSTART)?;
    port.reads(HFCLKSTAT, 0, "while the crystal starts")
}

fn slow_start(wrong: Option<Wrong>) -> Result<(), String> {
    for source in [RC, CRYSTAL, SYNTHESIZED] {
        let mut port = Port::started(wrong);
        port.ticks(100);
        port.came(LFCLKSTARTED, false, "nobody has started it")?;
        port.begins_with(source)?;
        port.hurries();
        port.came(LFCLKSTARTED, true, &format!("source {source}"))?;
        port.reads(LFCLKSTAT, RUNS | source, "that source gives the clock")?;
        let count = port.ticks(HALVES);
        held(count == 64, || {
            format!("{count} periods with source {source}")
        })?;
        port.came(LFCLKSTARTED, false, "it starts once")?;
    }
    Ok(())
}

fn rc_first(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.begins_with(CRYSTAL)?;
    port.ticks(16_000);
    port.reads(LFCLKSTAT, RUNS | RC, "the crystal still starts")?;
    let count = port.ticks(HALVES);
    held(count == 64, || format!("{count} periods until then"))?;
    port.came(LFCLKSTARTED, false, "a program wants the crystal")?;
    port.hurries();
    port.reads(LFCLKSTAT, RUNS | CRYSTAL, "the crystal has taken over")?;
    port.came(LFCLKSTARTED, true, "and now it runs")?;
    let found = port.block.clock.rc;
    held(found == Oscillator::Stands, || {
        format!("nobody needs the RC oscillator: {found:?}")
    })
}

fn crystal_time(wrong: Option<Wrong>) -> Result<(), String> {
    for (value, cycles) in [(0, 4_000_000), (1, 8_000_000)] {
        let mut port = Port::started(wrong);
        port.writes(LFXODEBOUNCE, value)?;
        port.begins_with(CRYSTAL)?;
        port.crystal_needs(cycles, &format!("LFXODEBOUNCE {value}"))?;
    }
    Ok(())
}

/// The choice: 1 ms.
fn rc_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.begins_with(RC)?;
    port.comes_after(LFCLKSTARTED, 16_000, "the RC oscillator")
}

/// The choice: at once.
fn synth_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.begins_with(SYNTHESIZED)?;
    port.reads(LFCLKSTAT, RUNS | SYNTHESIZED, "it is there")?;
    port.came(LFCLKSTARTED, true, "with the task")
}

/// The choice: as long as with a crystal.
fn outside_time(wrong: Option<Wrong>) -> Result<(), String> {
    for source in [0x2_0001, 0x3_0001] {
        let mut port = Port::started(wrong);
        port.begins_with(source)?;
        port.crystal_needs(4_000_000, "a signal from outside")?;
    }
    Ok(())
}

/// The choice: the field for the source counts alone, and 3 starts nothing.
fn source_other(wrong: Option<Wrong>) -> Result<(), String> {
    for source in [0x1_0000, 0x2_0000, 0x3_0000, 0x1_0001, 0x1_0002, 0x3_0002] {
        let mut port = Port::started(wrong);
        port.runs_with(source)?;
        let why = format!("LFCLKSRC {source:#x}");
        port.reads(LFCLKSTAT, RUNS | source & 3, &why)?;
        port.reads(LFCLKSRCCOPY, source & 3, &why)?;
    }
    let mut port = Port::started(wrong);
    port.begins_with(3)?;
    port.reads(LFCLKRUN, 0, "there is no source 3")?;
    port.hurries();
    port.reads(LFCLKSTAT, 0, "nothing starts")
}

/// The choice: it counts from the next start on.
fn source_late(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs_with(RC)?;
    port.writes(LFCLKSRC, SYNTHESIZED)?;
    port.task(LFCLKSTART)?;
    port.reads(LFCLKSTAT, RUNS | RC, "it goes on")?;
    port.task(LFCLKSTOP)?;
    port.task(LFCLKSTART)?;
    port.reads(LFCLKSTAT, RUNS | SYNTHESIZED, "the next start")
}

fn copy(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(LFCLKSRC, SYNTHESIZED)?;
    port.reads(LFCLKSRCCOPY, 0, "no start yet")?;
    port.task(LFCLKSTART)?;
    port.task(LFCLKSTOP)?;
    port.writes(LFCLKSRC, CRYSTAL)?;
    port.reads(LFCLKSRCCOPY, SYNTHESIZED, "the last start")
}

fn slow_state(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(LFCLKSTAT, 0, "it stands")?;
    port.begins_with(CRYSTAL)?;
    port.reads(LFCLKSTAT, 0, "nothing runs yet")?;
    port.ticks(16_000);
    port.reads(LFCLKSTAT, RUNS | RC, "the RC oscillator runs")?;
    port.hurries();
    port.reads(LFCLKSTAT, RUNS | CRYSTAL, "the crystal runs")
}

fn slow_run(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(LFCLKRUN, 0, "nobody has started it")?;
    port.begins_with(RC)?;
    port.reads(LFCLKRUN, 1, "from the task on")
}

fn slow_stop(wrong: Option<Wrong>) -> Result<(), String> {
    for source in [RC, CRYSTAL, SYNTHESIZED] {
        let mut port = Port::started(wrong);
        port.runs_with(source)?;
        port.task(LFCLKSTOP)?;
        port.reads(LFCLKSTAT, 0, &format!("source {source} is stopped"))?;
        let count = port.ticks(17_000);
        held(count == 0, || format!("{count} periods after the stop"))?;
    }
    Ok(())
}

fn rate(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs_with(SYNTHESIZED)?;
    let mut last = 0;
    let mut wanted = true;
    for number in 1..=2048_u32 {
        let cycle = loop {
            last += 1;
            if let Some(is_rising) = port.block.tick() {
                held(is_rising == wanted, || format!("edge {number}"))?;
                break last;
            }
        };
        // Two cycles have passed before the first one here. Edge n is in the first cycle at or after n · 15,625 / 64.
        let place = (number * HALF_PERIOD).div_ceil(CYCLE);
        held(cycle + 2 == place, || {
            format!("edge {number} in cycle {cycle}, not {place} less 2")
        })?;
        wanted = !wanted;
    }
    Ok(())
}

/// The choice: every oscillator has exactly its nominal rate.
fn rate_error(wrong: Option<Wrong>) -> Result<(), String> {
    for source in [RC, CRYSTAL, SYNTHESIZED] {
        let mut port = Port::started(wrong);
        port.runs_with(source)?;
        let count = port.ticks(8 * HALVES);
        held(count == 512, || {
            format!("{count} periods with source {source}, not 512")
        })?;
    }
    Ok(())
}

/// The choice: it goes on.
fn switch(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.begins_with(CRYSTAL)?;
    port.ticks(16_000);
    while port.block.tick().is_none() {}
    port.ticks(100);
    port.hurries();
    port.reads(LFCLKSTAT, RUNS | CRYSTAL, "the crystal has taken over")?;
    let count = (103..)
        .take(300)
        .find(|_| port.block.tick().is_some())
        .unwrap_or(0);
    held(matches!(count, 244 | 245), || {
        format!("half a period of {count} cycles")
    })
}

fn needed(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.need(true);
    port.hurries();
    port.reads(LFCLKSTAT, RUNS | RC, "the watchdog needs it")?;
    port.reads(LFCLKRUN, 0, "no program has started it")?;
    port.came(LFCLKSTARTED, false, "nor waits for it")?;
    port.begins_with(SYNTHESIZED)?;
    let found = port.block.clock.rc;
    held(found == Oscillator::Stands, || {
        format!("another source runs, and the RC oscillator {found:?}")
    })?;
    port.task(LFCLKSTOP)?;
    port.reads(LFCLKSTAT, 0, "it has to start again")?;
    port.hurries();
    port.reads(LFCLKSTAT, RUNS | RC, "the watchdog still needs it")?;
    port.block.need(false);
    port.reads(LFCLKSTAT, 0, "nobody needs it")
}

/// The choice: it goes on.
fn needed_reset(wrong: Option<Wrong>) -> Result<(), String> {
    for why in [Soft, Lockup] {
        let mut port = Port::started(wrong);
        port.block.need(true);
        port.hurries();
        while port.block.tick().is_none() {}
        port.ticks(100);
        port.resets(why);
        port.reads(LFCLKSTAT, RUNS | RC, "the watchdog runs on")?;
        let count = (101..)
            .take(300)
            .find(|_| port.block.tick().is_some())
            .unwrap_or(0);
        held(matches!(count, 244 | 245), || {
            format!("half a period of {count} cycles")
        })?;
    }
    Ok(())
}

fn off(wrong: Option<Wrong>) -> Result<(), String> {
    for source in [RC, CRYSTAL, SYNTHESIZED] {
        let mut port = Port::started(wrong);
        port.has_fast_crystal()?;
        port.block.need(true);
        port.runs_with(source)?;
        port.block.turn_off();
        let count = port.ticks(17_000);
        held(count == 0 && !port.block.has_crystal(), || {
            format!("{count} periods with source {source}")
        })?;
        port.reads(LFCLKSTAT, 0, "everything stands")?;
    }
    Ok(())
}

fn cal(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.has_fast_crystal()?;
    port.runs_with(RC)?;
    port.ticks(400_000);
    port.came(DONE, false, "nobody has asked")?;
    port.task(CAL)?;
    port.ticks(400_000);
    port.came(DONE, true, "after 25 ms")?;
    port.reads(LFCLKSTAT, RUNS | RC, "the oscillator runs on")?;
    port.ticks(400_000);
    port.came(DONE, false, "one calibration")
}

/// The choice: 16 ms.
fn cal_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.has_fast_crystal()?;
    port.runs_with(RC)?;
    port.task(CAL)?;
    port.comes_after(DONE, 256_000, "a calibration")?;
    port.task(CAL)?;
    port.comes_after(DONE, 256_000, "another one right after it")
}

/// The choice: nothing.
fn cal_without(wrong: Option<Wrong>) -> Result<(), String> {
    let nothing = |port: &mut Port, why: &str| {
        port.task(CAL)?;
        port.ticks(256_001);
        port.came(DONE, false, why)
    };
    let mut port = Port::started(wrong);
    port.runs_with(RC)?;
    nothing(&mut port, "without the crystal of the fast clock")?;
    port.task(LFCLKSTOP)?;
    port.has_fast_crystal()?;
    nothing(&mut port, "without the RC oscillator")?;
    port.runs_with(CRYSTAL)?;
    nothing(&mut port, "with the other crystal")
}

/// The choice: nothing.
fn cal_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.has_fast_crystal()?;
    port.runs_with(RC)?;
    port.task(CAL)?;
    port.ticks(1000);
    port.task(CAL)?;
    port.comes_after(DONE, 255_000, "the first one")
}

/// The choice: it ends without its event.
fn cal_end(wrong: Option<Wrong>) -> Result<(), String> {
    for (stop, start) in [(LFCLKSTOP, LFCLKSTART), (HFCLKSTOP, HFCLKSTART)] {
        let mut port = Port::started(wrong);
        port.has_fast_crystal()?;
        port.runs_with(RC)?;
        port.task(CAL)?;
        port.ticks(100);
        port.task(stop)?;
        port.came(DONE, false, "with the stop")?;
        port.ticks(1);
        port.task(start)?;
        port.hurries();
        port.ticks(256_001);
        port.came(DONE, false, "after it")?;
    }
    Ok(())
}

fn timer(wrong: Option<Wrong>) -> Result<(), String> {
    for interval in [1, 3, 127] {
        let mut port = Port::started(wrong);
        port.times(interval)?;
        port.steps(8192 * interval - 1);
        let why = format!("CTIV {interval}");
        port.came(CTTO, false, &why)?;
        port.steps(1);
        port.came(CTTO, true, &why)?;
        port.steps(8192 * interval + 1);
        port.came(CTTO, false, "it has stopped by itself")?;
    }
    Ok(())
}

fn timer_ready(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CTIV, 1)?;
    port.task(CTSTART)?;
    port.task(CTSTOP)?;
    port.task(CTSTART)?;
    port.steps(1);
    port.came(CTSTARTED, true, "the first task")?;
    port.came(CTSTOPPED, false, "the second one was too early")?;
    port.steps(10);
    port.came(CTSTARTED, false, "and so was the third")?;
    port.task(CTSTOP)?;
    port.task(CTSTART)?;
    port.task(CTSTOP)?;
    port.steps(1);
    port.came(CTSTOPPED, true, "the first task")?;
    port.steps(10);
    port.came(CTSTARTED, false, "the second one was too early")?;
    port.came(CTSTOPPED, false, "and so was the third")
}

fn timer_stop(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.times(1)?;
    port.steps(100);
    port.task(CTSTOP)?;
    port.steps(1);
    port.came(CTSTOPPED, true, "it is stopped")?;
    port.steps(9000);
    port.came(CTTO, false, "it does not reach its end")
}

fn timer_at_once(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.task(CTSTOP)?;
    port.came(CTSTOPPED, true, "it stands already")?;
    port.times(1)?;
    port.task(CTSTART)?;
    port.came(CTSTARTED, true, "it runs already")
}

/// The choice: it does not.
fn timer_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.times(1)?;
    port.steps(1000);
    port.task(CTSTART)?;
    port.steps(8192 - 1001);
    port.came(CTTO, false, "one step is missing")?;
    port.steps(1);
    port.came(CTTO, true, "the count goes on")
}

/// The choice: until the next step of the slow clock.
fn timer_delay(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs_with(SYNTHESIZED)?;
    port.writes(CTIV, 1)?;
    for (task, event) in [(CTSTART, CTSTARTED), (CTSTOP, CTSTOPPED)] {
        while port.block.tick() != Some(false) {}
        port.task(task)?;
        port.came(event, false, "not with the task")?;
        while port.block.tick().is_none() {
            port.came(event, false, "not yet")?;
        }
        port.came(event, true, "with the next period")?;
    }
    Ok(())
}

/// The choice: the slow clock, and the timer waits while it stands.
fn timer_clock(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.task(CTSTART)?;
    port.ticks(1000);
    port.came(CTSTARTED, false, "there is no slow clock")?;
    port.begins_with(SYNTHESIZED)?;
    port.ticks(489);
    port.came(CTSTARTED, true, "now there is")
}

/// The choice: it is over as soon as it begins.
fn timer_zero(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.times(0)?;
    port.came(CTTO, true, "with its first step")
}

fn trace(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for data in [0x2_0003, 0x1_0000, 0] {
        port.writes(TRACECONFIG, data)?;
        port.reads(TRACECONFIG, data, "it is kept")?;
    }
    Ok(())
}

fn retained(wrong: Option<Wrong>) -> Result<(), String> {
    for (why, keeps_both) in [
        (Soft, true),
        (Lockup, true),
        (Reset::WakeUp(Waker::Pin), false),
    ] {
        let mut port = Port::started(wrong);
        port.writes(CTIV, 0x55)?;
        port.writes(TRACECONFIG, 0x2_0001)?;
        port.resets(why);
        port.reads(CTIV, 0x55, &format!("after {why:?}"))?;
        let trace = if keeps_both { 0x2_0001 } else { 0 };
        port.reads(TRACECONFIG, trace, &format!("after {why:?}"))?;
    }
    for why in [Reset::PowerOn, Reset::Brownout, Reset::Pin, Watchdog] {
        let mut port = Port::started(wrong);
        port.writes(CTIV, 0x55)?;
        port.writes(TRACECONFIG, 0x2_0001)?;
        port.resets(why);
        port.reads(CTIV, 0, &format!("after {why:?}"))?;
        port.reads(TRACECONFIG, 0, &format!("after {why:?}"))?;
    }
    Ok(())
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    for why in RESETS {
        let mut port = Port::started(wrong);
        port.writes(HFXODEBOUNCE, 0x40)?;
        port.writes(LFXODEBOUNCE, 1)?;
        port.has_fast_crystal()?;
        port.runs_with(CRYSTAL)?;
        port.times(1)?;
        port.writes(INTENSET, u32::MAX)?;
        port.happens(DONE);
        port.resets(why);
        for (offset, wanted) in [
            (HFCLKRUN, 0),
            (HFCLKSTAT, 0),
            (LFCLKRUN, 0),
            (LFCLKSTAT, 0),
            (LFCLKSRCCOPY, 0),
            (LFCLKSRC, 0),
            (HFXODEBOUNCE, 0x10),
            (LFXODEBOUNCE, 0),
            (INTENSET, 0),
            (place(DONE), 0),
        ] {
            port.reads(offset, wanted, &format!("after {why:?}"))?;
        }
        let count = port.ticks(17_000);
        held(count == 0, || format!("{count} periods after {why:?}"))?;
        port.task(CTSTOP)?;
        port.came(CTSTOPPED, true, "the timer stands")?;
        port.task(HFCLKSTART)?;
        port.comes_after(HFCLKSTARTED, 16 * (60 + 256), "the same crystal")?;
    }
    Ok(())
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/nrf52833-clock-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
