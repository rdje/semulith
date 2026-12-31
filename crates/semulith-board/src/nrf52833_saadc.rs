//! The analog-to-digital converter of the nRF52833 (product specification, §6.21), unit `nrf52833-saadc-lab-v0`. It turns
//! the voltages at up to eight pins into numbers, and stores these in the memory without the processor.
//!
//! The model gets its voltages from outside: [`Converter::set_pin`] for the eight pins, and [`Converter::set_supply`] for the
//! two supplies. [`Converter::advance`] lets cycles of 16 MHz pass. A channel first listens to its inputs for a time, and then its
//! voltage is converted.
//!
//! The product specification leaves these points open. A board that composes the block answers each in its
//! `board.sexp`; until one does, the model does this:
//!
//! - `TASK-OTHER`, `TASK-READ`, `EVENT-OTHER`, `INTERRUPT-END`, `ACCESS-OTHER`, `RESERVED`, `RESERVED-BITS`: as
//!   [`crate::nrf52_bus`] says.
//! - `SWITCH-TASKS`: a task does nothing while the converter is off.
//! - `SWITCH-BUSY`: a converter that is turned off drops what it does, without an event.
//! - `START-TIME`: `STARTED` happens at once.
//! - `START-AGAIN`: a further start drops what goes on, and the new buffer begins.
//! - `SAMPLE-IDLE`: `SAMPLE` does nothing before a start, or when the buffer is full.
//! - `SAMPLE-BUSY`: it does nothing while a conversion goes on.
//! - `CONVERSION-TIME`: a conversion takes 2 microseconds after its time for listening.
//! - `SETTINGS-WHEN`: the time for listening counts from its beginning. The voltages and the other settings of a channel are
//!   read at its end.
//! - `SETTING-OTHER`: a value that no table names is like the highest one that is named. An input without a name is one to
//!   which nothing is connected.
//! - `LOOSE`: an input at which nothing drives has 0 V, if no resistor of the converter says otherwise.
//! - `EXACT`: there is no noise, and no error of the gain or of the offset.
//! - `ROUND`: a result is rounded down.
//! - `RANGE`: a voltage outside the range gives the lowest or the highest result.
//! - `AVERAGE-ROUND`: an average is rounded down.
//! - `LIMIT-AVERAGE`: the limits are for what goes to the memory, not for each part of an average.
//! - `END-WITHIN`: when the buffer is full, the channels that are left are not converted.
//! - `EMPTY`: a buffer for no results is full with its start.
//! - `AMOUNT-WHEN`: `AMOUNT` changes with `END` and with `STOPPED`.
//! - `STOP-IDLE`: `STOPPED` happens at once, also if nothing goes on.
//! - `TIMER-FIRST`: the timer takes its first sample one period after the start.
//! - `TIMER-FULL`: it goes on when the buffer is full, and a further start does not disturb it.
//! - `TIMER-TASK`: with the timer, `SAMPLE` takes a sample all the same.
//! - `TIMER-SHORT`: a period has 80 cycles at least.
//! - `CALIBRATE-TIME`: a calibration takes 42 microseconds, as long as the longest conversion.
//! - `CALIBRATE-BUSY`: it does not begin during a conversion, and no conversion begins during it.
//! - `STATUS-CALIBRATE`: `STATUS` is 1 during it too.
//! - `OUTSIDE`: as [`crate::nrf52_dma`] says.
use crate::nrf52_bus::{Block, Kind, Signals};
use crate::nrf52_dma::{self as dma, Buffer, Ram};

/// The task that takes over a buffer for results.
pub const START: u32 = 0;
/// That converts each channel once.
pub const SAMPLE: u32 = 1;
/// That ends everything.
pub const STOP: u32 = 2;
/// That measures the converter's own error.
pub const CALIBRATEOFFSET: u32 = 3;

/// The event of a buffer that has been taken over.
pub const STARTED: u32 = 0;
/// Of one that is full.
pub const END: u32 = 1;
/// Of a conversion that is done.
pub const DONE: u32 = 2;
/// Of a result that goes to the memory.
pub const RESULTDONE: u32 = 3;
/// Of a calibration that is done.
pub const CALIBRATEDONE: u32 = 4;
/// Of a converter that has stopped.
pub const STOPPED: u32 = 5;
/// Of a result of the first channel that is not below its high limit. The next one is for its low limit, and those of the other channels follow.
pub const LIMITH: u32 = 6;

/// Offset of the register that says whether a conversion goes on.
pub const STATUS: u64 = 0x400;
/// Of the switch.
pub const ENABLE: u64 = 0x500;
/// Of the positive input of the first channel. Its other three registers follow, and then those of the next channel.
pub const PSELP: u64 = 0x510;
/// Of its negative input.
pub const PSELN: u64 = 0x514;
/// Of its settings.
pub const CONFIG: u64 = 0x518;
/// Of its limits.
pub const LIMIT: u64 = 0x51C;
/// Of the number of bits of a result.
pub const RESOLUTION: u64 = 0x5F0;
/// Of the number of conversions for one result.
pub const OVERSAMPLE: u64 = 0x5F4;
/// Of the timer.
pub const SAMPLERATE: u64 = 0x5F8;
/// Of the address of the buffer. Its size and the number of results follow.
pub const RESULT_PTR: u64 = 0x62C;

/// How many channels there are.
pub const CHANNELS: usize = 8;
/// How many pins the converter can listen to.
pub const PINS: usize = (VDD - PIN) as usize;

/// The values of `PSELP` and `PSELN` for the first pin, for the supply, and for a fifth of the high supply.
const PIN: u32 = 1;
const VDD: u32 = 9;
const VDDH: u32 = 13;
/// The bits of `CONFIG`, and those of `SAMPLERATE`.
const CONFIG_BITS: u32 = 0x0117_1733;
const RATE_BITS: u32 = 0x17FF;

/// Cycles of a microsecond.
const MICROSECOND: u64 = 16;
/// Microseconds in which a channel listens to its inputs.
const LISTENS: [u64; 6] = [3, 5, 10, 15, 20, 40];
/// Those of a conversion.
const CONVERTS: u64 = 2;
/// Those of a calibration.
const CALIBRATES: u64 = 42;
/// The gains.
const GAINS: [(i64, i64); 8] = [
    (1, 6),
    (1, 5),
    (1, 4),
    (1, 3),
    (1, 2),
    (1, 1),
    (2, 1),
    (4, 1),
];
/// The converter's own reference, in microvolts.
const REFERENCE: i64 = 600_000;
/// The shortest period of the timer.
const SHORTEST: u32 = 80;

const KIND: Kind = Kind {
    tasks: 0xF,
    events: 0x3F_FFFF,
    shortcuts: &[],
    has_inten: true,
};

/// A channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Channel {
    /// `PSELP` and `PSELN`.
    inputs: [u32; 2],
    config: u32,
    limit: u32,
}

impl Channel {
    const NEW: Self = Self {
        inputs: [0; 2],
        config: 0x0002_0000,
        limit: 0x7FFF_8000,
    };

    const fn is_on(&self) -> bool {
        self.inputs[0] != 0
    }

    /// Whether the difference of two inputs counts, and not one against the ground.
    const fn is_differential(&self) -> bool {
        self.config >> 20 & 1 == 1
    }

    /// Whether one `SAMPLE` brings a whole average.
    const fn is_burst(&self) -> bool {
        self.config >> 24 == 1
    }
}

/// What goes on. The numbers are cycles that are left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Rests,
    /// A channel listens to its inputs.
    Listens(usize, u64),
    /// Its result is on the way.
    Converts(usize, u64, i64),
    Calibrates(u64),
}

/// The converter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Converter {
    signals: Signals,
    is_on: bool,
    channels: [Channel; CHANNELS],
    resolution: u32,
    oversample: u32,
    rate: u32,
    /// The buffer, counted in bytes. Two of them are a result.
    buffer: Buffer,

    phase: Phase,
    /// The conversions for the next result: their number and their sum.
    part: (u32, i64),
    /// Cycles until the timer takes a sample, while it runs.
    timer: Option<u64>,

    /// Microvolts at the pins. Nothing drives one without a number.
    pins: [Option<i32>; PINS],
    /// Those of the supply and of the high supply.
    supply: [i32; 2],
}

impl Default for Converter {
    fn default() -> Self {
        Self::new()
    }
}

impl Converter {
    /// The converter after a reset. Nothing drives its pins, and it has a supply of 3 volts.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            signals: Signals::new(),
            is_on: false,
            channels: [Channel::NEW; CHANNELS],
            resolution: 1,
            oversample: 0,
            rate: 0,
            buffer: Buffer::new(),
            phase: Phase::Rests,
            part: (0, 0),
            timer: None,
            pins: [None; PINS],
            supply: [3_000_000; 2],
        }
    }

    /// The chip is reset. The voltages stay.
    pub fn reset(&mut self) {
        *self = Self {
            pins: self.pins,
            supply: self.supply,
            ..Self::new()
        };
    }

    /// The voltage at an input, 0 for `AIN0`, in microvolts. `None` if nothing drives it.
    pub fn set_pin(&mut self, input: usize, microvolts: Option<i32>) {
        self.pins[input] = microvolts;
    }

    /// The supply at VDD and that at VDDH, in microvolts.
    pub fn set_supply(&mut self, vdd: i32, vddh: i32) {
        self.supply = [vdd, vddh];
    }

    /// Whether anything goes on that needs time.
    #[must_use]
    pub fn is_working(&self) -> bool {
        self.phase != Phase::Rests || self.timer.is_some()
    }

    /// Whether a channel looks at its voltage in the next cycle. Before that nobody needs to know what is at the pins.
    #[must_use]
    pub const fn is_about_to_look(&self) -> bool {
        matches!(self.phase, Phase::Listens(_, 1))
    }

    /// How many bytes went to a place without data RAM. A guest cannot see it.
    #[must_use]
    pub const fn strays(&self) -> u64 {
        self.buffer.strays()
    }

    /// Cycles of 16 MHz pass.
    pub fn advance(&mut self, cycles: u64, ram: &mut dyn Ram) {
        let mut left = cycles;
        while left > 0 && self.is_working() {
            let quiet = match &self.phase {
                Phase::Rests => left,
                Phase::Listens(_, quiet)
                | Phase::Converts(_, quiet, _)
                | Phase::Calibrates(quiet) => *quiet,
            };
            let now = quiet.min(self.timer.unwrap_or(left)).min(left);
            left -= now;
            self.pass(now, ram);
        }
    }

    /// So many cycles pass, at most those until something happens.
    fn pass(&mut self, cycles: u64, ram: &mut dyn Ram) {
        match &mut self.phase {
            Phase::Rests => {}
            Phase::Listens(channel, left) => {
                *left -= cycles;
                if *left == 0 {
                    let channel = *channel;
                    let result = self.result(channel);
                    self.phase = Phase::Converts(channel, CONVERTS * MICROSECOND, result);
                }
            }
            Phase::Converts(channel, left, result) => {
                *left -= cycles;
                if *left == 0 {
                    let (channel, result) = (*channel, *result);
                    self.phase = Phase::Rests;
                    self.converted(channel, result, ram);
                }
            }
            Phase::Calibrates(left) => {
                *left -= cycles;
                if *left == 0 {
                    self.phase = Phase::Rests;
                    self.happen(CALIBRATEDONE);
                }
            }
        }
        if let Some(left) = &mut self.timer {
            *left -= cycles;
            if *left == 0 {
                *left = period(self.rate);
                self.sample();
            }
        }
    }

    /// Each channel is converted, from the first one on.
    fn sample(&mut self) {
        if self.phase == Phase::Rests && self.buffer.is_open() {
            self.listen(0);
        }
    }

    /// The first channel from this one on that is there listens to its inputs.
    fn listen(&mut self, from: usize) {
        let next = (from..CHANNELS).find(|n| self.channels[*n].is_on());
        self.phase = next.map_or(Phase::Rests, |channel| {
            let time = (self.channels[channel].config >> 16 & 7) as usize;
            let time = LISTENS[time.min(LISTENS.len() - 1)];
            Phase::Listens(channel, time * MICROSECOND)
        });
    }

    /// The voltage at an input as its channel sees it. `ladder` says which of its two resistors are there.
    fn voltage(&self, input: u32, ladder: u32) -> i64 {
        let [vdd, vddh] = self.supply;
        let driven = match input {
            PIN..VDD => self.pins[(input - PIN) as usize],
            VDD => Some(vdd),
            VDDH => Some(vddh / 5),
            _ => None,
        };
        let loose = match ladder {
            2 => vdd,
            3 => vdd / 2,
            _ => 0,
        };
        driven.unwrap_or(loose).into()
    }

    /// What a channel's voltage gives (§6.21.3).
    fn result(&self, channel: usize) -> i64 {
        let channel = &self.channels[channel];
        let config = channel.config;
        let is_differential = channel.is_differential();
        let mut voltage = self.voltage(channel.inputs[0], config & 3);
        if is_differential {
            voltage -= self.voltage(channel.inputs[1], config >> 4 & 3);
        }
        let (gain, part) = GAINS[(config >> 8 & 7) as usize];
        // A quarter of the supply, or the converter's own reference.
        let (reference, quarters) = if config >> 12 & 1 == 1 {
            (i64::from(self.supply[0]).max(1), 4)
        } else {
            (REFERENCE, 1)
        };
        let bits = 8 + 2 * self.resolution.min(3) - u32::from(is_differential);
        let range = 1 << bits;
        let result = (voltage * gain * quarters * range).div_euclid(part * reference);
        result.clamp(-range, range - 1)
    }

    /// A conversion is done.
    fn converted(&mut self, channel: usize, result: i64, ram: &mut dyn Ram) {
        self.happen(DONE);
        let wanted = 1 << self.oversample.min(8);
        self.part = (self.part.0 + 1, self.part.1 + result);
        let is_whole = self.part.0 >= wanted;
        if is_whole {
            let (count, sum) = std::mem::take(&mut self.part);
            self.gives(channel, sum.div_euclid(count.into()), ram);
        }
        if !self.buffer.is_open() {
            return;
        }
        let is_again = !is_whole && self.channels[channel].is_burst();
        self.listen(if is_again { channel } else { channel + 1 });
    }

    /// A result goes to the memory.
    fn gives(&mut self, channel: usize, result: i64, ram: &mut dyn Ram) {
        self.happen(RESULTDONE);
        for byte in (result as i16).to_le_bytes() {
            self.buffer.put(ram, byte);
        }
        let limit = self.channels[channel].limit;
        let (low, high) = (i64::from(limit as i16), i64::from((limit >> 16) as i16));
        let event = LIMITH + 2 * channel as u32;
        if result >= high {
            self.happen(event);
        }
        if result <= low {
            self.happen(event + 1);
        }
        self.fills();
    }

    /// The buffer may be full.
    fn fills(&mut self) {
        if self.buffer.is_done() {
            self.buffer.end();
            self.happen(END);
        }
    }

    /// Nothing goes on any more.
    fn drops(&mut self) {
        (self.phase, self.part) = (Phase::Rests, (0, 0));
    }
}

/// Cycles between two samples of the timer.
fn period(rate: u32) -> u64 {
    (rate & 0x7FF).max(SHORTEST).into()
}

/// Which channel's register this is, and which of its four.
fn of_a_channel(offset: u64) -> Option<(usize, u64)> {
    let at = offset.checked_sub(PSELP)?;
    let channel = (at / 16) as usize;
    (channel < CHANNELS && at.is_multiple_of(4)).then_some((channel, PSELP + at % 16))
}

impl Block for Converter {
    fn kind(&self) -> &'static Kind {
        &KIND
    }

    fn signals(&mut self) -> &mut Signals {
        &mut self.signals
    }

    fn start(&mut self, task: u32) {
        if !self.is_on {
            return;
        }
        match task {
            START => {
                self.drops();
                self.buffer.begin();
                if self.rate >> 12 == 1 && self.timer.is_none() {
                    self.timer = Some(period(self.rate));
                }
                self.happen(STARTED);
                self.fills();
            }
            SAMPLE => self.sample(),
            STOP => {
                self.drops();
                self.timer = None;
                self.buffer.end();
                self.happen(STOPPED);
            }
            _ => {
                if self.phase == Phase::Rests {
                    self.phase = Phase::Calibrates(CALIBRATES * MICROSECOND);
                }
            }
        }
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        if let Some((channel, register)) = of_a_channel(offset) {
            let channel = &self.channels[channel];
            return Some(match register {
                PSELP => channel.inputs[0],
                PSELN => channel.inputs[1],
                CONFIG => channel.config,
                _ => channel.limit,
            });
        }
        match offset {
            STATUS => Some((self.phase != Phase::Rests).into()),
            ENABLE => Some(self.is_on.into()),
            RESOLUTION => Some(self.resolution),
            OVERSAMPLE => Some(self.oversample),
            SAMPLERATE => Some(self.rate),
            _ => {
                let register = offset.checked_sub(RESULT_PTR)?;
                let data = self.buffer.read(register)?;
                match register {
                    dma::PTR => Some(data),
                    dma::MAXCNT | dma::AMOUNT => Some(data / 2),
                    _ => None,
                }
            }
        }
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        if let Some((channel, register)) = of_a_channel(offset) {
            let channel = &mut self.channels[channel];
            match register {
                PSELP => channel.inputs[0] = data & 0x1F,
                PSELN => channel.inputs[1] = data & 0x1F,
                CONFIG => channel.config = data & CONFIG_BITS,
                _ => channel.limit = data,
            }
            return Some(());
        }
        match offset {
            ENABLE => {
                self.is_on = data & 1 == 1;
                if !self.is_on {
                    self.drops();
                    self.timer = None;
                    self.buffer.forget();
                }
            }
            RESOLUTION => self.resolution = data & 7,
            OVERSAMPLE => self.oversample = data & 0xF,
            SAMPLERATE => self.rate = data & RATE_BITS,
            _ => {
                return match offset.checked_sub(RESULT_PTR)? {
                    dma::PTR => self.buffer.write(dma::PTR, data),
                    dma::MAXCNT => self.buffer.write(dma::MAXCNT, 2 * (data & 0x7FFF)),
                    _ => None,
                }
            }
        }
        Some(())
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
