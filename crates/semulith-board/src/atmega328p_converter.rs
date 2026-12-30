//! The analog-to-digital converter of the ATmega328P (data sheet, §24), unit `atmega328p-converter-lab-v0`: a voltage
//! becomes a number of ten bits.
//!
//! The number is the part that the voltage is of a reference, in steps of 1/1024. The converter finds it bit by bit,
//! in 13 periods of a clock of its own, which it divides from that of the processor. A program starts a conversion,
//! or a timer or another device does, or each one starts the next.
//!
//! [`Converter::cycle`] gets the voltages of one cycle, in microvolts, and the flags of the devices that can start a
//! conversion. The voltage that counts is the one 1.5 periods after the start.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`; until
//! one does, the model does this:
//!
//! - `EXACT`: the converter makes no error, and what is less than a step is left out.
//! - `ABOVE`: a voltage from the reference on gives 0x3FF.
//! - `CHANNEL-RESERVED`: the reserved channels have 0 V.
//! - `REFERENCE-RESERVED`: the reserved reference is the pin AREF.
//! - `CLOCK-PHASE`: the first rising edge comes half a period after the prescaler has started.
//! - `FLAG-TOGETHER`: the end of a conversion wins against a one that is written to ADIF in the same cycle.
//! - `START-OFF`: a one that is written to ADSC while ADEN is 0 does nothing.
//! - `START-AGAIN`: a one that is written to ADSC during a conversion does nothing.
//! - `TRIGGER-BIT`: ADSC is 1 from the cycle on in which the trigger is seen.
//! - `CHANGE`: another rate has its effect at once, also on a conversion on its way.
use crate::atmega328p_bus::Registers;

// Where the registers are, among the data.
/// The low byte of the result.
pub const ADCL: u16 = 0x78;
/// The high byte of the result.
pub const ADCH: u16 = 0x79;
/// The Control and Status Register A.
pub const ADCSRA: u16 = 0x7A;
/// The Control and Status Register B.
pub const ADCSRB: u16 = 0x7B;
/// The Multiplexer Selection Register.
pub const ADMUX: u16 = 0x7C;
/// The Digital Input Disable Register 0.
pub const DIDR0: u16 = 0x7E;

/// `ADCSRA`: ADEN, ADSC, ADATE, ADIF, ADIE and ADPS.
const ENABLE: u8 = 1 << 7;
const START: u8 = 1 << 6;
const AUTO: u8 = 1 << 5;
const COMPLETE: u8 = 1 << 4;
const INTERRUPTS: u8 = 1 << 3;
const RATE: u8 = 0b111;
/// `ADCSRB`: ACME and ADTS.
const LENDS: u8 = 1 << 6;
const SOURCE: u8 = 0b111;
/// `ADMUX`: ADLAR and the bit that is not there. REFS is above them, and MUX below.
const LEFT: u8 = 1 << 5;
const NOT_THERE: u8 = 1 << 4;
/// `DIDR0`: ADC5D to ADC0D.
const WITHOUT_DIGITAL: u8 = 0b11_1111;

/// Half periods of a conversion, of the first one after the converter was off, and those that are left when the voltage
/// is taken: 1.5 periods after the start, or 13.5.
const NORMAL: u8 = 26;
const FIRST: u8 = 50;
const LEFT_AT_THE_SAMPLE: u8 = 23;
/// The cycles from the edge of a trigger to the start of the prescaler.
const TRIGGER_DELAY: u8 = 3;
/// The largest number.
const HIGHEST: u16 = 0x3FF;

/// What a cycle brings: voltages in microvolts, and the flags of other devices.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Inputs {
    /// The pins ADC0 to ADC7.
    pub pins: [u32; 8],
    /// The voltage at AVCC.
    pub supply: u32,
    /// The voltage at AREF.
    pub external: u32,
    /// The voltage of the reference that the chip makes.
    pub reference: u32,
    /// The voltage of the temperature sensor.
    pub sensor: u32,
    /// Bit 1 to bit 7: the flags of the sources that ADTS can choose, as Table 24-6 has them.
    pub flags: u8,
}

/// A conversion on its way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Run {
    /// `ADMUX` as it was at the start.
    select: u8,
    left: u8,
    value: u16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Work {
    #[default]
    Rest,
    /// A trigger was seen, and the prescaler starts anew after so many cycles.
    Triggered(u8),
    /// The conversion starts with the next rising edge.
    Waiting,
    Running(Run),
}

/// The converter.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Converter {
    /// `ADCSRA` without ADSC and ADIF, `ADCSRB`, `ADMUX` and `DIDR0`.
    control: u8,
    source: u8,
    select: u8,
    without_digital: u8,
    /// ADIF.
    is_complete: bool,
    result: u16,
    /// `ADCL` was read, and `ADCH` not yet.
    is_blocked: bool,
    /// A conversion has been started since ADEN is 1.
    is_warm: bool,
    prescaler: u8,
    work: Work,
    /// The flag of the chosen source in the last cycle.
    was_set: bool,
    /// What a program writes in this cycle, and where.
    written: Option<(u16, u8)>,
}

impl Converter {
    /// After a reset.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A reset of the chip.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    const fn has(&self, bit: u8) -> bool {
        self.control & bit != 0
    }

    /// Half a period of the converter's clock, in cycles (Table 24-5).
    const fn half(&self) -> u8 {
        match self.control & RATE {
            0 => 1,
            rate => 1 << (rate - 1),
        }
    }

    /// Each conversion starts the next one.
    const fn runs_freely(&self) -> bool {
        self.has(AUTO) && self.source & SOURCE == 0
    }

    /// Let one cycle pass.
    pub fn cycle(&mut self, now: Inputs) {
        let was_complete = std::mem::take(&mut self.is_complete);
        let source = self.source & SOURCE;
        let is_set = if source == 0 {
            was_complete
        } else {
            now.flags >> source & 1 != 0
        };
        let was_set = std::mem::replace(&mut self.was_set, is_set);
        let is_edge = is_set && !was_set;
        if self.has(ENABLE) {
            if is_edge && source != 0 && self.has(AUTO) && self.work == Work::Rest {
                self.work = Work::Triggered(TRIGGER_DELAY);
            }
            self.prescaler = (self.prescaler + 1) % 128;
            let half = self.half();
            if self.prescaler.is_multiple_of(half) {
                self.edge(!(self.prescaler / half).is_multiple_of(2), now);
            }
            if let Work::Triggered(left) = &mut self.work {
                *left -= 1;
                if *left == 0 {
                    self.prescaler = 0;
                    self.work = Work::Waiting;
                }
            }
        }
        let is_complete = std::mem::replace(&mut self.is_complete, was_complete);
        if let Some((at, data)) = self.written.take() {
            self.land(at, data);
        }
        self.is_complete |= is_complete;
    }

    /// An edge of the converter's clock.
    fn edge(&mut self, is_rising: bool, now: Inputs) {
        match &mut self.work {
            Work::Waiting if is_rising => self.begin(),
            Work::Running(run) => {
                run.left -= 1;
                if run.left == LEFT_AT_THE_SAMPLE {
                    run.value = number(run.select, now);
                }
                if run.left == 0 {
                    let value = run.value;
                    self.end(value);
                }
            }
            _ => {}
        }
    }

    fn begin(&mut self) {
        let is_warm = std::mem::replace(&mut self.is_warm, true);
        self.work = Work::Running(Run {
            select: self.select,
            left: if is_warm { NORMAL } else { FIRST },
            value: 0,
        });
    }

    fn end(&mut self, value: u16) {
        self.is_complete = true;
        if !self.is_blocked {
            self.result = value;
        }
        if self.runs_freely() {
            self.begin();
        } else {
            self.work = Work::Rest;
        }
    }

    /// The processor stands still, in the mode for idling or in the one for less noise: a conversion starts.
    pub fn sleep(&mut self) {
        if self.has(ENABLE) && self.work == Work::Rest {
            self.work = Work::Waiting;
        }
    }

    fn land(&mut self, at: u16, data: u8) {
        match at {
            ADCSRA => {
                self.is_complete &= data & COMPLETE == 0;
                self.control = data & !(START | COMPLETE);
                if !self.has(ENABLE) {
                    (self.work, self.prescaler, self.is_warm) = (Work::Rest, 0, false);
                } else if data & START != 0 && self.work == Work::Rest {
                    self.work = Work::Waiting;
                }
            }
            ADCSRB => self.source = data & (LENDS | SOURCE),
            ADMUX => self.select = data & !NOT_THERE,
            _ => self.without_digital = data & WITHOUT_DIGITAL,
        }
    }

    /// Whether the converter asks for its interrupt.
    #[must_use]
    pub fn requests(&self) -> bool {
        self.is_complete && self.has(INTERRUPTS)
    }

    /// The processor has taken the interrupt.
    pub fn taken(&mut self) {
        self.is_complete = false;
    }

    /// The pin that takes the place of AIN1 at the comparator, if one does (Table 23-1).
    #[must_use]
    pub fn lends(&self) -> Option<usize> {
        (self.source & LENDS != 0 && !self.has(ENABLE)).then_some(usize::from(self.select & 7))
    }

    /// Whether ADC0 to ADC5 are cut off from the registers of their port, which read 0 for them then: bit 0 to bit 5.
    #[must_use]
    pub fn cuts_off(&self) -> u8 {
        self.without_digital
    }
}

/// The number for the voltage that `select` chooses, against the reference that it chooses.
fn number(select: u8, now: Inputs) -> u16 {
    let voltage = match select & 0xF {
        channel @ 0..=7 => now.pins[usize::from(channel)],
        8 => now.sensor,
        14 => now.reference,
        _ => 0,
    };
    let reference = match select >> 6 {
        1 => now.supply,
        3 => now.reference,
        _ => now.external,
    };
    if voltage >= reference {
        return HIGHEST;
    }
    (u64::from(voltage) * 1024 / u64::from(reference)) as u16
}

impl Registers for Converter {
    fn read(&mut self, at: u16) -> Option<u8> {
        let flag = |is: bool, bit| if is { bit } else { 0 };
        let shift = if self.select & LEFT != 0 { 6 } else { 0 };
        let [low, high] = (self.result << shift).to_le_bytes();
        Some(match at {
            ADCL => {
                self.is_blocked = true;
                low
            }
            ADCH => {
                self.is_blocked = false;
                high
            }
            ADCSRA => {
                self.control
                    | flag(self.work != Work::Rest, START)
                    | flag(self.is_complete, COMPLETE)
            }
            ADCSRB => self.source,
            ADMUX => self.select,
            DIDR0 => self.without_digital,
            _ => return None,
        })
    }

    /// SBI and CBI reach none of the registers, so every store writes all eight bits.
    fn write(&mut self, at: u16, data: u8, _bits: u8) -> Option<()> {
        matches!(at, ADCSRA..=ADMUX | DIDR0).then(|| self.written = Some((at, data)))
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
