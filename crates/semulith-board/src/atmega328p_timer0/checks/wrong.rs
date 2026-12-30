//! Timers that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::atmega328p_bus::tests::{Bent, Fault, Shape};
use crate::atmega328p_timer::{MATCH, OVERFLOW};

/// A timer that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the registers is broken.
    Bus(Fault),
    /// `OCR0A` and `OCR0B` are exchanged.
    RegistersExchanged,
    /// The timer chooses every cycle, whatever `TCCR0B` says.
    ChoosesEveryCycle,
    /// A clock in the cycle of a write to `TCNT0` counts from the new value.
    CountsWhatIsWritten,
    /// In mode 0 the overflow comes with 255.
    OverflowsOneEarly,
    /// In mode 2 a round has a clock more.
    ClearsOneLate,
    /// In mode 2 a counter above `OCR0A` is cleared.
    ClearsAbove,
    /// Mode 7 is mode 3.
    FastIgnoresOcr0a,
    /// With two slopes the counter stays at both ends for two clocks.
    StaysTwiceAtTheEnds,
    /// There the overflow comes at TOP.
    PhaseFlagsAtTop,
    /// Or when the counter becomes 0.
    PhaseFlagsOneEarly,
    /// In the modes 4 and 6 nothing happens.
    ReservedModesStop,
    /// A match sets its flag when the counter gets there.
    MatchesOneEarly,
    /// A write to `TCNT0` blocks nothing.
    WritesBlockNothing,
    /// A blocked match ends the round all the same.
    BlockedRoundsEnd,
    /// A new compare value always waits for 0.
    AlwaysWaits,
    /// In the modes 3 and 7 it never waits.
    FastNeverWaits,
    /// In the modes 1 and 5 it waits for 0.
    PhaseWaitsForZero,
    /// A value that waits is lost with the mode.
    ForgetsWhatWaits,
    /// 2 sets an output without pulses, and 3 clears it.
    ClearsAndSetsExchanged,
    /// Both outputs always have their pins.
    AlwaysHasThePins,
    /// A forced match sets the flag too.
    ForcedMatchesSetTheFlag,
    /// A match can be forced in every mode.
    ForcesEverywhere,
    /// In the modes 3 and 7 a pulse is a clock shorter.
    FastPulsesAreShorter,
    /// There the match at TOP comes after the beginning of the pulse.
    FullPulsesHaveAGap,
    /// In the modes 1 and 5 2 and 3 are exchanged.
    PhasePulsesAreInverted,
    /// There a match at 0 sets the output.
    NoPulseIsAPulse,
    /// There nothing happens to an output at TOP.
    KeepsTheLevelAtTop,
    /// 1 toggles the first output in the modes 1 and 3 too.
    TogglesInEveryMode,
    /// And the second one in every mode.
    SecondOutputToggles,
    /// In mode 7 a counter above TOP goes to 0.
    TurnsAboveTop,
    /// In mode 5 with TOP at 0 the counter goes up.
    ZeroGoesOn,
    /// `TIMSK0` does nothing.
    AsksWithoutEnable,
    /// A zero clears a flag.
    ZerosClear,
    /// A flag stays when its interrupt is taken.
    TakingLeavesTheFlag,
    /// A flag that is cleared stays clear for the cycle.
    ClearingWins,
    /// The outputs survive a reset.
    KeepsItsOutputs,
}

pub type Bench = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    pub timer: Timer,
    wrong: Option<Wrong>,
    /// Whether the timer counts in the cycle of a store.
    pub counts_in_stores: bool,
    has_stayed: bool,
    cleared: u8,
}

const SHAPE: Shape = Shape {
    absent: &[(0x44, 0x0C), (0x45, 0xF0), (0x6E, 0xF8), (0x35, 0xF8)],
    read_only: &[],
};

impl Bench {
    pub fn new(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let odd = Odd {
            timer: Timer::new(TIMER_0),
            wrong,
            counts_in_stores: false,
            has_stayed: false,
            cleared: 0,
        };
        Self::of(odd, SHAPE, fault)
    }
}

impl Odd {
    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    /// COMnx1 and COMnx0 of both outputs, with 2 and 3 exchanged.
    fn exchanged(control: u8) -> u8 {
        control ^ (control >> 1 & 0b0101_0000)
    }

    /// Let one cycle pass, in which the timer counts or not.
    pub fn cycle(&mut self, counts: bool) {
        let before = self.timer.clone();
        let mode = before.mode();
        let (single, pulses) = (mode.slope == Slope::Single, mode.makes_pulses());
        let follows_ocra = mode.top == Top::Compare;
        let (was, compared) = (before.counter.count, before.counter.compared);
        let is_top = was == if follows_ocra { compared[0] } else { 0xFF };
        if counts {
            match self.wrong {
                Some(Wrong::WritesBlockNothing) => self.timer.counter.is_blocked = false,
                Some(Wrong::FastIgnoresOcr0a) if single && pulses => {
                    self.timer.control[1] &= !0b1000
                }
                Some(Wrong::ClearsAndSetsExchanged) if !pulses => {
                    self.timer.control[0] = Self::exchanged(before.control[0]);
                }
                Some(Wrong::PhasePulsesAreInverted) if !single => {
                    self.timer.control[0] = Self::exchanged(before.control[0]);
                }
                _ => {}
            }
            self.timer.cycle(true);
            if before.store.is_none() {
                self.timer.control = before.control;
            }
            self.afterwards(&before, is_top);
        } else {
            self.timer.cycle(false);
        }
        let now = &mut self.timer;
        match self.wrong {
            Some(Wrong::AlwaysWaits) if !(pulses || counts && now.counter.count == 0) => {
                now.counter.compared = compared;
            }
            Some(Wrong::FastNeverWaits) if single && pulses => {
                now.counter.compared = now.counter.written
            }
            Some(Wrong::PhaseWaitsForZero) if !single => {
                now.counter.compared = if counts && was == 0 {
                    now.counter.written
                } else {
                    compared
                };
            }
            Some(Wrong::ForgetsWhatWaits) if pulses && !now.mode().makes_pulses() => {
                (now.counter.compared, now.counter.written) = (compared, compared);
            }
            Some(Wrong::CountsWhatIsWritten) if counts && now.counter.is_blocked => {
                now.counter.count += 1
            }
            Some(Wrong::ClearingWins) => now.flags &= !self.cleared,
            Some(Wrong::TurnsAboveTop)
                if counts && single && pulses && follows_ocra && was > compared[0] =>
            {
                now.counter.count = 0;
            }
            _ => {}
        }
        self.cleared = 0;
    }

    /// What some of the wrong timers do with a clock in place of the model.
    fn afterwards(&mut self, before: &Timer, is_top: bool) {
        let mode = before.mode();
        let (single, pulses) = (mode.slope == Slope::Single, mode.makes_pulses());
        let (was, compared) = (before.counter.count, before.counter.compared);
        let now = &mut self.timer;
        let is = now.counter.count;
        let mut overflow = |is_set: bool| {
            now.flags = now.flags & !OVERFLOW | before.flags & OVERFLOW;
            if is_set {
                now.flags |= OVERFLOW;
            }
        };
        match self.wrong {
            Some(Wrong::OverflowsOneEarly) if !pulses => overflow(is == 0xFF),
            Some(Wrong::PhaseFlagsAtTop) if !single => overflow(is_top),
            Some(Wrong::PhaseFlagsOneEarly) if !single => overflow(is == 0),
            Some(Wrong::ClearsOneLate) if !pulses && mode.top == Top::Compare => {
                now.counter.count = if was == compared[0] + 1 { 0 } else { was + 1 };
            }
            Some(Wrong::ClearsAbove)
                if !pulses && mode.top == Top::Compare && was > compared[0] =>
            {
                now.counter.count = 0
            }
            Some(Wrong::StaysTwiceAtTheEnds) if !single => {
                self.has_stayed = (is_top || was == 0) && !self.has_stayed;
                if self.has_stayed {
                    *now = before.clone();
                }
            }
            Some(Wrong::ReservedModesStop)
                if matches!(before.control, [0 | 2, 0b1000..=0b1111]) =>
            {
                *now = before.clone()
            }
            Some(Wrong::MatchesOneEarly) => {
                now.flags &= OVERFLOW;
                for (which, compared) in compared.into_iter().enumerate() {
                    now.flags |=
                        before.flags & MATCH << which | (u8::from(is == compared) * MATCH) << which;
                }
            }
            Some(Wrong::BlockedRoundsEnd)
                if single && mode.top == Top::Compare && was == compared[0] =>
            {
                now.counter.count = 0
            }
            Some(Wrong::ZeroGoesOn) if !single && is_top && was == 0 => now.counter.count = 1,
            _ => {}
        }
        for (which, compared) in compared.into_iter().enumerate() {
            let action = before.action(which);
            let force = |now: &mut Timer, level| {
                now.counter
                    .force(which, if level { action ^ 1 } else { action })
            };
            match self.wrong {
                _ if !pulses || action < 2 => {}
                Some(Wrong::FastPulsesAreShorter) if single && is != 0 && is == compared => {
                    force(now, false)
                }
                Some(Wrong::FullPulsesHaveAGap) if single && is == 0 && was == compared => {
                    force(now, false)
                }
                Some(Wrong::NoPulseIsAPulse) if !single && was == 0 && compared == 0 => {
                    force(now, true)
                }
                Some(Wrong::KeepsTheLevelAtTop) if !single && is_top => {
                    now.counter.outputs &= !(1 << which);
                    now.counter.outputs |= before.counter.outputs & 1 << which;
                }
                _ => {}
            }
        }
    }

    pub fn select(&self) -> u8 {
        if self.is(Wrong::ChoosesEveryCycle) {
            1
        } else {
            self.timer.select()
        }
    }

    pub fn requests(&self) -> u8 {
        if self.is(Wrong::AsksWithoutEnable) {
            self.timer.flags
        } else {
            self.timer.requests()
        }
    }

    pub fn taken(&mut self, interrupts: u8) {
        if !self.is(Wrong::TakingLeavesTheFlag) {
            self.timer.taken(interrupts);
        }
    }

    pub fn outputs(&self) -> Override {
        let mut outputs = self.timer.outputs();
        match self.wrong {
            Some(Wrong::AlwaysHasThePins) => outputs.pins = 0b11,
            Some(Wrong::TogglesInEveryMode) => outputs.pins |= u8::from(self.timer.action(0) == 1),
            Some(Wrong::SecondOutputToggles) => {
                outputs.pins |= u8::from(self.timer.action(1) == 1) << 1
            }
            _ => {}
        }
        outputs
    }

    pub fn reset(&mut self) {
        let outputs = self.timer.counter.outputs;
        self.timer.reset();
        if self.is(Wrong::KeepsItsOutputs) {
            self.timer.counter.outputs = outputs;
        }
    }

    /// The register that this address reaches.
    fn place(&self, at: u16) -> u16 {
        match (self.wrong, at) {
            (Some(Wrong::RegistersExchanged), 0x47) => 0x48,
            (Some(Wrong::RegistersExchanged), 0x48) => 0x47,
            _ => at,
        }
    }
}

/// A store, and its cycle.
impl Registers for Odd {
    fn read(&mut self, at: u16) -> Option<u8> {
        self.timer.read(self.place(at))
    }

    fn write(&mut self, at: u16, data: u8, bits: u8) -> Option<()> {
        let data = if self.is(Wrong::ZerosClear) && at == 0x35 {
            !data
        } else {
            data
        };
        if at == 0x35 {
            self.cleared = data & bits;
        }
        self.timer.write(self.place(at), data, bits)?;
        self.cycle(self.counts_in_stores);
        for which in 0..2 {
            if at == 0x45 && data & bits & 0x80 >> which != 0 {
                let pulses = self.timer.mode().makes_pulses();
                if self.is(Wrong::ForcedMatchesSetTheFlag) && !pulses {
                    self.timer.flags |= MATCH << which;
                }
                if self.is(Wrong::ForcesEverywhere) && pulses {
                    self.timer.counter.force(which, self.timer.action(which));
                }
            }
        }
        Some(())
    }
}
