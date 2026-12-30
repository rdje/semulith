//! Timers that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::atmega328p_bus::tests::{Bent, Fault, Shape};
use crate::atmega328p_timer::{MATCH, OVERFLOW};

/// A timer that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the registers is broken.
    Bus(Fault),
    /// `OCR1A` and `OCR1B` are exchanged.
    RegistersExchanged,
    /// The timer chooses every cycle, whatever `TCCR1B` says.
    ChoosesEveryCycle,
    /// A write to the high byte of the counter reaches it at once.
    HighBytesLandAtOnce,
    /// The high byte of the counter is read as it is now.
    HighBytesAreRead,
    /// A read of a compare register uses the shared byte.
    CompareReadsShare,
    /// A compare value keeps the bits that the mode does not use.
    KeepsUnusedBits,
    /// A clock in the cycle of a write to `TCNT1` counts from the new value.
    CountsWhatIsWritten,
    /// In mode 0 the overflow comes with 65,535.
    OverflowsOneEarly,
    /// In the modes 4 and 12 a round has a clock more.
    ClearsOneLate,
    /// Without two slopes a counter above TOP is cleared.
    ClearsAbove,
    /// The modes 14 and 15 are mode 7.
    FastIgnoresTheRegisters,
    /// With two slopes the counter stays at both ends for two clocks.
    StaysTwiceAtTheEnds,
    /// There the overflow comes at TOP.
    PhaseFlagsAtTop,
    /// In mode 13 nothing happens.
    ReservedModeStops,
    /// A match sets its flag when the counter gets there.
    MatchesOneEarly,
    /// A write to `TCNT1` blocks nothing.
    WritesBlockNothing,
    /// A blocked match ends the round of pulses all the same.
    BlockedPulsesEnd,
    /// And the one without pulses.
    BlockedRoundsEnd,
    /// After a write of 0 on the way down the counter stays for one clock.
    StaysAtAWrittenZero,
    /// A new compare value always waits for 0.
    AlwaysWaits,
    /// In the modes for pulses with one slope it never waits.
    FastNeverWaits,
    /// In the modes 1, 2, 3, 10 and 11 it waits for 0.
    PhaseWaitsForZero,
    /// In the modes 8 and 9 it waits for TOP.
    PhaseWaitsForTop,
    /// A value that waits is lost with the mode.
    ForgetsWhatWaits,
    /// `ICR1` can be written in every mode.
    Icr1IsAlwaysWritten,
    /// A new value of `ICR1` waits for the end of the round.
    Icr1Waits,
    /// No flag comes when `ICR1` ends the round.
    Icf1NeverComesAtTop,
    /// 2 sets an output without pulses, and 3 clears it.
    ClearsAndSetsExchanged,
    /// Both outputs always have their pins.
    AlwaysHasThePins,
    /// A forced match sets the flag too.
    ForcedMatchesSetTheFlag,
    /// A match can be forced in every mode.
    ForcesEverywhere,
    /// With one slope a pulse is a clock shorter.
    FastPulsesAreShorter,
    /// There the match at TOP comes after the beginning of the pulse.
    FullPulsesHaveAGap,
    /// With two slopes 2 and 3 are exchanged.
    PhasePulsesAreInverted,
    /// There a match at 0 sets the output.
    NoPulseIsAPulse,
    /// There nothing happens to an output at TOP.
    KeepsTheLevelAtTop,
    /// 1 toggles the first output in every mode for pulses.
    TogglesInEveryMode,
    /// In mode 15 a counter above TOP goes to 0.
    TurnsAboveTop,
    /// With two slopes and TOP at 0 the counter goes up.
    ZeroGoesOn,
    /// The other edge captures.
    CapturesTheOtherEdge,
    /// A capture comes a cycle later.
    CapturesOneLate,
    /// A capture takes the count after the clock.
    CapturesTheNextCount,
    /// ICNC1 does nothing.
    NoiseIsCaptured,
    /// Another choice of the edge captures.
    NewEdgesCapture,
    /// An edge captures also where `ICR1` is TOP.
    CapturesOverTop,
    /// `TIMSK1` does nothing.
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
    /// The input one cycle ago, and what `ICR1` was when this round began.
    level: bool,
    top: u16,
}

const SHAPE: Shape = Shape {
    absent: &[
        (0x80, 0x0C),
        (0x81, 0x20),
        (0x82, 0xFF),
        (0x6F, 0xD8),
        (0x36, 0xD8),
    ],
    read_only: &[],
};

impl Bench {
    pub fn new(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let odd = Odd {
            timer: Timer::new(),
            wrong,
            counts_in_stores: false,
            has_stayed: false,
            cleared: 0,
            level: false,
            top: 0,
        };
        Self::of(odd, SHAPE, fault)
    }
}

/// What a timer does in a mode.
struct Way {
    single: bool,
    pulses: bool,
    /// TOP is one of the two registers that a program writes.
    follows: bool,
    top: u16,
}

impl Way {
    fn of(timer: &Timer) -> Self {
        let mode = timer.mode();
        Self {
            single: mode.slope == Slope::Single,
            pulses: mode.makes_pulses(),
            follows: !matches!(mode.top, Top::Fixed(_)),
            top: match mode.top {
                Top::Fixed(top) | Top::Register(top) => top,
                Top::Compare => timer.counter.compared[0],
            },
        }
    }
}

impl Odd {
    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    /// COM1x1 and COM1x0 of both outputs, with 2 and 3 exchanged.
    fn exchanged(control: u8) -> u8 {
        control ^ (control >> 1 & 0b0101_0000)
    }

    /// Let one cycle pass, in which the timer counts or not.
    pub fn cycle(&mut self, counts: bool) {
        let mut before = self.timer.clone();
        let Way {
            single,
            pulses,
            follows,
            top,
        } = Way::of(&before);
        let was = before.counter.count;
        match self.wrong {
            Some(Wrong::CapturesOneLate) => {
                (before.input.level, self.level) = (self.level, before.input.level)
            }
            Some(Wrong::Icr1Waits) if was != 0 && follows => before.captured = self.top,
            _ => {}
        }
        let (level, captured) = (self.timer.input.level, self.timer.captured);
        self.timer.input.level = before.input.level;
        self.timer.captured = before.captured;
        if counts {
            let now = &mut self.timer;
            match self.wrong {
                Some(Wrong::WritesBlockNothing) => now.counter.is_blocked = false,
                Some(Wrong::BlockedPulsesEnd) if pulses && follows && was == top => {
                    now.counter.is_blocked = false
                }
                Some(Wrong::BlockedRoundsEnd) if !pulses && follows && was == top => {
                    now.counter.is_blocked = false
                }
                Some(Wrong::FastIgnoresTheRegisters) if single && pulses && follows => {
                    now.control = [0b11, 0b1000]
                }
                Some(Wrong::ClearsAndSetsExchanged) if !pulses => {
                    now.control[0] = Self::exchanged(before.control[0])
                }
                Some(Wrong::PhasePulsesAreInverted) if !single => {
                    now.control[0] = Self::exchanged(before.control[0])
                }
                _ => {}
            }
            now.cycle(true);
            if before.store.is_none() {
                now.control = before.control;
            }
            self.afterwards(&before);
        } else {
            self.timer.cycle(false);
        }
        self.timer.input.level = level;
        if before.captured != captured {
            self.timer.captured = captured;
        }
        if self.timer.counter.count == 0 {
            self.top = self.timer.captured;
        }
        self.at_the_end(&before, counts);
        self.cleared = 0;
    }

    /// What some of the wrong timers do with the end of each cycle in place of the model.
    fn at_the_end(&mut self, before: &Timer, counts: bool) {
        let Way {
            single,
            pulses,
            follows,
            top,
        } = Way::of(before);
        let (was, compared) = (before.counter.count, before.counter.compared);
        let now = &mut self.timer;
        let edge = {
            let mut input = before.input.clone();
            input.cycle(before.control[1] & NOISE != 0)
        };
        let mut capture = |count| {
            now.captured = count;
            now.flags |= CAPTURED;
        };
        match self.wrong {
            Some(Wrong::CapturesTheOtherEdge)
                if edge.is_some() && !matches!(before.mode().top, Top::Register(_)) =>
            {
                now.captured = before.captured;
                now.flags = now.flags & !CAPTURED | before.flags & CAPTURED;
                if edge != Some(before.control[1] & RISING != 0) {
                    now.captured = was;
                    now.flags |= CAPTURED;
                }
            }
            Some(Wrong::CapturesOverTop) if edge == Some(before.control[1] & RISING != 0) => {
                capture(was)
            }
            Some(Wrong::NewEdgesCapture) if (now.control[1] ^ before.control[1]) & RISING != 0 => {
                capture(was)
            }
            Some(Wrong::CapturesTheNextCount)
                if now.captured != before.captured && before.store.is_none() =>
            {
                now.captured = now.counter.count;
            }
            Some(Wrong::AlwaysWaits) if !pulses && now.counter.count != 0 => {
                now.counter.compared = compared
            }
            Some(Wrong::FastNeverWaits) if single && pulses => {
                now.counter.compared = now.counter.written
            }
            Some(Wrong::PhaseWaitsForZero)
                if !single && before.mode().update == Some(Moment::Top) =>
            {
                now.counter.compared = if counts && was == 0 {
                    now.counter.written
                } else {
                    compared
                };
            }
            Some(Wrong::PhaseWaitsForTop)
                if !single && before.mode().update == Some(Moment::Bottom) =>
            {
                now.counter.compared = if counts && was == top {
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
            Some(Wrong::TurnsAboveTop) if counts && single && pulses && follows && was > top => {
                now.counter.count = 0
            }
            _ => {}
        }
    }

    /// And what some do with a clock.
    fn afterwards(&mut self, before: &Timer) {
        let Way {
            single,
            pulses,
            follows,
            top,
        } = Way::of(before);
        let (was, compared) = (before.counter.count, before.counter.compared);
        let is_top = was == top;
        let now = &mut self.timer;
        let is = now.counter.count;
        let mut overflow = |is_set: bool| {
            now.flags = now.flags & !OVERFLOW | before.flags & OVERFLOW;
            if is_set {
                now.flags |= OVERFLOW;
            }
        };
        match self.wrong {
            Some(Wrong::OverflowsOneEarly) if !pulses => overflow(is == 0xFFFF),
            Some(Wrong::PhaseFlagsAtTop) if !single => overflow(is_top),
            Some(Wrong::ClearsOneLate) if !pulses && follows => {
                now.counter.count = if was == top + 1 { 0 } else { was + 1 };
            }
            Some(Wrong::ClearsAbove) if single && follows && was > top => now.counter.count = 0,
            Some(Wrong::Icf1NeverComesAtTop) => {
                now.flags = now.flags & !CAPTURED | before.flags & CAPTURED
            }
            Some(Wrong::StaysTwiceAtTheEnds) if !single => {
                self.has_stayed = (is_top || was == 0) && !self.has_stayed;
                if self.has_stayed {
                    *now = before.clone();
                }
            }
            Some(Wrong::StaysAtAWrittenZero)
                if before.counter.is_down && before.counter.is_blocked && was == 0 =>
            {
                *now = before.clone();
                (now.counter.is_down, now.counter.is_blocked) = (false, false);
            }
            Some(Wrong::ReservedModeStops)
                if matches!(before.control, [1, 0b1_1000..=0b1_1111]) =>
            {
                *now = before.clone()
            }
            Some(Wrong::MatchesOneEarly) => {
                now.flags &= !(MATCH | MATCH << 1);
                for (which, compared) in compared.into_iter().enumerate() {
                    now.flags |=
                        before.flags & MATCH << which | (u8::from(is == compared) * MATCH) << which;
                }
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
            (Some(Wrong::RegistersExchanged), 0x88..=0x8B) => at ^ 2,
            _ => at,
        }
    }
}

/// A store, and its cycle.
impl Registers for Odd {
    fn read(&mut self, at: u16) -> Option<u8> {
        let value = self.timer.read(self.place(at));
        match self.wrong {
            Some(Wrong::HighBytesAreRead) if at == TCNT1 + 1 => {
                Some((self.timer.counter.count >> 8) as u8)
            }
            Some(Wrong::CompareReadsShare) if at == OCR1A || at == OCR1B => {
                self.timer.shared =
                    (self.timer.counter.compare(usize::from(at - OCR1A) / 2) >> 8) as u8;
                value
            }
            _ => value,
        }
    }

    fn write(&mut self, at: u16, data: u8, bits: u8) -> Option<()> {
        let data = if self.is(Wrong::ZerosClear) && at == TIFR1 {
            !data
        } else {
            data
        };
        if at == TIFR1 {
            self.cleared = data & bits;
        }
        let word = u16::from_be_bytes([self.timer.shared, data]);
        self.timer.write(self.place(at), data, bits)?;
        if self.is(Wrong::NoiseIsCaptured) && at == TCCR1B {
            self.timer.store = Some((at, data & !NOISE));
        }
        self.cycle(self.counts_in_stores);
        let now = &mut self.timer;
        let pulses = now.mode().makes_pulses();
        match self.wrong {
            Some(Wrong::HighBytesLandAtOnce) if at == TCNT1 + 1 => {
                now.counter.count = now.counter.count & 0xFF | u16::from(data) << 8;
            }
            Some(Wrong::KeepsUnusedBits) if at == OCR1A || at == OCR1B => {
                now.counter.written[usize::from(at - OCR1A) / 2] = word;
            }
            Some(Wrong::Icr1IsAlwaysWritten) if at == ICR1 => now.captured = word,
            _ => {}
        }
        for which in 0..2 {
            if at == TCCR1C && data & bits & 0x80 >> which != 0 {
                match self.wrong {
                    Some(Wrong::ForcedMatchesSetTheFlag) if !pulses => now.flags |= MATCH << which,
                    Some(Wrong::ForcesEverywhere) if pulses => {
                        now.counter.force(which, now.action(which))
                    }
                    _ => {}
                }
            }
        }
        Some(())
    }
}
