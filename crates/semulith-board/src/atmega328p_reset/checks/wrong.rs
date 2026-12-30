//! Blocks that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::atmega328p_bus::tests::{Bent, Fault, Shape};

/// A block that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the registers is broken.
    Bus(Fault),
    /// `MCUSR` and `WDTCSR` are exchanged.
    RegistersExchanged,
    /// The flags survive that the supply goes.
    PowerKeepsTheFlags,
    /// The supply goes at the level at which it comes.
    PowerHasOneLevel,
    /// The pin resets the chip, and does not hold it.
    PinLetsGoAtOnce,
    /// RSTDISBL does nothing.
    PinAlwaysResets,
    /// A low level counts only after a cycle.
    NeedsALongPulse,
    /// Nothing watches the supply.
    SupplyIsNotWatched,
    /// BODLEVEL at 4 is the lowest level, and at 6 the highest one.
    LevelsInTheOtherOrder,
    /// Up and down the level is the same.
    LevelWithoutAWidth,
    /// The reserved levels are none.
    ReservedIsNoWatch,
    /// A program cannot turn the watch off.
    WatchesInEverySleep,
    /// Each reset clears the flags of the others.
    OnlyTheLastSource,
    /// A flag goes away when a one is written to it.
    FlagsGoWithAOne,
    /// A one sets a flag.
    OnesSetFlags,
    /// A chip that is held already takes no other flag.
    OnlyTheFirstLeavesAFlag,
    /// A reset does not change `WDTCSR`.
    WatchdogStaysAsItWas,
    /// WDIE alone resets the chip too.
    EveryEndResets,
    /// The oscillator is twice as fast.
    TimesAreHalf,
    /// The reserved times are the shortest one.
    ReservedIsTheShortest,
    /// WDR does nothing.
    NothingRestartsIt,
    /// The watchdog does not set WDRF.
    WatchdogLeavesNoFlag,
    /// WDIF ignores what is written.
    FlagStaysWithAOne,
    /// Taking the interrupt does not clear WDIE.
    InterruptsForEver,
    /// The watchdog does not reset the chip before the interrupt has been taken.
    WaitsForTheInterrupt,
    /// Taking the interrupt always clears WDIE.
    InterruptsOnce,
    /// WDTON does nothing.
    FuseLocksNothing,
    /// WDE and WDP can always be written.
    ChangesWithoutTheKey,
    /// WDCE does not go away.
    KeyStays,
    /// WDIE and WDE cannot be set without the sequence.
    EverythingNeedsTheKey,
    /// The first store again changes nothing.
    KeyDoesNotRenew,
    /// The second store does not end the four cycles.
    KeyIsGoodForTwo,
    /// Another time begins anew.
    ShorterTimesBeginAnew,
    /// WDRF does not hold WDE.
    FlagForcesNothing,
    /// A stopped watchdog counts.
    CountsWhileStopped,
    /// WDR has its effect after the next cycle of the oscillator.
    WdrComesLater,
}

pub type Bench = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    pub reset: Reset,
    wrong: Option<Wrong>,
    /// The pin is low, and no cycle has passed since.
    is_pulse: bool,
    /// A WDR that has not had its effect.
    is_late: bool,
}

const SHAPE: Shape = Shape {
    absent: &[(MCUSR, 0xF0)],
    read_only: &[],
};

impl Bench {
    pub fn with(wrong: Option<Wrong>, fuses: Fuses) -> Self {
        let mut fuses = fuses;
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let level = fuses.extended & 7;
        match wrong {
            Some(Wrong::PinAlwaysResets) => fuses.high |= 1 << 7,
            Some(Wrong::FuseLocksNothing) => fuses.high |= 1 << 4,
            Some(Wrong::SupplyIsNotWatched) => fuses.extended = 7,
            Some(Wrong::ReservedIsNoWatch) if level < 4 => fuses.extended = 7,
            Some(Wrong::LevelsInTheOtherOrder) if (4..7).contains(&level) => {
                fuses.extended = 10 - level
            }
            _ => {}
        }
        let odd = Odd {
            reset: Reset::new(fuses),
            wrong,
            is_pulse: false,
            is_late: false,
        };
        Self::of(odd, SHAPE, fault)
    }

    /// A shipped chip at 5 V.
    pub fn new(wrong: Option<Wrong>) -> Self {
        let mut bench = Self::with(wrong, Fuses::SHIPPED);
        bench.block.set_supply(5000);
        bench
    }
}

impl Odd {
    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    /// Do something that can reset the chip.
    fn after(&mut self, act: impl FnOnce(&mut Reset) -> bool) -> bool {
        let before = self.reset.clone();
        let begins = act(&mut self.reset);
        match self.wrong {
            Some(Wrong::PowerKeepsTheFlags) => self.reset.causes |= before.causes,
            Some(Wrong::OnlyTheLastSource) if begins => self.reset.causes &= !before.causes,
            Some(Wrong::OnlyTheFirstLeavesAFlag) if before.is_held => {
                self.reset.causes = before.causes
            }
            Some(Wrong::WatchdogStaysAsItWas) if begins => self.reset.control = before.control,
            Some(Wrong::WatchdogLeavesNoFlag)
                if begins && self.reset.causes & !before.causes == WATCHDOG =>
            {
                (self.reset.causes, self.reset.control) = (before.causes, 0);
            }
            _ => {}
        }
        begins
    }

    pub fn set_pin(&mut self, is_high: bool) -> bool {
        if self.is(Wrong::NeedsALongPulse) {
            self.is_pulse = !is_high;
            if self.is_pulse {
                return false;
            }
        }
        let begins = self.after(|reset| reset.set_pin(is_high));
        if self.is(Wrong::PinLetsGoAtOnce) {
            self.reset.set_pin(true);
        }
        begins
    }

    pub fn set_supply(&mut self, millivolts: u32) -> bool {
        let mut millivolts = millivolts;
        if self.is(Wrong::PowerHasOneLevel) && millivolts < 1400 {
            self.reset.has_power = false;
        }
        if let (Some(Wrong::LevelWithoutAWidth), Some(level)) =
            (self.wrong, lowest_supply(self.reset.fuses))
        {
            millivolts = if millivolts < level {
                millivolts.saturating_sub(25)
            } else {
                millivolts + 25
            };
        }
        self.after(|reset| reset.set_supply(millivolts))
    }

    pub fn watch(&mut self, is_watched: bool) -> bool {
        let is_watched = is_watched || self.is(Wrong::WatchesInEverySleep);
        self.after(|reset| reset.watch(is_watched))
    }

    pub fn restart_the_watchdog(&mut self) {
        match self.wrong {
            Some(Wrong::NothingRestartsIt) => {}
            Some(Wrong::WdrComesLater) => self.is_late = true,
            _ => self.reset.restart_the_watchdog(),
        }
    }

    pub fn tick(&mut self) -> bool {
        let control = self.reset.control;
        let (is_last, waits) = (
            self.reset.count + 1 >= self.reset.time(),
            RESETS | INTERRUPTS | FLAG,
        );
        match self.wrong {
            Some(Wrong::WaitsForTheInterrupt) if is_last && control & waits == waits => {
                self.reset.count = 0
            }
            Some(Wrong::ReservedIsTheShortest)
                if control & 0b10_0110 > 0b10_0000 && self.reset.count >= 2047 =>
            {
                self.reset.count = self.reset.time() - 1;
            }
            Some(Wrong::CountsWhileStopped) if !self.reset.is_watchdog_running() => {
                self.reset.count += 1
            }
            _ => {}
        }
        let mut begins = self.after(Reset::tick);
        if self.is(Wrong::TimesAreHalf) && !begins {
            begins = self.after(Reset::tick);
        }
        if self.is(Wrong::EveryEndResets) && self.reset.control & !control & FLAG != 0 {
            self.reset.begin(WATCHDOG);
            begins = true;
        }
        if std::mem::take(&mut self.is_late) {
            self.reset.restart_the_watchdog();
        }
        begins
    }

    pub fn taken(&mut self) {
        let interrupts = self.reset.control & INTERRUPTS;
        self.reset.taken();
        match self.wrong {
            Some(Wrong::InterruptsForEver) => self.reset.control |= interrupts,
            Some(Wrong::InterruptsOnce) => self.reset.control &= !INTERRUPTS,
            _ => {}
        }
    }

    pub fn cycle(&mut self) {
        if std::mem::take(&mut self.is_pulse) {
            self.reset.set_pin(false);
        }
        let key = self.reset.may_change;
        self.reset.cycle();
        if self.is(Wrong::KeyStays) && key.is_open() {
            self.reset.may_change = key;
        }
    }

    fn place(&self, at: u16) -> u16 {
        match at {
            MCUSR if self.is(Wrong::RegistersExchanged) => WDTCSR,
            WDTCSR if self.is(Wrong::RegistersExchanged) => MCUSR,
            _ => at,
        }
    }

    /// What a store to `WDTCSR` does that breaks a rule before it lands.
    fn bend(&mut self, data: u8) -> u8 {
        let is_key = data & (CHANGE | RESETS) == CHANGE | RESETS;
        match self.wrong {
            Some(Wrong::FlagStaysWithAOne) => data & !FLAG,
            Some(Wrong::EverythingNeedsTheKey) if !is_key && !self.reset.may_change.is_open() => {
                data & !(INTERRUPTS | RESETS) | self.reset.control & (INTERRUPTS | RESETS)
            }
            Some(Wrong::ChangesWithoutTheKey) if data & CHANGE == 0 => {
                self.reset.may_change.open(1);
                data
            }
            _ => data,
        }
    }
}

/// A store and its cycle.
impl Registers for Odd {
    fn read(&mut self, at: u16) -> Option<u8> {
        self.reset.read(self.place(at))
    }

    fn write(&mut self, at: u16, data: u8, bits: u8) -> Option<()> {
        let mut key = self.reset.may_change;
        let time = self.reset.time();
        let data = match at {
            WDTCSR => self.bend(data),
            _ if self.is(Wrong::FlagsGoWithAOne) => !data,
            _ => data,
        };
        self.reset.write(self.place(at), data, bits)?;
        self.cycle();
        let is_second = at == WDTCSR && key.is_open() && data & CHANGE == 0;
        let is_first_again = at == WDTCSR && key.is_open() && data & CHANGE != 0;
        key.cycle();
        match self.wrong {
            Some(Wrong::OnesSetFlags) if at == MCUSR => self.reset.causes |= data & 15,
            Some(Wrong::KeyDoesNotRenew) if is_first_again => self.reset.may_change = key,
            Some(Wrong::KeyIsGoodForTwo) if is_second => self.reset.may_change = key,
            Some(Wrong::FlagForcesNothing) if is_second && data & RESETS == 0 => {
                self.reset.control &= !RESETS
            }
            Some(Wrong::ShorterTimesBeginAnew) if self.reset.time() != time => self.reset.count = 0,
            _ => {}
        }
        Some(())
    }
}
