//! Converters that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::nrf52_bus::tests::{Bent, Fault, Shape};
use crate::nrf52_bus::EVENTS;
use semulith_core::env::AccessWidth::W;

/// A converter that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// One of the rules that all devices share is broken.
    Bus(Fault),
    /// `PSELP` reads the negative input, and `PSELN` the positive one.
    RegistersExchanged,
    /// It works whatever `ENABLE` says.
    IsAlwaysOn,
    /// A task that comes while it is off starts when it is turned on.
    TasksWaitForTheSwitch,
    /// A converter that is turned off goes on until it is done.
    WorkOutlivesTheSwitch,
    /// Each start takes the first buffer again.
    StartKeepsTheOldBuffer,
    /// `STARTED` comes a microsecond after the start.
    StartedComesLater,
    /// Another address moves the buffer that is in use.
    NextBufferCountsAtOnce,
    /// A further start begins when the buffer is full.
    StartWaitsForTheBuffer,
    /// A channel without an input is converted too.
    EveryChannelIsThere,
    /// The channels take their turns from the highest one down.
    HighestChannelFirst,
    /// `SAMPLE` converts without a buffer.
    SamplesWithoutABuffer,
    /// A `SAMPLE` during a conversion counts after it.
    SampleWaitsForTheLast,
    /// A channel listens for 3 microseconds, whatever `TACQ` says.
    ListensForThreeMicroseconds,
    /// A conversion takes one microsecond.
    ConvertsInAMicrosecond,
    /// The voltage counts that was there when the channel began to listen.
    ReadsAtTheBeginning,
    /// Values without a name are like 0.
    OtherValuesAreLikeZero,
    /// The values for the pins mean the pin behind the right one.
    InputsAreShifted,
    /// The negative input counts for a channel without a difference too.
    NegativeInputAlwaysCounts,
    /// The positive input is taken from the negative one.
    DifferenceIsTurned,
    /// The resistors at the inputs do nothing.
    LadderIsMissing,
    /// A resistor halves the voltage of a pin that something drives.
    LadderWeighsOnThePin,
    /// An input that nothing drives has the voltage of the supply.
    LooseInputsAreHigh,
    /// The scale has one step less.
    ScaleIsShort,
    /// The highest gain comes first.
    GainsAreTurned,
    /// 0 in `REFSEL` means the supply, and 1 the converter's own reference.
    ReferencesExchanged,
    /// A result has 10 bits, whatever `RESOLUTION` says.
    TenBitsAlways,
    /// The sign of a difference is one bit more.
    SignIsOneMore,
    /// Each result is 3 too high.
    HasAnOffset,
    /// A result is rounded to the nearest number.
    RoundsToTheNearest,
    /// A voltage above the range begins again at 0.
    RangeWrapsAround,
    /// The high byte of a result comes first.
    HighByteFirst,
    /// Each result takes four bytes.
    EachResultHasAWord,
    /// `DONE` happens with a result alone.
    DoneComesWithTheResult,
    /// `END` happens with each result.
    EndComesWithEachResult,
    /// The channels behind the last result are converted.
    RoundGoesOn,
    /// A buffer for no results makes no `END`.
    EmptyNeverEnds,
    /// `AMOUNT` counts bytes.
    AmountCountsBytes,
    /// `AMOUNT` counts while the buffer fills.
    AmountFollowsTheBuffer,
    /// A result is the last of its conversions.
    ResultIsTheLastOne,
    /// Each channel has an average of its own, also without `BURST`.
    EachChannelHasItsOwnAverage,
    /// An average is rounded up.
    AverageIsRoundedUp,
    /// `BURST` does nothing.
    BurstIsIgnored,
    /// A result that is equal to a limit is inside.
    LimitItselfIsInside,
    /// Each conversion for an average is compared with the limits.
    LimitsSeeEachPart,
    /// `STOP` waits until the conversion is done.
    StopLetsItFinish,
    /// `STOP` makes no event if nothing goes on.
    IdleStopIsSilent,
    /// The timer needs two periods for each sample.
    TimerIsSlow,
    /// It takes the first sample with the start.
    TimerBeginsAtOnce,
    /// It stops when the buffer is full.
    TimerEndsWithTheBuffer,
    /// `SAMPLE` does nothing while the timer is chosen.
    TimerTakesTheTaskAway,
    /// A period can be shorter than 80 cycles.
    TimerRunsFaster,
    /// A calibration makes no event.
    CalibrationIsSilent,
    /// It takes no time.
    CalibratesAtOnce,
    /// It ends a conversion.
    CalibrationTakesOver,
    /// `STATUS` is 1 while the converter is on.
    StatusSaysOn,
    /// `STATUS` is 0 during a calibration.
    CalibrationLooksReady,
    /// What goes behind the memory is at its beginning.
    OutsideWrapsAround,
    /// A reset leaves the channels as they are.
    ChannelsSurvive,
}

/// A converter behind the bus of the chip.
pub type Port = Bent<Odd>;

/// Where the memory is, and how large.
pub const RAM: u32 = 0x2000_0000;
pub const SIZE: usize = 64;
/// What is in it before the first result.
pub const BLANK: u8 = 0x55;

/// The memory as this converter sees it.
struct View<'a> {
    memory: &'a mut [u8; SIZE],
    /// The address with which the converter works, and where it goes in truth.
    from: u32,
    to: u32,
    wrong: Option<Wrong>,
}

impl Ram for View<'_> {
    fn get(&mut self, _address: u32) -> Option<u8> {
        unreachable!("a converter reads nothing")
    }

    fn put(&mut self, address: u32, byte: u8) -> Option<()> {
        let mut at = address.wrapping_sub(self.from);
        match self.wrong {
            Some(Wrong::HighByteFirst) => at ^= 1,
            Some(Wrong::EachResultHasAWord) => at = at / 2 * 4 + at % 2,
            _ => {}
        }
        let mut place = self.to.wrapping_add(at).wrapping_sub(RAM) as usize;
        if self.wrong == Some(Wrong::OutsideWrapsAround) {
            place %= SIZE;
        }
        self.memory.get_mut(place).map(|place| *place = byte)
    }
}

/// The model with one rule broken.
pub struct Odd {
    pub converter: Converter,
    pub memory: [u8; SIZE],
    wrong: Option<Wrong>,
    /// The address of the buffer that is in use.
    begin: u32,
    /// The first buffer.
    first: Option<[u32; 2]>,
    /// Tasks that have come while the converter was off.
    waiting: Vec<u32>,
    /// A task that starts when it can.
    later: Option<u32>,
    /// Cycles until `STARTED` comes.
    delay: u64,
    /// The result that a channel would have had at its beginning.
    early: i64,
    /// The averages of the channels.
    parts: [(u32, i64); CHANNELS],
    /// Results since the start.
    count: u32,
}

impl Port {
    /// A converter after a reset, with 1.8 volts at each pin.
    pub fn fresh(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let shape = Shape {
            begins: (SAMPLE, |odd: &mut Odd| {
                std::mem::replace(&mut odd.converter.phase, Phase::Rests) != Phase::Rests
            }),
            written: &[
                (ENABLE, 1),
                (PSELP, 0x1F),
                (PSELN, 0x1F),
                (CONFIG, CONFIG_BITS),
                (LIMIT, u32::MAX),
                (0x580, 0x1F),
                (0x584, 0x1F),
                (0x588, CONFIG_BITS),
                (0x58C, u32::MAX),
                (RESOLUTION, 7),
                (OVERSAMPLE, 15),
                (SAMPLERATE, RATE_BITS),
                (RESULT_PTR, u32::MAX),
                (RESULT_PTR + 4, 0x7FFF),
            ],
            gaps: &[
                0x010, 0x07C, 0x158, 0x17C, 0x200, 0x2FC, 0x30C, 0x3FC, 0x404, 0x4FC, 0x504, 0x50C,
                0x590, 0x5EC, 0x5FC, 0x628, 0x638, 0xFFC,
            ],
            read_only: &[(STATUS, 1), (RESULT_PTR + 8, 0x7FFF)],
        };
        let mut converter = Converter::new();
        (0..PINS).for_each(|pin| converter.set_pin(pin, Some(1_800_000)));
        let odd = Odd {
            converter,
            memory: [BLANK; SIZE],
            wrong,
            begin: 0,
            first: None,
            waiting: Vec::new(),
            later: None,
            delay: 0,
            early: 0,
            parts: [(0, 0); CHANNELS],
            count: 0,
        };
        Self::new(odd, shape, fault)
    }

    /// One that is on and has a buffer for four results. The first channel listens to `AIN0` for 3 microseconds, with a range of 3.6 volts.
    pub fn started(wrong: Option<Wrong>) -> Self {
        let mut port = Self::fresh(wrong);
        port.block.converter.channels[0].inputs[0] = PIN;
        port.block.converter.channels[0].config = 0;
        port.block.converter.is_on = true;
        port.block.write(RESULT_PTR, RAM);
        port.block.write(RESULT_PTR + 4, 4);
        port.block.start(START);
        port.block.advance(32);
        port.block
            .converter
            .store(EVENTS, W, 0)
            .expect("it is a register");
        port.passed_on(0);
        port
    }
}

impl Odd {
    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    fn rests(&self) -> bool {
        self.converter.phase == Phase::Rests
    }

    pub fn reset(&mut self) {
        let channels = self.converter.channels;
        self.converter.reset();
        if self.is(Wrong::ChannelsSurvive) {
            self.converter.channels = channels;
        }
    }

    pub fn advance(&mut self, cycles: u64) {
        (0..cycles).for_each(|_| self.cycle());
    }

    fn cycle(&mut self) {
        if self.delay > 0 {
            self.delay -= 1;
            if self.delay == 0 {
                self.converter.happen(STARTED);
            }
        }
        let before = self.converter.phase;
        let wanted = 1 << self.converter.oversample.min(8);
        if let Phase::Converts(channel, 1, result) = before {
            let own = &mut self.parts[channel];
            let part = &mut self.converter.part;
            match self.wrong {
                Some(Wrong::EachChannelHasItsOwnAverage) => *part = std::mem::take(own),
                Some(Wrong::ResultIsTheLastOne) => part.1 = result * i64::from(part.0),
                Some(Wrong::AverageIsRoundedUp) if part.0 + 1 == wanted => {
                    part.1 += i64::from(wanted) - 1;
                }
                _ => {}
            }
        }
        let mut happened = self.works(|converter, view| converter.advance(1, view));
        if let Phase::Converts(channel, 1, result) = before {
            if self.is(Wrong::EachChannelHasItsOwnAverage) {
                self.parts[channel] = std::mem::take(&mut self.converter.part);
            }
            if self.is(Wrong::RoundGoesOn) && happened >> END & 1 == 1 {
                self.converter.listen(channel + 1);
            }
            if self.is(Wrong::LimitsSeeEachPart) {
                let limit = self.converter.channels[channel].limit;
                let event = LIMITH + 2 * channel as u32;
                happened |= u32::from(result >= i64::from((limit >> 16) as i16)) << event;
                happened |= u32::from(result <= i64::from(limit as i16)) << (event + 1);
            }
        }
        let has = |event: u32| happened >> event & 1 == 1;
        self.count += u32::from(has(RESULTDONE));
        match self.wrong {
            Some(Wrong::DoneComesWithTheResult) if !has(RESULTDONE) => happened &= !(1 << DONE),
            Some(Wrong::EndComesWithEachResult) if has(RESULTDONE) => happened |= 1 << END,
            Some(Wrong::TimerEndsWithTheBuffer) if has(END) => self.converter.timer = None,
            Some(Wrong::CalibrationIsSilent) => happened &= !(1 << CALIBRATEDONE),
            _ => {}
        }
        self.tells(happened);
        self.alters(before);
        self.looks(before);
        self.starts_late();
    }

    /// The model does something with its settings bent. The answer is what happened; no register keeps it yet.
    fn works(&mut self, act: impl FnOnce(&mut Converter, &mut View<'_>)) -> u32 {
        let before = self.converter.clone();
        self.bends();
        self.converter.signals.take_raised();
        let is_moved = self.is(Wrong::NextBufferCountsAtOnce);
        let to = before.buffer.read(dma::PTR).filter(|_| is_moved);
        let mut view = View {
            memory: &mut self.memory,
            from: self.begin,
            to: to.unwrap_or(self.begin),
            wrong: self.wrong,
        };
        act(&mut self.converter, &mut view);
        let happened = self.converter.signals.take_raised();
        let it = &mut self.converter;
        it.signals = before.signals;
        (it.channels, it.pins, it.supply) = (before.channels, before.pins, before.supply);
        (it.resolution, it.oversample, it.rate) =
            (before.resolution, before.oversample, before.rate);
        happened
    }

    fn tells(&mut self, happened: u32) {
        (0..32)
            .filter(|event| happened >> event & 1 == 1)
            .for_each(|event| self.converter.happen(event));
    }

    /// The settings as this converter understands them.
    fn bends(&mut self) {
        let it = &mut self.converter;
        let (pins, [vdd, _]) = (it.pins, it.supply);
        for channel in &mut it.channels {
            let config = channel.config;
            let set = |mask: u32, bits: u32| config & !mask | bits;
            let [positive, negative] = channel.inputs;
            let is_pin = (PIN..VDD).contains(&positive);
            let at = |input: u32| {
                pins.get(input.wrapping_sub(PIN) as usize)
                    .copied()
                    .flatten()
            };
            match self.wrong {
                Some(Wrong::EveryChannelIsThere) if positive == 0 => channel.inputs[0] = 31,
                Some(Wrong::ListensForThreeMicroseconds) => channel.config = set(7 << 16, 0),
                Some(Wrong::OtherValuesAreLikeZero) if config >> 16 & 7 > 5 => {
                    channel.config = set(7 << 16, 0);
                }
                Some(Wrong::InputsAreShifted) if is_pin => channel.inputs[0] = positive % 8 + 1,
                Some(Wrong::NegativeInputAlwaysCounts) if is_pin && config >> 20 & 1 == 0 => {
                    let less = at(negative).unwrap_or(0);
                    it.pins[(positive - PIN) as usize] = at(positive).map(|volts| volts - less);
                }
                Some(Wrong::DifferenceIsTurned) if config >> 20 & 1 == 1 => {
                    channel.inputs = [negative, positive];
                }
                Some(Wrong::LadderIsMissing) => channel.config = set(0x33, 0),
                Some(Wrong::LadderWeighsOnThePin) if is_pin && config & 3 != 0 => {
                    it.pins[(positive - PIN) as usize] = at(positive).map(|volts| volts / 2);
                }
                Some(Wrong::LooseInputsAreHigh) if is_pin && config & 3 == 0 => {
                    it.pins[(positive - PIN) as usize] = at(positive).or(Some(vdd));
                }
                Some(Wrong::GainsAreTurned) => channel.config = config ^ 7 << 8,
                Some(Wrong::ReferencesExchanged) => channel.config = config ^ 1 << 12,
                Some(Wrong::BurstIsIgnored) => channel.config = set(1 << 24, 0),
                Some(Wrong::LimitItselfIsInside) => {
                    let (low, high) = (channel.limit as i16, (channel.limit >> 16) as i16);
                    let (low, high) = (low.saturating_sub(1), high.saturating_add(1));
                    channel.limit = u32::from(high as u16) << 16 | u32::from(low as u16);
                }
                _ => {}
            }
        }
        match self.wrong {
            Some(Wrong::HighestChannelFirst) => it.channels.reverse(),
            Some(Wrong::OtherValuesAreLikeZero) => {
                if it.resolution > 3 {
                    it.resolution = 0;
                }
                if it.oversample > 8 {
                    it.oversample = 0;
                }
            }
            Some(Wrong::TenBitsAlways) => it.resolution = 1,
            Some(Wrong::TimerIsSlow) => it.rate += (it.rate & 0x7FF).min(0x7FF - (it.rate & 0x7FF)),
            _ => {}
        }
    }

    /// A conversion that has just begun has another result, or another time.
    fn alters(&mut self, before: Phase) {
        let (Phase::Listens(channel, _), Phase::Converts(_, left, result)) =
            (before, self.converter.phase)
        else {
            return;
        };
        let it = &self.converter;
        let is_differential = it.channels[channel].is_differential();
        let range = 1 << (8 + 2 * it.resolution.min(3) - u32::from(is_differential));
        // What the channel would give with other voltages.
        let other = |change: fn(i32) -> i32| {
            let mut other = it.clone();
            other.pins = it.pins.map(|volts| volts.map(change));
            other.result(channel)
        };
        let (mut time, mut found) = (left, result);
        match self.wrong {
            Some(Wrong::ConvertsInAMicrosecond) => time = MICROSECOND,
            Some(Wrong::ReadsAtTheBeginning) => found = self.early,
            Some(Wrong::ScaleIsShort) => found = (result * (range - 1)).div_euclid(range),
            Some(Wrong::SignIsOneMore) if is_differential => found = 2 * result,
            Some(Wrong::HasAnOffset) => found += 3,
            Some(Wrong::RoundsToTheNearest) => {
                found = (other(|volts| 2 * volts) + 1).div_euclid(2);
            }
            Some(Wrong::RangeWrapsAround) => {
                let whole = 4 * other(|volts| volts / 4);
                if whole >= range {
                    found = whole - range;
                }
            }
            _ => {}
        }
        self.converter.phase = Phase::Converts(channel, time, found);
    }

    /// A channel that begins to listen keeps what it would give now.
    fn looks(&mut self, before: Phase) {
        if let Phase::Listens(channel, left) = self.converter.phase {
            let was_there =
                matches!(before, Phase::Listens(same, more) if same == channel && more > left);
            if !was_there {
                self.early = self.converter.result(channel);
            }
        }
        // The shortest period stands in the timer at its beginning alone.
        let short = u64::from(self.converter.rate & 0x7FF).max(1);
        if self.is(Wrong::TimerRunsFaster) && self.converter.timer == Some(SHORTEST.into()) {
            self.converter.timer = Some(short.min(SHORTEST.into()));
        }
    }

    fn starts_late(&mut self) {
        let can = match self.later {
            Some(START) => !self.converter.buffer.is_open(),
            _ => self.rests(),
        };
        if can {
            if let Some(task) = self.later.take() {
                self.start(task);
            }
        }
    }
}

impl Block for Odd {
    fn kind(&self) -> &'static Kind {
        self.converter.kind()
    }

    fn signals(&mut self) -> &mut Signals {
        &mut self.converter.signals
    }

    fn start(&mut self, task: u32) {
        let is_on = self.converter.is_on;
        let is_open = self.converter.buffer.is_open();
        let is_timed = self.converter.rate >> 12 == 1;
        let is_idle = self.rests() && !is_open && self.converter.timer.is_none();
        match (self.wrong, task) {
            (Some(Wrong::TasksWaitForTheSwitch), _) if !is_on => return self.waiting.push(task),
            (Some(Wrong::StopLetsItFinish), STOP)
            | (Some(Wrong::SampleWaitsForTheLast), SAMPLE)
                if !self.rests() =>
            {
                self.later = Some(task);
                return;
            }
            (Some(Wrong::StartWaitsForTheBuffer), START) if is_open => {
                self.later = Some(task);
                return;
            }
            (Some(Wrong::SamplesWithoutABuffer), SAMPLE) if self.rests() && !is_open => {
                return self.converter.listen(0);
            }
            (Some(Wrong::TimerTakesTheTaskAway), SAMPLE) if is_timed => return,
            (Some(Wrong::CalibrationTakesOver), CALIBRATEOFFSET) => {
                self.converter.phase = Phase::Rests;
            }
            (Some(Wrong::IsAlwaysOn), _) => self.converter.is_on = true,
            _ => {}
        }
        let before = self.converter.phase;
        let registers =
            [dma::PTR, dma::MAXCNT].map(|at| self.converter.buffer.read(at).unwrap_or(0));
        let first = *self.first.get_or_insert(registers);
        let keeps_the_first = self.is(Wrong::StartKeepsTheOldBuffer);
        let taken = if keeps_the_first { first } else { registers };
        if task == START {
            (self.begin, self.count) = (taken[0], 0);
        }
        let set = |buffer: &mut Buffer, to: [u32; 2]| {
            buffer.write(dma::PTR, to[0]);
            buffer.write(dma::MAXCNT, to[1]);
        };
        set(&mut self.converter.buffer, taken);
        let had_a_timer = self.converter.timer.is_some();
        let mut happened = self.works(|converter, _| converter.start(task));
        set(&mut self.converter.buffer, registers);
        self.converter.is_on = is_on;
        match (self.wrong, task) {
            (Some(Wrong::StartedComesLater), START) => {
                happened &= !(1 << STARTED);
                self.delay = MICROSECOND;
            }
            (Some(Wrong::EmptyNeverEnds), START) => happened &= !(1 << END),
            (Some(Wrong::IdleStopIsSilent), STOP) if is_idle => happened = 0,
            (Some(Wrong::CalibratesAtOnce), CALIBRATEOFFSET) => {
                self.converter.phase = Phase::Rests;
                happened |= 1 << CALIBRATEDONE;
            }
            _ => {}
        }
        self.tells(happened);
        self.looks(before);
        if self.is(Wrong::TimerBeginsAtOnce) && task == START && is_timed && !had_a_timer {
            self.start(SAMPLE);
        }
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        let is_calibrating = matches!(self.converter.phase, Phase::Calibrates(_));
        let place = match of_a_channel(offset) {
            Some((_, PSELP | PSELN)) if self.is(Wrong::RegistersExchanged) => offset ^ 4,
            _ => offset,
        };
        let data = self.converter.read(place)?;
        Some(match (self.wrong, offset) {
            (Some(Wrong::StatusSaysOn), STATUS) => self.converter.is_on.into(),
            (Some(Wrong::CalibrationLooksReady), STATUS) if is_calibrating => 0,
            (Some(Wrong::AmountCountsBytes), AMOUNT) => 2 * data,
            (Some(Wrong::AmountFollowsTheBuffer), AMOUNT) => self.count,
            _ => data,
        })
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        let is_kept = self.is(Wrong::IsAlwaysOn) || self.is(Wrong::WorkOutlivesTheSwitch);
        if offset == ENABLE && is_kept {
            self.converter.is_on = data & 1 == 1;
            return Some(());
        }
        self.converter.write(offset, data)?;
        if self.converter.is_on {
            for task in std::mem::take(&mut self.waiting) {
                self.start(task);
            }
        }
        Some(())
    }
}

/// Offset of the number of results.
const AMOUNT: u64 = RESULT_PTR + dma::AMOUNT;
