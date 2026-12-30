//! Watchdogs that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::nrf52_bus::tests::{Bent, Fault, Shape};

/// A watchdog that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// One of the rules that all devices share is broken.
    Bus(Fault),
    /// The registers for requests stand in the other order.
    RegistersExchanged,
    /// The counter begins at 0.
    StartsAtTheEnd,
    /// The event comes one step early.
    OneStepShort,
    /// A second `START` reloads the counter.
    StartReloads,
    /// `RUNSTATUS` reads 0.
    NeverSeenRunning,
    /// Requests do nothing.
    NeverReloads,
    /// One request is enough.
    OneIsEnough,
    /// Any value is a request.
    AnyValueIsARequest,
    /// A request in a register that is not enabled reloads the counter.
    DisabledOnesReload,
    /// The requests of one reload count for the next one.
    RequestsStay,
    /// `REQSTATUS` has the requests that were made.
    RequestsAreOnes,
    /// A request before the start counts.
    EarlyRequestsCount,
    /// If no register is enabled, a request in any of them reloads the counter.
    NoneIsAll,
    /// The registers for requests read what a request is.
    RequestsAreRead,
    /// The counter begins at 15 or more.
    AtLeastFifteen,
    /// The chip is never reset.
    NeverResets,
    /// The reset does not wait for the interrupt.
    ResetsAtOnce,
    /// A request after the event prevents the reset.
    RequestSavesTheChip,
    /// The reset comes at once if the interrupt is disabled.
    DisabledIsAtOnce,
    /// The settings can be written at any time.
    NeverLocked,
    /// A reset leaves the watchdog running.
    SurvivesAReset,
    /// The counter goes on while the processor sleeps, whatever `CONFIG` says.
    NeverRests,
    /// Bit 0 of `CONFIG` is also for a processor that a debugger has stopped.
    OneBitForBoth,
    /// The two steps before the reset wait during a pause.
    EndRestsToo,
    /// `CRV` is 0 after a reset.
    ResetsToZero,
}

/// The watchdog behind the bus.
pub type Port = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    watchdog: Watchdog,
    wrong: Option<Wrong>,
}

impl Port {
    pub fn started(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let shape = Shape {
            begins: (START, |odd: &mut Odd| {
                std::mem::take(&mut odd.watchdog.is_running)
            }),
            written: &[(CRV, u32::MAX), (RREN, 0xFF), (CONFIG, 9)],
            gaps: &[
                0x4, 0x7C, 0x104, 0x200, 0x300, 0x3FC, 0x408, 0x500, 0x510, 0x5FC, 0x620, 0xFFC,
            ],
            read_only: &[(RUNSTATUS, 1), (REQSTATUS, 0xFF)],
        };
        let mut watchdog = Watchdog::new();
        if wrong == Some(Wrong::ResetsToZero) {
            watchdog.reload = 0;
        }
        Self::new(Odd { watchdog, wrong }, shape, fault)
    }

    pub fn after_a_reset(&mut self) {
        if self.block.wrong != Some(Wrong::SurvivesAReset) {
            self.block.watchdog = Watchdog::new();
        }
    }
}

impl Odd {
    pub fn step(&mut self, doing: Doing) -> bool {
        let it = &mut self.watchdog;
        let (has_ended, config, counter) = (it.until_reset.is_some(), it.config, it.counter);
        let rests = match doing {
            Doing::Runs => false,
            Doing::Sleeps => config & SLEEP == 0,
            Doing::IsHalted => config & HALT == 0,
        };
        let goes_on = it.is_running && !has_ended && !rests;
        match self.wrong {
            Some(Wrong::OneStepShort) if goes_on => it.counter = counter.max(1) - 1,
            Some(Wrong::NeverRests) => it.config |= SLEEP,
            Some(Wrong::OneBitForBoth) => it.config = config & SLEEP | (config & SLEEP) << 3,
            Some(Wrong::EndRestsToo) if has_ended && rests => return false,
            _ => {}
        }
        let resets = it.step(doing);
        it.config = config;
        match self.wrong {
            Some(Wrong::OneStepShort) if goes_on && counter > 1 => it.counter = counter - 1,
            Some(Wrong::NeverResets) => return false,
            Some(Wrong::ResetsAtOnce) => return resets || it.until_reset.is_some(),
            Some(Wrong::DisabledIsAtOnce) if has_ended => {
                return resets || it.signals.enabled() == 0
            }
            _ => {}
        }
        resets
    }

    /// A request in a register, once the model has had it.
    fn asked(&mut self, register: u32, missing: u32) {
        let it = &mut self.watchdog;
        match self.wrong {
            Some(Wrong::OneIsEnough) if missing & register != 0 => it.begin(),
            Some(Wrong::DisabledOnesReload) if it.enabled & register == 0 => it.begin(),
            Some(Wrong::RequestsStay) if missing == register => it.missing = register,
            Some(Wrong::EarlyRequestsCount) if !it.is_running => it.missing = missing & !register,
            Some(Wrong::NoneIsAll) if it.enabled == 0 => it.begin(),
            Some(Wrong::RequestSavesTheChip) => it.until_reset = None,
            _ => {}
        }
    }
}

impl Block for Odd {
    fn kind(&self) -> &'static Kind {
        self.watchdog.kind()
    }

    fn signals(&mut self) -> &mut Signals {
        self.watchdog.signals()
    }

    fn start(&mut self, task: u32) {
        let it = &mut self.watchdog;
        let missing = it.missing;
        it.start(task);
        match self.wrong {
            Some(Wrong::StartsAtTheEnd) => it.counter = 0,
            Some(Wrong::StartReloads) => it.begin(),
            Some(Wrong::EarlyRequestsCount) => it.missing = missing,
            Some(Wrong::AtLeastFifteen) => it.counter = it.counter.max(15),
            _ => {}
        }
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        let word = self.watchdog.read(offset);
        match (self.wrong, offset) {
            (Some(Wrong::NeverSeenRunning), RUNSTATUS) => Some(0),
            (Some(Wrong::RequestsAreOnes), REQSTATUS) => {
                word.map(|word| self.watchdog.enabled & !word)
            }
            (Some(Wrong::RequestsAreRead), RR..=0x61C) => Some(RELOAD),
            _ => word,
        }
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        let it = &mut self.watchdog;
        let (missing, is_running) = (it.missing, it.is_running);
        let (mut offset, mut data) = (offset, data);
        match (self.wrong, offset) {
            (Some(Wrong::RegistersExchanged), RR..=0x61C) => offset = 2 * RR + 0x1C - offset,
            (Some(Wrong::NeverReloads), RR..=0x61C) => data = 0,
            (Some(Wrong::AnyValueIsARequest), RR..=0x61C) => data = RELOAD,
            (Some(Wrong::NeverLocked), CRV | RREN | CONFIG) => it.is_running = false,
            _ => {}
        }
        it.write(offset, data)?;
        it.is_running = is_running;
        if matches!(offset, RR..=0x61C) && data == RELOAD {
            self.asked(1 << ((offset - RR) / 4), missing);
        }
        Some(())
    }
}
