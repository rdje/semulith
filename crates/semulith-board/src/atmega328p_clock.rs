//! The clock of the ATmega328P, its ways to sleep and the modules that a program shuts (data sheet, §9 and §10), unit
//! `atmega328p-clock-lab-v0`.
//!
//! Three bytes of fuses, which no program changes, say where the clock comes from and how long it needs to start.
//! [`Clock::cycle`] lets one cycle of the processor pass and says how long it was, in cycles of the source, because a
//! program can divide the clock. [`Clock::sleep`] is the instruction SLEEP, [`Mode`] says what still runs then and what
//! ends the sleep, and [`Clock::wake`] how long the clock needs to come back.
//!
//! Three things can only be changed by a sequence of two stores, so that a program that has gone wrong does not do it
//! by chance: the division, the place of the interrupt vectors, and the watch over the supply in a sleep.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`; until
//! one does, the model does this:
//!
//! - `SOURCE-RESERVED`: with the one reserved choice of the fuses the chip has no clock.
//! - `START-RESERVED`: a reserved start-up time is the longest one.
//! - `DIVIDE-RESERVED`: a reserved division reads back, and the clock stays as it was.
//! - `DIVIDE-TIME`: after the store one cycle has the old length, and the next one the new.
//! - `DIVIDE-BOTH`: a store with CLKPCE and another bit changes nothing.
//! - `CALIBRATE-RATE`: the oscillator inside keeps its 8 MHz, whatever OSCCAL holds.
//! - `SLEEP-RESERVED`: with a reserved mode SLEEP does nothing.
//! - `SLEEP-STANDBY`: the two standby modes work with every source.
//! - `SLEEP-TIMER2`: in extended standby timer 2 runs with either of its clocks, as in power-save.
//! - `WAKE-SHALLOW`: idle and noise reduction need no time to start the clock.
//! - `SUPPLY-READS`: BODSE reads 1 while it allows the next store, and BODS while a sleep would turn the watch off.
//! - `VECTORS-AGAIN`: a second one in IVCE starts the four cycles again.
use crate::atmega328p_bus::Registers;

// Where the registers are, among the data.
/// The Sleep Mode Control Register.
pub const SMCR: u16 = 0x53;
/// The MCU Control Register.
pub const MCUCR: u16 = 0x55;
/// The Clock Prescale Register.
pub const CLKPR: u16 = 0x61;
/// The Power Reduction Register.
pub const PRR: u16 = 0x64;
/// The Oscillator Calibration Register.
pub const OSCCAL: u16 = 0x66;

/// `SMCR`: SE.
const SLEEP_ENABLE: u8 = 1;
/// `MCUCR`: BODS, BODSE, PUD, IVSEL and IVCE.
const SUPPLY_OFF: u8 = 1 << 6;
const SUPPLY_KEY: u8 = 1 << 5;
const PULL_UPS_OFF: u8 = 1 << 4;
const VECTORS_MOVED: u8 = 1 << 1;
const VECTORS_KEY: u8 = 1;
/// `CLKPR`: CLKPCE.
const DIVIDE_KEY: u8 = 1 << 7;
/// `PRR`: PRTIM2, and the bit that is not there.
const TIMER_2: u8 = 1 << 6;
const NO_MODULE: u8 = 1 << 4;

/// How long a program has for the second store of a sequence, and how long BODS is active.
const TIME_FOR_THE_SECOND_STORE: u8 = 4;
const TIME_FOR_THE_SLEEP: u8 = 3;

/// The three bytes of fuses. A fuse that is programmed is 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fuses {
    /// The low byte: the source of the clock, the time to start, and the division by 8.
    pub low: u8,
    /// The high byte: the boot section, the watchdog, and what the pin RESET is.
    pub high: u8,
    /// The extended byte: the voltage below which the supply is too low.
    pub extended: u8,
}

impl Fuses {
    /// As Microchip ships the chip: the calibrated oscillator, divided by 8.
    pub const SHIPPED: Self = Self {
        low: 0x62,
        high: 0xD9,
        extended: 0xFF,
    };
}

/// Where the clock comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// A crystal or a resonator, with a small swing.
    Crystal,
    /// The same with the full swing.
    FullSwing,
    /// A watch crystal of 32.768 kHz.
    Watch,
    /// The oscillator inside of 128 kHz.
    Slow,
    /// The oscillator inside of 8 MHz, which a program can calibrate.
    Calibrated,
    /// A clock that the board gives.
    External,
}

impl Source {
    /// How fast it is, if the chip itself says so.
    fn hertz(self) -> Option<u32> {
        match self {
            Self::Slow => Some(128_000),
            Self::Calibrated => Some(8_000_000),
            _ => None,
        }
    }
}

/// The time that the clock needs before the first instruction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Delay {
    /// Cycles of the source.
    pub cycles: u32,
    /// Then cycles of the oscillator of the watchdog, which has about 128 kHz.
    pub watchdog: u32,
    /// All of it takes at least so long.
    pub microseconds: u32,
}

impl Fuses {
    /// CKSEL.
    #[must_use]
    pub fn source(self) -> Option<Source> {
        match self.low & 15 {
            8..=15 => Some(Source::Crystal),
            6 | 7 => Some(Source::FullSwing),
            4 | 5 => Some(Source::Watch),
            3 => Some(Source::Slow),
            2 => Some(Source::Calibrated),
            0 => Some(Source::External),
            _ => None,
        }
    }

    /// CKOUT: a pin gives the divided clock to the board.
    #[must_use]
    pub fn give_the_clock(self) -> bool {
        self.low & 1 << 6 == 0
    }

    /// CKDIV8.
    fn divide_by_8(self) -> bool {
        self.low & 1 << 7 == 0
    }

    /// BODLEVEL: something watches the supply.
    #[must_use]
    pub fn watch_the_supply(self) -> bool {
        self.extended & 7 != 7
    }

    /// CKSEL0 and SUT, which choose the times of a crystal together.
    fn times(self) -> usize {
        usize::from((self.low & 1) << 2 | self.low >> 4 & 3)
    }

    /// The cycles of the source after which the clock is steady again, from power-down and from power-save.
    #[must_use]
    pub fn start(self) -> u32 {
        const CRYSTAL: [u32; 8] = [258, 258, 1024, 1024, 1024, 16_384, 16_384, 16_384];
        match self.low & 15 {
            6..=15 => CRYSTAL[self.times()],
            4 => 1024,
            5 => 32_768,
            _ => 6,
        }
    }

    /// The time from the end of a reset to the first instruction.
    #[must_use]
    pub fn after_a_reset(self) -> Delay {
        const CRYSTAL: [u32; 8] = [512, 8192, 0, 512, 8192, 0, 512, 8192];
        const OTHERS: [u32; 4] = [0, 512, 8192, 8192];
        let others = OTHERS[self.times() & 3];
        // CKSEL without its lowest bit, which `times` looks at.
        let pair = self.low >> 1 & 7;
        let watchdog = match pair {
            3..=7 => CRYSTAL[self.times()],
            // Without a pin for the reset there has to be time to begin to program the chip.
            1 if self.high & 1 << 7 == 0 => others.max(512),
            _ => others,
        };
        Delay {
            cycles: self.start() + if pair == 2 { 4 } else { 14 },
            watchdog,
            microseconds: 0,
        }
    }
}

/// A way to sleep.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Only the processor stands still.
    Idle,
    /// ADC Noise Reduction: the clocks of the input and output pins stand still too.
    NoiseReduction,
    /// Every clock that the chip makes stands still.
    PowerDown,
    /// As power-down, but timer 2 can go on.
    PowerSave,
    /// As power-down, but the oscillator goes on.
    Standby,
    /// As power-save, but the oscillator goes on.
    ExtendedStandby,
}

/// What still runs in a sleep. The processor and the program memory never do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Running {
    /// Whatever has the clock of the devices.
    pub devices: bool,
    /// The analog to digital converter.
    pub converter: bool,
    /// Timer 2.
    pub timer2: bool,
    /// The source of the clock.
    pub source: bool,
}

/// What asks for an interrupt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// INT0, INT1 and the pins that interrupt together.
    Pins,
    /// The address of the chip on the two wires.
    Address,
    /// Timer 2 has an interrupt.
    Timer2,
    /// The EEPROM and the program memory are ready.
    Memory,
    /// A conversion is complete.
    Converter,
    /// The watchdog has an interrupt.
    Watchdog,
    /// Every other device.
    Other,
}

impl Mode {
    /// SM2 to SM0.
    fn of(select: u8) -> Option<Self> {
        match select & 7 {
            0 => Some(Self::Idle),
            1 => Some(Self::NoiseReduction),
            2 => Some(Self::PowerDown),
            3 => Some(Self::PowerSave),
            6 => Some(Self::Standby),
            7 => Some(Self::ExtendedStandby),
            _ => None,
        }
    }

    /// Whether the clocks of the devices and of the converter both stand still.
    fn is_deep(self) -> bool {
        !matches!(self, Self::Idle | Self::NoiseReduction)
    }

    /// What still runs. Timer 2 can have a clock of its own.
    #[must_use]
    pub fn running(self, is_timer2_apart: bool) -> Running {
        let saves = matches!(self, Self::PowerSave | Self::ExtendedStandby);
        let is_idle = self == Self::Idle;
        Running {
            devices: is_idle,
            converter: !self.is_deep(),
            timer2: is_idle || saves || self == Self::NoiseReduction && is_timer2_apart,
            source: match self {
                Self::PowerDown => false,
                Self::PowerSave => !is_timer2_apart,
                _ => true,
            },
        }
    }

    /// Whether an interrupt with this cause ends the sleep.
    #[must_use]
    pub fn ends_with(self, cause: Cause, is_timer2_apart: bool) -> bool {
        match cause {
            Cause::Pins | Cause::Address | Cause::Watchdog => true,
            Cause::Timer2 => self.running(is_timer2_apart).timer2,
            Cause::Memory | Cause::Converter => !self.is_deep(),
            Cause::Other => self == Self::Idle,
        }
    }
}

/// So many cycles in which something is allowed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Window(u8);

impl Window {
    /// Allow it for `cycles` cycles after this one.
    pub(crate) fn open(&mut self, cycles: u8) {
        self.0 = cycles + 1;
    }

    pub(crate) fn is_open(self) -> bool {
        self.0 != 0
    }

    pub(crate) fn close(&mut self) {
        *self = Self::default();
    }

    /// Let one cycle pass.
    pub(crate) fn cycle(&mut self) {
        self.0 = self.0.saturating_sub(1);
    }
}

/// The clock, the sleep and the modules that are shut.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clock {
    fuses: Fuses,
    /// The calibration of the factory, which each reset loads.
    factory: u8,
    /// `SMCR`, `PRR` and `OSCCAL`, CLKPS, and what stays of `MCUCR`: PUD and IVSEL.
    sleep: u8,
    shut: u8,
    calibration: u8,
    divide: u8,
    control: u8,
    /// What a program writes in this cycle, and where.
    written: Option<(u16, u8)>,
    /// How long this cycle is, in cycles of the source.
    length: u32,
    /// CLKPCE, IVCE and BODSE, and BODS.
    may_divide: Window,
    may_move: Window,
    may_leave_the_supply: Window,
    leaves_the_supply: Window,
    /// The vectors have been moved, and no instruction has come since.
    has_moved: bool,
    /// The sleep, and whether nothing watches the supply in it.
    asleep: Option<(Mode, bool)>,
}

impl Clock {
    /// A chip with these fuses, and the byte with which the factory has calibrated its oscillator.
    #[must_use]
    pub fn new(fuses: Fuses, factory: u8) -> Self {
        let divide = if fuses.divide_by_8() { 3 } else { 0 };
        Self {
            fuses,
            factory,
            sleep: 0,
            shut: 0,
            calibration: factory,
            divide,
            control: 0,
            written: None,
            length: 1 << divide,
            may_divide: Window::default(),
            may_move: Window::default(),
            may_leave_the_supply: Window::default(),
            leaves_the_supply: Window::default(),
            has_moved: false,
            asleep: None,
        }
    }

    /// A reset of the chip, which ends a sleep too. [`Fuses::after_a_reset`] says how long it takes to start.
    pub fn reset(&mut self) {
        *self = Self::new(self.fuses, self.factory);
    }

    /// The fuses.
    #[must_use]
    pub fn fuses(&self) -> Fuses {
        self.fuses
    }

    /// How fast the source is, if it is inside of the chip.
    #[must_use]
    pub fn hertz(&self) -> Option<u32> {
        self.fuses.source().and_then(Source::hertz)
    }

    /// Let one cycle of the processor pass, and say how many cycles of the source it took.
    pub fn cycle(&mut self) -> u32 {
        let length = self.length;
        if self.divide <= 8 {
            self.length = 1 << self.divide;
        }
        if let Some((at, data)) = self.written.take() {
            self.store(at, data);
        }
        for window in [
            &mut self.may_divide,
            &mut self.may_move,
            &mut self.may_leave_the_supply,
            &mut self.leaves_the_supply,
        ] {
            window.cycle();
        }
        length
    }

    fn store(&mut self, at: u16, data: u8) {
        match at {
            SMCR => self.sleep = data & 15,
            PRR => self.shut = data & !NO_MODULE,
            OSCCAL => self.calibration = data,
            CLKPR if data == DIVIDE_KEY => {
                if !self.may_divide.is_open() {
                    self.may_divide.open(TIME_FOR_THE_SECOND_STORE);
                }
            }
            CLKPR => {
                if data & DIVIDE_KEY == 0 && self.may_divide.is_open() {
                    self.divide = data & 15;
                    self.may_divide.close();
                }
            }
            _ => self.store_control(data),
        }
    }

    /// A store to `MCUCR`, which has the bits of three chapters.
    fn store_control(&mut self, data: u8) {
        self.control = self.control & VECTORS_MOVED | data & PULL_UPS_OFF;
        if data & VECTORS_KEY != 0 {
            self.may_move.open(TIME_FOR_THE_SECOND_STORE);
        } else if self.may_move.is_open() {
            self.control = data & (PULL_UPS_OFF | VECTORS_MOVED);
            self.may_move.close();
            self.has_moved = true;
        }
        match (data & SUPPLY_OFF != 0, data & SUPPLY_KEY != 0) {
            (true, true) => self.may_leave_the_supply.open(TIME_FOR_THE_SECOND_STORE),
            (true, false) if self.may_leave_the_supply.is_open() => {
                self.may_leave_the_supply.close();
                self.leaves_the_supply.open(TIME_FOR_THE_SLEEP);
            }
            _ => {}
        }
    }

    /// The modules that are shut, a bit for each as in `PRR`: they stand still, and no program reaches their registers.
    #[must_use]
    pub fn shut(&self, is_timer2_apart: bool) -> u8 {
        self.shut & if is_timer2_apart { !TIMER_2 } else { 0xFF }
    }

    /// PUD: no pin has a pull-up.
    #[must_use]
    pub fn turns_pull_ups_off(&self) -> bool {
        self.control & PULL_UPS_OFF != 0
    }

    /// IVSEL: the interrupt vectors are at the start of the boot section.
    #[must_use]
    pub fn moves_the_vectors(&self) -> bool {
        self.control & VECTORS_MOVED != 0
    }

    /// Whether interrupts have to wait. It is asked once before each instruction, because they also wait for the one
    /// after the vectors were moved.
    pub fn holds_interrupts(&mut self) -> bool {
        std::mem::take(&mut self.has_moved) || self.may_move.is_open()
    }

    /// The instruction SLEEP. Without SE it does nothing.
    pub fn sleep(&mut self) -> Option<Mode> {
        let mode = Mode::of(self.sleep >> 1).filter(|_| self.sleep & SLEEP_ENABLE != 0)?;
        let leaves = self.leaves_the_supply.is_open() && self.fuses.watch_the_supply();
        self.asleep = Some((mode, leaves && mode.is_deep()));
        Some(mode)
    }

    /// The way in which the chip sleeps, if it does.
    #[must_use]
    pub fn asleep(&self) -> Option<Mode> {
        self.asleep.map(|(mode, _)| mode)
    }

    /// Whether something watches the supply now.
    #[must_use]
    pub fn watches_the_supply(&self) -> bool {
        self.fuses.watch_the_supply() && !matches!(self.asleep, Some((_, true)))
    }

    /// Something ends the sleep, and the clock needs so long to come back.
    pub fn wake(&mut self) -> Delay {
        let Some((mode, is_unwatched)) = self.asleep.take() else {
            return Delay::default();
        };
        Delay {
            cycles: match mode {
                Mode::Idle | Mode::NoiseReduction => 0,
                Mode::PowerDown | Mode::PowerSave => self.fuses.start(),
                Mode::Standby | Mode::ExtendedStandby => 6,
            },
            watchdog: 0,
            microseconds: if is_unwatched { 60 } else { 0 },
        }
    }
}

impl Registers for Clock {
    fn read(&mut self, at: u16) -> Option<u8> {
        let bit = |window: Window, bit| if window.is_open() { bit } else { 0 };
        Some(match at {
            SMCR => self.sleep,
            MCUCR => {
                self.control
                    | bit(self.leaves_the_supply, SUPPLY_OFF)
                    | bit(self.may_leave_the_supply, SUPPLY_KEY)
                    | bit(self.may_move, VECTORS_KEY)
            }
            CLKPR => self.divide | bit(self.may_divide, DIVIDE_KEY),
            PRR => self.shut,
            OSCCAL => self.calibration,
            _ => return None,
        })
    }

    /// SBI and CBI reach none of the registers, so every store writes all eight bits.
    fn write(&mut self, at: u16, data: u8, _bits: u8) -> Option<()> {
        matches!(at, SMCR | MCUCR | CLKPR | PRR | OSCCAL).then(|| self.written = Some((at, data)))
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
