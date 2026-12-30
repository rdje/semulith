//! Blocks that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::atmega328p_bus::tests::{Bent, Fault, Shape};

/// A block that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the registers is broken.
    Bus(Fault),
    /// `ADCSRB` and `ADMUX` are exchanged.
    RegistersExchanged,
    /// The reference has 1023 steps.
    StepsOf1023,
    /// Half a step and more count as one.
    RoundsToTheNearest,
    /// A voltage from the reference on begins at 0 again.
    AboveBeginsAgain,
    /// The channels 14 and 15 are exchanged.
    LastTwoExchanged,
    /// The reserved channels have the sensor.
    ReservedIsTheSensor,
    /// AREF and AVCC are exchanged.
    SupplyAndPinExchanged,
    /// The reserved reference is AVCC.
    ReservedIsTheSupply,
    /// ADLAR does nothing.
    AlwaysToTheRight,
    /// The converter's clock has twice the rate.
    ClockIsTwiceAsFast,
    /// The first rising edge comes a whole period after the start of the prescaler.
    RisesAPeriodLater,
    /// A conversion does not wait for an edge.
    StartsAtOnce,
    /// A conversion takes 12 periods.
    TakesAPeriodLess,
    /// The voltage counts that is there at the end.
    TakesTheLastVoltage,
    /// The first conversion takes 13 periods.
    FirstIsAsTheOthers,
    /// ADIF stays 0.
    NoFlagAtTheEnd,
    /// ADIF ignores what is written.
    FlagStaysWithAOne,
    /// A one that is written wins against the end of a conversion.
    StoreWinsAgainstTheEnd,
    /// The interrupt does not need ADIE.
    AsksWithoutAdie,
    /// A change of the channel counts for the conversion on its way.
    ChannelChangesAtOnce,
    /// A new result reaches the registers at any time.
    NothingIsBlocked,
    /// A conversion does not need ADEN.
    GoesOnWhileOff,
    /// A start without power happens when the power comes.
    StartWaitsForPower,
    /// A zero in ADSC ends the conversion.
    ZeroEndsTheConversion,
    /// A one in ADSC starts the conversion anew.
    SecondStartBeginsAnew,
    /// A conversion does not start the next one.
    FreeStopsAfterOne,
    /// ADTS chooses the source before the right one.
    SourcesAreShifted,
    /// A flag that is 1 starts one conversion after the other.
    TriggersWhileItIsSet,
    /// ADATE comes before the detector of the edge.
    AutoSeesALevel,
    /// A trigger does not start the prescaler anew.
    TriggerKeepsThePrescaler,
    /// ADSC is 1 when the prescaler has started anew.
    TriggerShowsLater,
    /// Another rate counts for the next conversion.
    RateWaits,
    /// A sleep starts nothing.
    SleepStartsNothing,
    /// The comparator gets a pin while ADEN is 1.
    LendsWhileOn,
    /// `DIDR0` does nothing.
    CutsNothing,
    /// A reset does not change `ADCSRA`.
    ControlSurvivesAReset,
}

pub type Bench = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    pub converter: Converter,
    wrong: Option<Wrong>,
    /// What the next cycles bring.
    pub now: Inputs,
    /// A start that waits for the power.
    waits: bool,
    /// The rate that the conversion on its way began with.
    rate: u8,
}

const SHAPE: Shape = Shape {
    absent: &[(ADMUX, 0x10), (ADCSRB, 0xB8), (DIDR0, 0xC0)],
    read_only: &[],
};

impl Bench {
    pub fn new(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let odd = Odd {
            converter: Converter::new(),
            wrong,
            now: Inputs {
                pins: [0; 8],
                supply: 5_000_000,
                external: 5_120_000,
                reference: 1_100_000,
                sensor: 314_000,
                flags: 0,
            },
            waits: false,
            rate: 0,
        };
        Self::of(odd, SHAPE, fault)
    }
}

const fn left(work: Work) -> Option<u8> {
    match work {
        Work::Running(run) => Some(run.left),
        _ => None,
    }
}

impl Odd {
    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    pub fn reset(&mut self) {
        let control = self.converter.control;
        self.converter.reset();
        if self.is(Wrong::ControlSurvivesAReset) {
            self.converter.control = control;
        }
    }

    pub fn sleep(&mut self) {
        if !self.is(Wrong::SleepStartsNothing) {
            self.converter.sleep();
        }
    }

    pub fn requests(&self) -> bool {
        self.converter.requests() || self.is(Wrong::AsksWithoutAdie) && self.converter.is_complete
    }

    pub fn lends(&self) -> Option<usize> {
        let mut converter = self.converter.clone();
        if self.is(Wrong::LendsWhileOn) {
            converter.control &= !ENABLE;
        }
        converter.lends()
    }

    pub fn cuts_off(&self) -> u8 {
        if self.is(Wrong::CutsNothing) {
            0
        } else {
            self.converter.cuts_off()
        }
    }

    pub fn cycle(&mut self) {
        let mut now = self.now;
        let before = self.converter.clone();
        self.bend(&before, &mut now);
        self.converter.cycle(now);
        if self.is(Wrong::ClockIsTwiceAsFast) {
            self.converter.cycle(now);
        }
        if !matches!(before.written, Some((ADCSRA, _))) {
            self.converter.control = before.control;
        }
        self.bend_the_work(&before, now);
        self.bend_the_store(&before);
    }

    /// What is wrong before the cycle.
    fn bend(&mut self, before: &Converter, now: &mut Inputs) {
        let converter = &mut self.converter;
        let has_work = converter.work != Work::Rest;
        match self.wrong {
            Some(Wrong::RoundsToTheNearest) => {
                now.pins = now.pins.map(|pin| pin + now.external / 2048)
            }
            Some(Wrong::AboveBeginsAgain) => now.pins = now.pins.map(|pin| pin % now.external),
            Some(Wrong::SupplyAndPinExchanged) => {
                std::mem::swap(&mut now.supply, &mut now.external)
            }
            Some(Wrong::FirstIsAsTheOthers) => converter.is_warm = true,
            Some(Wrong::NothingIsBlocked) => converter.is_blocked = false,
            Some(Wrong::GoesOnWhileOff) if has_work => converter.control |= ENABLE,
            Some(Wrong::SourcesAreShifted) => now.flags <<= 1,
            Some(Wrong::TriggersWhileItIsSet) => converter.was_set = false,
            Some(Wrong::RateWaits) if left(converter.work).is_some() => {
                converter.control = converter.control & !RATE | self.rate;
            }
            Some(Wrong::RateWaits) => self.rate = converter.control & RATE,
            Some(Wrong::ChannelChangesAtOnce) => {
                if let Work::Running(run) = &mut converter.work {
                    run.select = before.select;
                }
            }
            Some(Wrong::FlagStaysWithAOne) => {
                if let Some((ADCSRA, data)) = &mut converter.written {
                    *data &= !COMPLETE;
                }
            }
            _ => {}
        }
    }

    /// What is wrong about the conversion on its way.
    fn bend_the_work(&mut self, before: &Converter, now: Inputs) {
        let converter = &mut self.converter;
        let has_moved = converter.work != before.work;
        let has_begun = has_moved && matches!(left(converter.work), Some(NORMAL | FIRST));
        let is_started = !before.has(ENABLE) || before.work == Work::Triggered(1);
        match self.wrong {
            Some(Wrong::RisesAPeriodLater) if is_started => {
                converter.prescaler = 128 - converter.half()
            }
            Some(Wrong::TriggerKeepsThePrescaler) if before.work == Work::Triggered(1) => {
                converter.prescaler = (before.prescaler + 1) % 128;
            }
            Some(Wrong::StartsAtOnce) if converter.work == Work::Waiting => converter.begin(),
            Some(Wrong::FreeStopsAfterOne) if has_begun && left(before.work).is_some() => {
                converter.work = Work::Rest
            }
            Some(Wrong::NoFlagAtTheEnd) => converter.is_complete &= before.is_complete,
            Some(Wrong::AutoSeesALevel) => converter.was_set &= before.has(AUTO),
            _ => {}
        }
        let Work::Running(run) = &mut converter.work else {
            return;
        };
        let is_taken = has_moved && run.left == LEFT_AT_THE_SAMPLE;
        match self.wrong {
            Some(Wrong::TakesAPeriodLess) if has_begun => run.left -= 2,
            Some(Wrong::TakesTheLastVoltage) => run.value = number(run.select, now),
            Some(Wrong::StepsOf1023) if is_taken => {
                run.value = (u32::from(run.value) * 1023 / 1024) as u16
            }
            Some(Wrong::LastTwoExchanged) if is_taken && run.select & 0xF >= 14 => {
                run.value = number(run.select ^ 1, now)
            }
            Some(Wrong::ReservedIsTheSensor) if is_taken && matches!(run.select & 0xF, 9..=13) => {
                run.value = number(run.select & 0xF0 | 8, now);
            }
            Some(Wrong::ReservedIsTheSupply) if is_taken && run.select >> 6 == 2 => {
                run.value = number(run.select ^ 0xC0, now)
            }
            _ => {}
        }
    }

    /// What is wrong about a store to `ADCSRA`.
    fn bend_the_store(&mut self, before: &Converter) {
        let Some((ADCSRA, data)) = before.written else {
            return;
        };
        let (is_on, starts) = (data & ENABLE != 0, data & START != 0);
        let converter = &mut self.converter;
        match self.wrong {
            Some(Wrong::StoreWinsAgainstTheEnd) if data & COMPLETE != 0 => {
                converter.is_complete = false
            }
            Some(Wrong::GoesOnWhileOff) if !is_on => {
                (converter.work, converter.prescaler) = (before.work, before.prescaler)
            }
            Some(Wrong::StartWaitsForPower) if !is_on => self.waits |= starts,
            Some(Wrong::StartWaitsForPower) if self.waits => {
                (converter.work, self.waits) = (Work::Waiting, false)
            }
            Some(Wrong::ZeroEndsTheConversion) if !starts => converter.work = Work::Rest,
            Some(Wrong::SecondStartBeginsAnew) if starts => converter.work = Work::Waiting,
            _ => {}
        }
    }

    fn place(&self, at: u16) -> u16 {
        match at {
            ADCSRB if self.is(Wrong::RegistersExchanged) => ADMUX,
            ADMUX if self.is(Wrong::RegistersExchanged) => ADCSRB,
            _ => at,
        }
    }
}

/// A store and its cycle.
impl Registers for Odd {
    fn read(&mut self, at: u16) -> Option<u8> {
        let select = self.converter.select;
        if self.is(Wrong::AlwaysToTheRight) && matches!(at, ADCL | ADCH) {
            self.converter.select &= !LEFT;
        }
        let value = self.converter.read(self.place(at));
        self.converter.select = select;
        let is_hidden =
            self.is(Wrong::TriggerShowsLater) && matches!(self.converter.work, Work::Triggered(_));
        value.map(|value| {
            if at == ADCSRA && is_hidden {
                value & !START
            } else {
                value
            }
        })
    }

    fn write(&mut self, at: u16, data: u8, bits: u8) -> Option<()> {
        self.converter.write(self.place(at), data, bits)?;
        self.cycle();
        Some(())
    }
}
