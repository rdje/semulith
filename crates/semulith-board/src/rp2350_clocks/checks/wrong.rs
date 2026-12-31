//! Clock generators that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use super::{of, SOURCES};
use crate::rp2040_bus::tests::{Bent, Fault, Shape};
use std::ops::{Deref, DerefMut};

/// Clock generators that break one obligation and are the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the bus is broken.
    Bus(Fault),
    /// The registers of USB and the converter are exchanged.
    RegistersExchanged,
    /// The first two sources of USB's clock are exchanged.
    PllsExchanged,
    /// A value without a name is the first source.
    UnnamedIsTheFirst,
    /// A source that the data sheet only names is the PLL of USB.
    TestSourceIsAPll,
    /// A register with a test clock replaces the crystal.
    TestClockCounts,
    /// The reference clock's two sources are exchanged: the auxiliary one and the crystal.
    CrystalIsOne,
    /// `SELECTED` is the number of the source.
    SelectedIsANumber,
    /// The glitchless switch takes no time.
    SwitchesAtOnce,
    /// A second choice does not begin the two cycles anew.
    SwitchGoesOn,
    /// It waits for a source that stands.
    WaitsForTheSource,
    /// No glitch is counted.
    GlitchUncounted,
    /// A clock runs without `ENABLE`.
    AlwaysEnabled,
    /// `KILL` does nothing.
    KillIgnored,
    /// A killed clock does not come back.
    StaysKilled,
    /// The fraction of a divisor does not count.
    FractionIgnored,
    /// A divisor between 1 and 2 divides by 1.
    NothingBelowTwo,
    /// An integer part of 0 divides by 65,536 in every clock.
    ZeroIsTheSameForAll,
    /// `ENABLED` reads 0.
    GeneratorNotShown,
    /// `ENABLED` falls when the clock stands.
    EnabledMeansAClock,
    /// After a reset `SELECTED` of the system clock reads 1.
    SelectedAsTheTableSays,
    /// `DC50` divides by 2.
    CorrectionHalves,
    /// `ENABLED0` and `ENABLED1` read 0.
    EnabledReadsZero,
    /// A program can switch off the bus.
    BusCanBeStopped,
    /// The two bits read 1.
    AlwaysReadsOne,
    /// The switches for the sleep never hold.
    SleepIgnored,
    /// Nothing is revived.
    NeverRevives,
    /// The revival needs no `ENABLE`.
    RevivesUnasked,
    /// Only a clock that stands is revived.
    SlowIsFine,
    /// A revived clock is divided.
    RevivedIsDivided,
    /// `SELECTED` shows the reference clock after a revival.
    SelectedShowsTheReference,
    /// `FRCE` does nothing.
    ForceIgnored,
    /// `CLEAR` does nothing.
    NeverCleared,
    /// `CLEAR` holds nothing back.
    ClearWorksOnce,
    /// `INTE` holds back a forced interrupt too.
    ForceIsMasked,
    /// The result is in kHz without a fraction.
    ResultInKilohertz,
    /// Each step of the interval adds the same time.
    IntervalIsLinear,
    /// It knows how fast the reference clock is.
    KnowsTheReference,
    /// The result is exact after any time.
    ResultIsExact,
    /// A stated reference of 0 kHz never ends.
    NeverEndsWithoutReference,
    /// `FAST` and `SLOW` are exchanged.
    FastAndSlowExchanged,
    /// Only whole kHz are compared with the limits.
    FractionDoesNotCount,
    /// The last result stays until the next one.
    KeepsTheLastResult,
    /// A clock that stands is one of 0 Hz.
    StoppedClockPasses,
    /// A clock that stands ends the count at once.
    DiesAtOnce,
    /// A write of 0 starts nothing.
    NullDoesNotCount,
    /// `WAITING` is never set.
    NeverWaits,
    /// A second start waits for the first one's end.
    SecondStartIgnored,
    /// The system clock starts from the PLL.
    StartsFromThePll,
}

const SHAPE_OF_THE_BLOCK: Shape = Shape {
    plain: (SLEEP_EN0, u32::MAX),
    written: &[
        (SLEEP_EN0, u32::MAX),
        (SLEEP_EN1, 0x7FFF_FFFF),
        (WAKE_EN0, u32::MAX),
        (WAKE_EN1, 0x7FFF_FFFF),
        // With ENABLE, ENABLED is set too.
        (0x00, 0x1013_1DE0),
        (0x04, u32::MAX),
        (0x18, 0x1013_1DE0),
        (0x30, 0x63),
        (0x34, 0xFF_0000),
        (0x3C, 0xE1),
        (0x40, u32::MAX),
        (0x48, 0x1000_0CE0),
        (0x4C, 0x3_0000),
        (0x54, 0x1013_0CE0),
        (0x58, 0x3_0000),
        (0x60, 0x1013_0CE0),
        (0x64, 0xF_0000),
        (0x6C, 0x1013_0CE0),
        (0x70, 0xF_0000),
        (0x78, 3),
        (0x7C, 3),
        (0x80, 3),
        (RESUS_CTRL, 0x1_11FF),
        (FC0_REF_KHZ, 0xF_FFFF),
        (FC0_MIN_KHZ, 0x1FF_FFFF),
        (FC0_MAX_KHZ, 0x1FF_FFFF),
        (FC0_DELAY, 7),
        (FC0_INTERVAL, 0xF),
        (FC0_SRC, 0xFF),
        (INTE, 1),
        (INTF, 1),
    ],
    gaps: &[0xD4, 0xD8, 0x800, 0xFFC],
    read_only: &[
        (0x00, ENABLED),
        (0x08, u32::MAX),
        (0x14, u32::MAX),
        (0x20, u32::MAX),
        (0x2C, u32::MAX),
        (0x38, u32::MAX),
        (0x44, u32::MAX),
        (0x48, ENABLED),
        (0x50, u32::MAX),
        (0x5C, u32::MAX),
        (0x68, u32::MAX),
        (0x74, u32::MAX),
        (RESUS_STATUS, 0x1),
        (FC0_STATUS, 0x1111_1111),
        (FC0_RESULT, 0x3FFF_FFFF),
        (ENABLED0, u32::MAX),
        (ENABLED1, 0x7FFF_FFFF),
        (INTR, 0x1),
        (INTS, 0x1),
    ],
};

/// The generators under examination: the model, or the model with one thing wrong.
pub struct Odd {
    clocks: Clocks,
    wrong: Option<Wrong>,
    last_result: u32,
    was_killed: bool,
}

/// The same behind the bus.
pub struct Port(Bent<Odd>);

impl Deref for Port {
    type Target = Bent<Odd>;
    fn deref(&self) -> &Bent<Odd> {
        &self.0
    }
}

impl DerefMut for Port {
    fn deref_mut(&mut self) -> &mut Bent<Odd> {
        &mut self.0
    }
}

impl Port {
    pub fn started(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let mut odd = Odd {
            clocks: Clocks::new(),
            wrong,
            last_result: 0,
            was_killed: false,
        };
        odd.clocks.set_sources(SOURCES);
        odd.begins();
        Self(Bent::new(odd, SHAPE_OF_THE_BLOCK, fault))
    }
}

impl Odd {
    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    fn begins(&mut self) {
        if self.is(Wrong::StartsFromThePll) {
            self.clocks.sys_switch.now = 1;
            self.clocks.ctrl[Clock::Sys as usize] = 1;
        }
    }

    pub fn reset(&mut self) {
        self.clocks.reset();
        self.begins();
    }

    pub fn set_sources(&mut self, sources: Sources) {
        self.clocks.set_sources(sources);
    }

    pub fn set_asleep(&mut self, is_asleep: bool) {
        self.clocks
            .set_asleep(is_asleep && !self.is(Wrong::SleepIgnored));
    }

    /// The model, as it would be with the settings that wrong generators believe in.
    fn believed(&self) -> Clocks {
        let mut clocks = self.clocks.clone();
        let count = |clock: Clock| if (clock as usize) < 4 { 0xF } else { 7 };
        for clock in ALL {
            let aux = clocks.ctrl[clock as usize] >> 5 & count(clock);
            let ctrl = &mut clocks.ctrl[clock as usize];
            let has_enable = !matches!(clock, Clock::Ref | Clock::Sys);
            match self.wrong {
                Some(Wrong::PllsExchanged) if clock == Clock::Usb && aux < 2 => *ctrl ^= 1 << 5,
                Some(Wrong::UnnamedIsTheFirst) => {
                    let named = match clock {
                        Clock::Ref => 4,
                        Clock::Peri => 7,
                        Clock::Hstx => 5,
                        Clock::Sys | Clock::Usb | Clock::Adc => 6,
                        _ => 15,
                    };
                    if aux >= named {
                        *ctrl &= !(count(clock) << 5);
                    }
                }
                // In both lists the PLL of USB is one of the sources before.
                Some(Wrong::TestSourceIsAPll) => match (clock, aux) {
                    (Clock::Ref, 3) => *ctrl &= !(3 << 5),
                    (Clock::Gpout0 | Clock::Gpout1 | Clock::Gpout2 | Clock::Gpout3, 4 | 14) => {
                        *ctrl = *ctrl & !(0xF << 5) | 3 << 5;
                    }
                    _ => {}
                },
                Some(Wrong::AlwaysEnabled) if has_enable => *ctrl |= ENABLE,
                Some(Wrong::KillIgnored) if has_enable => *ctrl &= !KILL,
                Some(Wrong::StaysKilled) if has_enable && self.was_killed => *ctrl |= KILL,
                _ => {}
            }
            let div = &mut clocks.div[clock as usize];
            match self.wrong {
                Some(Wrong::FractionIgnored) => *div &= !0xFFFF,
                Some(Wrong::NothingBelowTwo) if *div >> WHOLE == 1 => *div = 1 << WHOLE,
                Some(Wrong::CorrectionHalves) if *ctrl & 1 << 12 != 0 => *div *= 2,
                _ => {}
            }
        }
        if self.is(Wrong::CrystalIsOne) && (1..3).contains(&clocks.ref_switch.now) {
            clocks.ref_switch.now ^= 3;
        }
        if self.is(Wrong::TestClockCounts) && clocks.test_clocks[0] == 2 {
            clocks.sources.xosc = clocks.sources.gpin0;
        }
        clocks
    }

    pub fn output(&self, clock: Clock) -> Option<u64> {
        let clocks = self.believed();
        let hz = clocks.output(clock);
        let div = u64::from(self.clocks.div[clock as usize]);
        match self.wrong {
            Some(Wrong::ZeroIsTheSameForAll) if div >> WHOLE == 0 => {
                let most = u64::from(Clocks::masks(clock).1 >> WHOLE) + 1;
                hz.map(|hz| (hz * most) >> WHOLE)
            }
            Some(Wrong::RevivedIsDivided) if clock == Clock::Sys && clocks.is_revived => {
                hz.map(|hz| (hz << WHOLE) / div)
            }
            _ => hz,
        }
    }

    pub fn enabled(&self) -> [u32; 2] {
        self.clocks.enabled()
    }

    pub fn glitches(&self) -> u64 {
        match self.wrong {
            Some(Wrong::GlitchUncounted) => 0,
            _ => self.clocks.glitches(),
        }
    }

    pub fn interrupt(&self) -> bool {
        match self.wrong {
            Some(Wrong::ForceIsMasked) => self.clocks.interrupt() && self.clocks.inte != 0,
            _ => self.clocks.interrupt(),
        }
    }

    pub fn advance(&mut self, cycles: u64) {
        let is_waiting = |clocks: &Clocks| {
            let src = clocks.ctrl[Clock::Sys as usize] & 1;
            src == 1 && clocks.sources.pll_sys.is_none()
        };
        match self.wrong {
            Some(Wrong::WaitsForTheSource) if is_waiting(&self.clocks) => {
                let kept = self.clocks.sys_switch;
                self.clocks.advance(cycles);
                self.clocks.sys_switch = kept;
            }
            Some(Wrong::KnowsTheReference) if self.clocks.counting.sum == 0 => {
                let stated = u64::from(self.clocks.ref_khz).max(1);
                let actual = self.clocks.output(Clock::Ref).unwrap_or(0) / 1_000;
                self.clocks.counting.left = self.clocks.counting.left * actual / stated;
                self.clocks.advance(cycles * actual / stated);
            }
            Some(Wrong::SlowIsFine) if self.clocks.output(Clock::Sys).is_some() => {
                let kept = self.clocks.resus;
                self.clocks.resus = 0;
                self.clocks.advance(cycles);
                self.clocks.resus = kept;
            }
            Some(Wrong::NeverRevives) => {
                let kept = self.clocks.resus;
                self.clocks.resus = 0;
                self.clocks.advance(cycles);
                self.clocks.resus = kept;
            }
            Some(Wrong::RevivesUnasked) => {
                let kept = self.clocks.resus;
                self.clocks.resus |= RESUS_ENABLE;
                self.clocks.advance(cycles);
                self.clocks.resus = kept;
            }
            Some(Wrong::ClearWorksOnce) => {
                let kept = self.clocks.resus;
                self.clocks.resus &= !CLEAR;
                self.clocks.advance(cycles);
                self.clocks.resus = kept;
            }
            Some(Wrong::NeverEndsWithoutReference) if self.clocks.ref_khz == 0 => {}
            Some(Wrong::StoppedClockPasses) => {
                let sources = self.clocks.sources;
                self.clocks.sources.pll_sys = sources.pll_sys.or(Some(0));
                self.clocks.advance(cycles);
                self.clocks.sources = sources;
            }
            _ => self.clocks.advance(cycles),
        }
        let count = &mut self.clocks.counting;
        if self.wrong == Some(Wrong::DiesAtOnce)
            && count.status & (RUNNING | DIED) == RUNNING | DIED
        {
            count.status = DONE | DIED | FAIL;
        }
        if count.status & DONE != 0 {
            self.last_result = count.result;
        }
    }

    fn place(&self, offset: u64) -> u64 {
        let (usb, adc) = (of(Clock::Usb, 0), of(Clock::Adc, 0));
        match offset {
            _ if self.wrong != Some(Wrong::RegistersExchanged) => offset,
            0x60..0x6C => offset - usb + adc,
            0x6C..0x78 => offset - adc + usb,
            _ => offset,
        }
    }
}

impl Block for Odd {
    fn read(&mut self, offset: u64) -> Option<u32> {
        let value = self.clocks.read(self.place(offset))?;
        let is_selected = offset == of(Clock::Ref, SELECTED) || offset == of(Clock::Sys, SELECTED);
        let is_running = self.clocks.counting.status & RUNNING != 0;
        let clock = ALL[(offset / CLOCK) as usize % 10];
        let is_ctrl = offset < CLOCKS_END && offset % CLOCK == CTRL;
        Some(match self.wrong {
            Some(Wrong::GeneratorNotShown) if is_ctrl => value & !ENABLED,
            Some(Wrong::EnabledMeansAClock) if is_ctrl && self.output(clock).is_none() => {
                value & !ENABLED
            }
            Some(Wrong::SelectedAsTheTableSays)
                if offset == of(Clock::Sys, SELECTED)
                    && self.clocks.ctrl[Clock::Sys as usize] == 2 << 5 | 1 =>
            {
                1
            }
            Some(Wrong::SelectedIsANumber) if is_selected && value != 0 => value.trailing_zeros(),
            Some(Wrong::SelectedShowsTheReference) if is_selected && self.clocks.is_revived => 1,
            Some(Wrong::EnabledReadsZero) if matches!(offset, ENABLED0 | ENABLED1) => 0,
            Some(Wrong::BusCanBeStopped) if offset == ENABLED0 => self.clocks.wake[0],
            Some(Wrong::AlwaysReadsOne) if offset == WAKE_EN0 => value | ALWAYS,
            Some(Wrong::ForceIsMasked) if offset == INTS => u32::from(self.interrupt()),
            Some(Wrong::ResultInKilohertz) if offset == FC0_RESULT => value >> 5,
            Some(Wrong::ResultIsExact) if offset == FC0_RESULT && value != 1_500 => {
                let hz = self.clocks.tested().unwrap_or(0);
                (hz * 32 / 1_000) as u32
            }
            Some(Wrong::KeepsTheLastResult) if offset == FC0_RESULT && is_running => {
                self.last_result
            }
            Some(Wrong::FastAndSlowExchanged) if offset == FC0_STATUS => {
                match value & (FAST | SLOW) {
                    0 => value,
                    _ => value ^ (FAST | SLOW),
                }
            }
            Some(Wrong::FractionDoesNotCount) if offset == FC0_STATUS && value & FAST != 0 => {
                match self.clocks.counting.result >> 5 {
                    khz if khz <= self.clocks.max_khz => DONE | PASS,
                    _ => value,
                }
            }
            Some(Wrong::NeverWaits) if offset == FC0_STATUS => value & !WAITING,
            _ => value,
        })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        let offset = self.place(offset);
        let before = self.clocks.clone();
        self.clocks.write(offset, change, data)?;
        let clocks = &mut self.clocks;
        let is_running = before.counting.status & RUNNING != 0;
        self.was_killed |= offset == of(Clock::Usb, CTRL) && data & KILL != 0;
        match (offset, self.wrong) {
            (0..CLOCKS_END, Some(Wrong::SwitchesAtOnce)) => {
                for (switch, clock, src) in [
                    (&mut clocks.ref_switch, Clock::Ref, 3),
                    (&mut clocks.sys_switch, Clock::Sys, 1),
                ] {
                    *switch = Switch {
                        now: clocks.ctrl[clock as usize] & src,
                        left: 0,
                    };
                }
            }
            (0..CLOCKS_END, Some(Wrong::SwitchGoesOn)) if before.ref_switch.left > 0 => {
                clocks.ref_switch.left = before.ref_switch.left;
            }
            (RESUS_CTRL, Some(Wrong::ForceIgnored)) => clocks.is_revived = before.is_revived,
            (RESUS_CTRL, Some(Wrong::NeverCleared)) => clocks.is_revived |= before.is_revived,
            (RESUS_CTRL, Some(Wrong::ClearWorksOnce)) => {
                clocks.is_revived |= clocks.resus & FRCE != 0;
            }
            (FC0_SRC, Some(Wrong::IntervalIsLinear)) => {
                clocks.counting.left = u64::from(clocks.ref_khz * (clocks.interval + 1)) / 1024;
            }
            (FC0_SRC, Some(Wrong::NullDoesNotCount)) if clocks.src == 0 => {
                clocks.counting = Count::default();
            }
            (FC0_SRC, Some(Wrong::SecondStartIgnored)) if is_running => {
                clocks.counting = before.counting;
            }
            _ => {}
        }
        Some(())
    }

    fn strays(&mut self) -> &mut u64 {
        self.clocks.strays()
    }
}
