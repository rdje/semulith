//! A pulse unit of the nRF52833 (product specification, §6.16), unit `nrf52833-pwm-lab-v0`: four pins that are high for a part of each period,
//! with values that come from the memory without the processor.
//!
//! [`Pulses::advance`] lets cycles of 16 MHz pass, and [`Pulses::outputs`] says which pins the unit drives, and to which level. The chip has
//! four such units. Tasks, events and interrupts are as [`crate::nrf52_bus`] says.
//!
//! The product specification leaves these points open. A board that composes the block answers each in its
//! `board.sexp`; until one does, the model does this:
//!
//! - `TASK-OTHER`, `TASK-READ`, `EVENT-OTHER`, `INTERRUPT-END`, `ACCESS-OTHER`, `RESERVED`: as [`crate::nrf52_bus`] says.
//! - `RESERVED-BITS`: they read 0 and ignore writes, but those of the registers for the pins keep what is written.
//! - `SWITCH-TASKS`: a task does nothing while the unit is off.
//! - `SWITCH-BUSY`: a unit that is turned off lets its pins go at once, without an event.
//! - `CLOCK-CHANGE`: new values of `MODE` and `PRESCALER` count at once, and the period keeps its place.
//! - `TOP-SMALL`: less than 3 in `COUNTERTOP`, or in its place in the memory, is like 3.
//! - `START-TIME`: the first period begins with the cycle after `SEQSTART`.
//! - `START-BUSY`: a sequence that is started while there are pulses begins with the next period, and the one before is over.
//! - `FETCH-WHEN`: values are read from the memory when the period begins in which they count. The memory is always fast enough.
//! - `CHAIN-WHEN`: `PTR` and `CNT` of a sequence that follows another one are read when it begins.
//! - `DECODER-CHANGE`: a new value counts from the next values on that are read.
//! - `COUNT-REST`: values that do not fill a group at the end of a sequence are not played. A sequence without a whole group lasts as long as
//!   one with a single group, and the pulses stay as they are.
//! - `FIRST-VALUE`: before any value is read, the pins are low.
//! - `WAVE-FOURTH`: the fourth pin keeps its last value in the mode in which the memory has the top of the counter.
//! - `STEP-TWICE`: several `NEXTSTEP` in a period are like one.
//! - `STOP-IDLE`: `STOPPED` happens at once if there are no pulses.
//! - `STOP-START`: a `STOP` takes back a start that has not begun. A start after it begins anew when the last period is over.
//! - `OUTSIDE`: a value from a place without data RAM is 0, and counted.
use crate::nrf52_bus::{Block, Kind, Shortcut, Signals};
use crate::nrf52_dma::Ram;

/// The task that ends the pulses with the period.
pub const STOP: u32 = 1;
/// That plays the first sequence. The next one plays the second.
pub const SEQSTART: u32 = 2;
/// That goes on to the next values.
pub const NEXTSTEP: u32 = 4;

/// The event of a unit that has stopped.
pub const STOPPED: u32 = 1;
/// Of the first sequence, when it begins. The next one is for the second.
pub const SEQSTARTED: u32 = 2;
/// Of the first sequence, when its last values are in use. The next one is for the second.
pub const SEQEND: u32 = 4;
/// Of the end of a period.
pub const PWMPERIODEND: u32 = 6;
/// Of the last sequence of a loop, when its last values are in use.
pub const LOOPSDONE: u32 = 7;

/// Offset of the switch.
pub const ENABLE: u64 = 0x500;
/// Of the register that says whether the counter also counts down.
pub const MODE: u64 = 0x504;
/// Of the highest value of the counter.
pub const COUNTERTOP: u64 = 0x508;
/// Of the prescaler.
pub const PRESCALER: u64 = 0x50C;
/// Of the way in which values are read and spread.
pub const DECODER: u64 = 0x510;
/// Of the number of loops.
pub const LOOP: u64 = 0x514;
/// Of the address of the first sequence. Its number of values, its further periods and its delay follow, and those of the second are at 0x540.
pub const SEQ: u64 = 0x520;
/// Of the first of the four registers for pins.
pub const PSEL: u64 = 0x560;

/// How many pins a unit has.
pub const CHANNELS: usize = 4;
/// The bits of a value that the counter is compared with.
const COMPARE: u16 = 0x7FFF;
/// The bit of one whose period begins high.
const FALLS: u16 = 0x8000;
/// The bits of a further number of periods.
const PERIODS: u32 = 0xFF_FFFF;
/// The lowest top of the counter.
const LOWEST: u32 = 3;

const fn to(bit: u32, event: u32, task: u32) -> Shortcut {
    Shortcut { bit, event, task }
}

static KIND: Kind = Kind {
    tasks: 0b1_1110,
    events: 0xFE,
    shortcuts: &[
        to(0, SEQEND, STOP),
        to(1, SEQEND + 1, STOP),
        to(2, LOOPSDONE, SEQSTART),
        to(3, LOOPSDONE, SEQSTART + 1),
        to(4, LOOPSDONE, STOP),
    ],
    has_inten: true,
};

/// The registers of a sequence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Sequence {
    pointer: u32,
    count: u32,
    /// Further periods for each value.
    refresh: u32,
    /// Those after the last one.
    delay: u32,
}

impl Sequence {
    const NEW: Self = Self {
        pointer: 0,
        count: 0,
        refresh: 1,
        delay: 0,
    };
}

/// What is left of a sequence.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Part {
    which: usize,
    address: u32,
    count: u32,
}

/// The counter within its period.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Wave {
    /// Cycles since its last step.
    phase: u32,
    /// Its steps in this period.
    steps: u32,
    top: u32,
}

/// A pulse unit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pulses {
    signals: Signals,
    is_on: bool,
    is_both_ways: bool,
    top: u32,
    prescaler: u32,
    decoder: u32,
    loops: u32,
    sequences: [Sequence; 2],
    pins: [u32; CHANNELS],

    wave: Option<Wave>,
    /// The values in use, and the top that came with them.
    values: [u16; CHANNELS],
    loaded_top: u32,
    /// The sequence that plays, and the periods for which its last values still stay.
    part: Part,
    left: u32,
    /// How often the second sequence has been played.
    played: u32,
    /// The last values stay for good.
    is_done: bool,

    /// A sequence that begins with the next period.
    next: Option<Part>,
    is_stopping: bool,
    /// `NEXTSTEP` came in this period.
    is_stepped: bool,
    strays: u64,
}

impl Default for Pulses {
    fn default() -> Self {
        Self::new()
    }
}

impl Pulses {
    /// The unit after a reset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            signals: Signals::new(),
            is_on: false,
            is_both_ways: false,
            top: 0x3FF,
            prescaler: 0,
            decoder: 0,
            loops: 0,
            sequences: [Sequence::NEW; 2],
            pins: [u32::MAX; CHANNELS],
            wave: None,
            values: [FALLS; CHANNELS],
            loaded_top: LOWEST,
            part: Part::default(),
            left: 0,
            played: 0,
            is_done: false,
            next: None,
            is_stopping: false,
            is_stepped: false,
            strays: 0,
        }
    }

    /// Whether there are pulses, or will be in the next cycle.
    #[must_use]
    pub const fn is_working(&self) -> bool {
        self.wave.is_some() || self.next.is_some()
    }

    /// The pins that the unit drives, and their levels.
    #[must_use]
    pub fn outputs(&self) -> [Option<(u32, bool)>; CHANNELS] {
        std::array::from_fn(|channel| {
            let pin = self.pins[channel];
            let is_there = pin >> 31 == 0;
            self.wave
                .filter(|_| is_there)
                .map(|wave| (pin & 0x3F, self.level(channel, wave)))
        })
    }

    /// How many bytes came from a place without data RAM. A guest cannot see it.
    #[must_use]
    pub const fn strays(&self) -> u64 {
        self.strays
    }

    /// Cycles of 16 MHz pass.
    pub fn advance(&mut self, cycles: u64, ram: &mut dyn Ram) {
        for _ in 0..cycles {
            if !self.is_working() {
                break;
            }
            self.cycle(ram);
        }
    }

    fn cycle(&mut self, ram: &mut dyn Ram) {
        if self.wave.is_none() {
            self.begins(ram);
        }
        let (prescaler, ways) = (self.prescaler, 1 + u32::from(self.is_both_ways));
        let Some(wave) = &mut self.wave else {
            return;
        };
        wave.phase += 1;
        if wave.phase >> prescaler == 0 {
            return;
        }
        wave.phase = 0;
        wave.steps += 1;
        if wave.steps < ways * wave.top {
            return;
        }
        self.happen(PWMPERIODEND);
        if self.is_stopping {
            self.rest();
            self.happen(STOPPED);
        }
        if self.wave.is_some() || self.next.is_some() {
            self.begins(ram);
        }
    }

    /// There are no pulses any more.
    fn rest(&mut self) {
        (self.wave, self.is_stopping) = (None, false);
    }

    /// A period begins.
    fn begins(&mut self, ram: &mut dyn Ram) {
        // It is there before anything happens: a shortcut may stop it.
        let wave = Wave {
            phase: 0,
            steps: 0,
            top: 0,
        };
        self.wave = Some(wave);
        let is_stepped = std::mem::take(&mut self.is_stepped);
        if let Some(part) = self.next.take() {
            (self.played, self.is_done) = (0, false);
            self.plays(part, ram);
        } else {
            self.goes_on(is_stepped, ram);
        }
        let top = if self.has_the_top() {
            self.loaded_top
        } else {
            self.top
        };
        let top = top.max(LOWEST);
        self.wave = Some(Wave { top, ..wave });
    }

    /// The next values, if it is time for them.
    fn goes_on(&mut self, is_stepped: bool, ram: &mut dyn Ram) {
        let is_time = if self.decoder >> 8 == 1 {
            is_stepped
        } else {
            let is_time = self.left == 0;
            self.left = self.left.saturating_sub(1);
            is_time
        };
        if self.is_done || !is_time {
            return;
        }
        if self.part.count > 0 {
            self.loads(ram);
        } else {
            self.plays(self.sequence(1 - self.part.which), ram);
        }
    }

    /// A sequence as its registers have it.
    const fn sequence(&self, which: usize) -> Part {
        let Sequence { pointer, count, .. } = self.sequences[which];
        Part {
            which,
            address: pointer,
            count,
        }
    }

    /// A sequence begins.
    fn plays(&mut self, part: Part, ram: &mut dyn Ram) {
        self.part = part;
        self.happen(SEQSTARTED + part.which as u32);
        self.loads(ram);
    }

    /// Whether the memory has the top of the counter too.
    const fn has_the_top(&self) -> bool {
        self.decoder & 3 == 3
    }

    /// The next group of values, and what follows from the last one.
    fn loads(&mut self, ram: &mut dyn Ram) {
        let size = [1, 2, 4, 4][(self.decoder & 3) as usize];
        if self.part.count >= size {
            let mut group = [0; CHANNELS];
            for value in &mut group[..size as usize] {
                *value = self.value(ram);
            }
            self.part.count -= size;
            let [a, b, c, d] = group;
            self.values = match self.decoder & 3 {
                0 => [a; CHANNELS],
                1 => [a, a, b, b],
                2 => group,
                _ => {
                    self.loaded_top = (d & COMPARE).into();
                    [a, b, c, self.values[3]]
                }
            };
        }
        let which = self.part.which;
        let Sequence { refresh, delay, .. } = self.sequences[which];
        self.left = refresh;
        if self.part.count >= size {
            return;
        }
        self.part.count = 0;
        self.left += delay;
        self.happen(SEQEND + which as u32);
        if self.loops == 0 {
            self.is_done = true;
        } else if which == 1 {
            self.played += 1;
            if self.played >= self.loops {
                self.is_done = true;
                self.happen(LOOPSDONE);
            }
        }
    }

    /// The next value from the memory.
    fn value(&mut self, ram: &mut dyn Ram) -> u16 {
        let bytes = [0, 1].map(|n| {
            let byte = ram.get(self.part.address.wrapping_add(n));
            self.strays += u64::from(byte.is_none());
            byte.unwrap_or(0)
        });
        self.part.address = self.part.address.wrapping_add(2);
        u16::from_le_bytes(bytes)
    }

    /// The level of a pin (§6.16.1).
    fn level(&self, channel: usize, wave: Wave) -> bool {
        let value = self.values[channel];
        let compare = u32::from(value & COMPARE);
        let is_before = wave.steps < compare;
        // On its way down the counter meets the value again.
        let is_behind = self.is_both_ways && wave.steps + compare >= 2 * wave.top;
        (is_before || is_behind) == (value & FALLS != 0)
    }
}

/// Which sequence's register this is, and which of its four.
const fn of_a_sequence(offset: u64) -> Option<(usize, u64)> {
    let at = offset.wrapping_sub(SEQ);
    if at < 0x40 && at % 0x20 < 0x10 {
        Some(((at / 0x20) as usize, at % 0x20 / 4))
    } else {
        None
    }
}

impl Block for Pulses {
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
            STOP => {
                self.next = None;
                self.is_stopping = self.wave.is_some();
                if !self.is_stopping {
                    self.happen(STOPPED);
                }
            }
            NEXTSTEP => self.is_stepped = self.wave.is_some(),
            _ => self.next = Some(self.sequence((task - SEQSTART) as usize)),
        }
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        if let Some((which, register)) = of_a_sequence(offset) {
            let sequence = &self.sequences[which];
            return Some(match register {
                0 => sequence.pointer,
                1 => sequence.count,
                2 => sequence.refresh,
                _ => sequence.delay,
            });
        }
        match offset {
            ENABLE => Some(self.is_on.into()),
            MODE => Some(self.is_both_ways.into()),
            COUNTERTOP => Some(self.top),
            PRESCALER => Some(self.prescaler),
            DECODER => Some(self.decoder),
            LOOP => Some(self.loops),
            PSEL..=0x56C => Some(self.pins[(offset - PSEL) as usize / 4]),
            _ => None,
        }
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        if let Some((which, register)) = of_a_sequence(offset) {
            let sequence = &mut self.sequences[which];
            match register {
                0 => sequence.pointer = data,
                1 => sequence.count = data & 0x7FFF,
                2 => sequence.refresh = data & PERIODS,
                _ => sequence.delay = data & PERIODS,
            }
            return Some(());
        }
        match offset {
            ENABLE => {
                self.is_on = data & 1 == 1;
                if !self.is_on {
                    self.rest();
                    self.next = None;
                }
            }
            MODE => self.is_both_ways = data & 1 == 1,
            COUNTERTOP => self.top = data & 0x7FFF,
            PRESCALER => self.prescaler = data & 7,
            DECODER => self.decoder = data & 0x103,
            LOOP => self.loops = data & 0xFFFF,
            PSEL..=0x56C => self.pins[(offset - PSEL) as usize / 4] = data,
            _ => return None,
        }
        Some(())
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
