//! The ATmega328P, Microchip's microcontroller of eight bits in the Arduino UNO (`MCU-AVR.3`).
//!
//! The devices are units of their own, the modules `atmega328p_…`, and the processor is [`semulith_avr`]. This is what the chip adds: its
//! data memory ([`bus`]), what stands at which pin ([`pins`]), the order of the interrupts, and time: the way from the supply to the first
//! instruction, the clocks, and what goes on while the processor sleeps. The data sheet gives all of it. What it leaves open is a decision of
//! the record `decision_atmega328p-what-the-chip-adds`.
//!
//! **Time** counts in cycles of the clock's source, a crystal of the board or an oscillator inside. A cycle of the processor is one of them,
//! or up to 256. In each one every device goes on by one step, with the pins as they stood at its beginning. An access to a device comes in
//! the last cycle of its instruction. The other oscillators go on by their own frequencies beside this one, to the last cycle and without
//! rounding.

pub mod bus;
pub mod pins;

use crate::atmega328p_clock::{Cause, Clock, Delay, Fuses, Mode, Source};
use crate::atmega328p_comparator::{Comparator, Voltages};
use crate::atmega328p_converter::{self as converter, Converter};
use crate::atmega328p_eeprom::Eeprom;
use crate::atmega328p_exint::{self as exint, ExternalInterrupts};
use crate::atmega328p_flash::Flash;
use crate::atmega328p_port::Port;
use crate::atmega328p_prescaler::Prescaler;
use crate::atmega328p_reset::Reset;
use crate::atmega328p_spi::{self as spi, Spi};
use crate::atmega328p_timer0::{self as timer0, TIMER_0};
use crate::atmega328p_timer1 as timer1;
use crate::atmega328p_timer2 as timer2;
use crate::atmega328p_twi::{Lines, Twi};
use crate::atmega328p_usart::{self as usart, Usart};
use bus::{OnBus, Sram};
use pins::Levels;
use semulith_avr::{Options, Processor, Step};

/// What the chip has of the processor's choices: 16,384 words of program, and the stack begins at the last byte of its memory (§7.5.1).
pub const AVR: Options = Options {
    program_words: 1 << 14,
    stack: 0x08FF,
    debugger: false,
};

/// The calibrated oscillator, which also times what is written to the memories, and that of the watchdog, in Hz (§9.6, §9.7).
const CALIBRATED: u64 = 8_000_000;
const WATCHDOG: u64 = 128_000;
/// Time for a chip whose clock does not come: so many steps in a second.
const STILL: u64 = 1_000_000;

/// The reference of the chip, and what its sensor gives at 25 degrees, in microvolts (§11.7, Tables 29-11 and 24-2).
const REFERENCE: u32 = 1_100_000;
const SENSOR: u32 = 314_000;

/// The modules that a program can shut, as bits of `PRR` (§10.11.3).
const CONVERTER: u8 = 1;
const USART: u8 = 1 << 1;
const SPI: u8 = 1 << 2;
const TIMER1: u8 = 1 << 3;
const TIMER0: u8 = 1 << 5;
const TIMER2: u8 = 1 << 6;
const TWI: u8 = 1 << 7;

/// What the chip's owner knows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Made {
    /// The program memory from address 0 on. What is not given is erased.
    pub program: Vec<u8>,
    /// The EEPROM from address 0 on, in the same way.
    pub eeprom: Vec<u8>,
    /// The three bytes of fuses.
    pub fuses: Fuses,
    /// The lock bits.
    pub lock: u8,
    /// The byte with which the factory has calibrated the oscillator.
    pub calibration: u8,
    /// The crystal, or the clock, at XTAL1, in Hz.
    pub clock: Option<u64>,
    /// The crystal, or the signal, between TOSC1 and TOSC2, in Hz. The chip looks at it only if its own clock comes from inside.
    pub watch_crystal: Option<u64>,
}

/// A pin with a voltage that the chip measures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Analog {
    /// ADC0 to ADC7.
    Channel(usize),
    /// AIN0.
    Plus,
    /// AIN1.
    Minus,
    /// AREF.
    Reference,
}

/// What is around the chip.
pub trait Around {
    /// The pins have these levels, and the chip drives those that it says. The answer is what the outside drives.
    fn pins(&mut self, ours: Levels) -> Levels;
    /// The voltage at a pin in microvolts. `None` if the outside gives none: then it follows the pin's level.
    fn volts(&mut self, _pin: Analog) -> Option<u32> {
        None
    }
    /// So many cycles of the source pass, `hz` of which make a second.
    fn passes(&mut self, cycles: u64, hz: u64);
}

/// What a program did that no register tells it, by how often.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Notes {
    /// Accesses to an address where no register and no memory is, which read 0, and stores into what can only be read.
    pub unmapped: u64,
    /// Accesses to a module that is shut. They do the same.
    pub shut: u64,
    /// Resets since the supply came, without the one that comes with it.
    pub resets: u64,
}

/// A clock beside the source: how fast it is, and what is left of a cycle, in parts of a cycle of the other one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Rate {
    hz: u64,
    part: u64,
}

impl Rate {
    /// How many cycles it makes while `cycles` pass, `base` of which make a second.
    fn turns(&mut self, cycles: u64, base: u64) -> u64 {
        let parts = self.part + self.hz * cycles;
        self.part = parts % base;
        parts / base
    }
}

/// The chip.
#[derive(Clone, Debug)]
pub struct Atmega328p {
    cpu: Processor,
    rest: Rest,
    /// The last instruction was a jump to itself.
    stays: bool,
}

/// The chip but for its processor.
#[derive(Clone, Debug)]
struct Rest {
    sram: Sram,
    flash: Flash,
    eeprom: Eeprom,
    clock: Clock,
    reset: Reset,
    /// B, C and D.
    ports: [Port; 3],
    lines: ExternalInterrupts,
    prescaler: Prescaler,
    timer0: timer0::Timer,
    timer1: timer1::Timer,
    timer2: timer2::Timer,
    usart: Usart,
    spi: Spi,
    twi: Twi,
    comparator: Comparator,
    converter: Converter,
    /// The source, in Hz, or [`STILL`] if it never comes.
    hz: u64,
    has_clock: bool,
    calibrated: Rate,
    watchdog: Rate,
    watch_crystal: Rate,
    /// The supply, in millivolts.
    supply: u32,
    is_reset_high: bool,
    /// The cycles until the first instruction. `None` while something holds the chip in reset, or if there is no clock.
    start: Option<u64>,
    /// The cycles until the clock is back after a sleep.
    back: Option<u64>,
    /// The processor begins anew with its next step.
    is_new: bool,
    /// For so many more cycles the processor stands still beside the EEPROM.
    halts: u32,
    /// The word of the instruction that runs.
    from: u16,
    /// Interrupts wait for one instruction more.
    holds: bool,
    cycles: u64,
    notes: Notes,
}

impl Atmega328p {
    /// The chip without a supply.
    ///
    /// # Panics
    /// If a memory is given more than it can hold.
    #[must_use]
    pub fn new(made: &Made) -> Self {
        let source = made.fuses.source();
        let inside = match source {
            Some(Source::Calibrated) => Some(CALIBRATED),
            Some(Source::Slow) => Some(WATCHDOG),
            _ => None,
        };
        let hz = if source.is_some() {
            inside.or(made.clock)
        } else {
            None
        };
        let rate = |hz| Rate {
            hz,
            ..Rate::default()
        };
        let mut bytes = Box::new([0xFF; 1024]);
        bytes[..made.eeprom.len()].copy_from_slice(&made.eeprom);
        let rest = Rest {
            sram: Sram::new(),
            flash: Flash::new(&made.program, made.fuses, made.lock, made.calibration),
            eeprom: Eeprom::new(bytes),
            clock: Clock::new(made.fuses, made.calibration),
            reset: Reset::new(made.fuses),
            ports: [Port::new(0xFF), Port::new(0x7F), Port::new(0xFF)],
            lines: ExternalInterrupts::new(),
            prescaler: Prescaler::new(),
            timer0: timer0::Timer::new(TIMER_0),
            timer1: timer1::Timer::new(),
            timer2: timer2::Timer::new(),
            usart: Usart::new(),
            spi: Spi::new(),
            twi: Twi::new(),
            comparator: Comparator::new(),
            converter: Converter::new(),
            hz: hz.unwrap_or(STILL),
            has_clock: hz.is_some(),
            calibrated: rate(CALIBRATED),
            watchdog: rate(WATCHDOG),
            // Its pins are those of the crystal, if there is one for the chip.
            watch_crystal: rate(
                made.watch_crystal
                    .filter(|_| inside.is_some())
                    .unwrap_or_default(),
            ),
            supply: 0,
            is_reset_high: true,
            start: None,
            back: None,
            is_new: true,
            halts: 0,
            from: 0,
            holds: false,
            cycles: 0,
            notes: Notes::default(),
        };
        Self {
            cpu: Processor::new(AVR),
            rest,
            stays: false,
        }
    }

    /// The supply from now on, in millivolts. At 5000 the chip begins to run. If it goes too low, the chip is reset, and without any supply
    /// it forgets what is not in the EEPROM or in the program memory.
    pub fn set_supply(&mut self, millivolts: u32) {
        let rest = &mut self.rest;
        rest.supply = millivolts;
        let is_reset = rest.reset.set_supply(millivolts);
        if millivolts == 0 {
            // Before the reset, which would let a page come to its end.
            rest.eeprom.lose_power();
            rest.flash.lose_power();
            rest.sram = Sram::new();
        }
        if is_reset {
            rest.begin();
        }
        if millivolts == 0 {
            rest.notes = Notes::default();
        }
    }

    /// The processor, to look at.
    #[must_use]
    pub fn processor(&self) -> &Processor {
        &self.cpu
    }

    /// The cycles of the source since the chip was made, and how many of them make a second.
    #[must_use]
    pub fn time(&self) -> (u64, u64) {
        (self.rest.cycles, self.rest.hz)
    }

    /// What a program did that no register tells it.
    #[must_use]
    pub fn notes(&self) -> Notes {
        self.rest.notes
    }

    /// How the pins stand, and which of them the chip drives.
    #[must_use]
    pub fn levels(&self) -> Levels {
        self.rest.levels()
    }

    /// The program memory as it is now, in words.
    #[must_use]
    pub fn program(&self) -> &[u16] {
        self.rest.flash.words()
    }

    /// The EEPROM as it is now.
    #[must_use]
    pub fn eeprom(&self) -> &[u8; 1024] {
        self.rest.eeprom.bytes()
    }

    /// The byte of the data memory at this address, if one is there.
    #[must_use]
    pub fn sram(&self, address: u16) -> Option<u8> {
        self.rest.sram.load(address)
    }

    /// The mode in which the processor sleeps, if it does.
    #[must_use]
    pub fn asleep(&self) -> Option<Mode> {
        self.rest.clock.asleep()
    }

    /// The processor has been let go after a reset.
    #[must_use]
    pub fn is_out(&self) -> bool {
        !self.rest.is_new
    }

    /// The serial port receives.
    #[must_use]
    pub fn hears(&self) -> bool {
        self.rest.usart.pins().receives
    }

    /// Nothing but a reset can make the chip do anything again. The program has switched the interrupts off, and sleeps or jumps to where it
    /// is. The watchdog stands, and nothing is left to send.
    #[must_use]
    pub fn rests(&self) -> bool {
        let rest = &self.rest;
        let is_apart = rest.is_timer2_apart();
        let sends = match rest.clock.asleep() {
            None if !self.stays => return false,
            Some(mode) if !mode.running(is_apart).devices => false,
            _ => rest.usart.is_sending(),
        };
        self.cpu.sreg() & 0x80 == 0 && !rest.is_new && !sends && !rest.reset.is_watchdog_running()
    }

    /// One step: what the processor did, with all cycles that it took, or `None` for a cycle in which it is held in reset or has not begun.
    pub fn step<A: Around>(&mut self, around: &mut A) -> Option<Step> {
        if self.rest.is_new {
            self.stays = false;
            self.cpu.reset(self.rest.flash.start());
            self.rest.stand(around);
            return None;
        }
        if let Some(mode) = self.rest.clock.asleep() {
            if self.cpu.sreg() >> 7 == 0 || !self.rest.is_called() {
                self.rest.doze(around, mode);
                return Some(Step::Asleep);
            }
            self.rest.wake();
        }
        match self.rest.back.take() {
            Some(left @ 1..) => {
                self.rest.back = Some(left - 1);
                self.rest.pass(around, 1);
                return Some(Step::Asleep);
            }
            Some(_) => {
                self.rest.open(around);
                if self.rest.first().is_none() {
                    // The level that woke the chip is gone again: it goes on without an interrupt (§13.1).
                    self.cpu.wake();
                }
            }
            None => {}
        }
        self.rest.holds = self.rest.clock.holds_interrupts();
        self.rest.from = self.cpu.pc();
        let step = self.cpu.step(&mut OnBus {
            rest: &mut self.rest,
            around,
        });
        self.stays = step == Step::Instruction && self.cpu.pc() == self.rest.from;
        for _ in self.cpu.passed()..self.cpu.cost() {
            self.rest.cycle(around);
        }
        while self.rest.halts > 0 || self.rest.flash.is_halting() {
            self.rest.halts = self.rest.halts.saturating_sub(1);
            self.rest.cycle(around);
        }
        Some(step)
    }
}

impl Rest {
    /// Timer 2 has a clock of its own.
    fn is_timer2_apart(&self) -> bool {
        self.timer2.source() != timer2::Source::Chip
    }

    /// Something resets the chip.
    fn begin(&mut self) {
        self.notes.resets += 1;
        self.flash.reset();
        self.eeprom.reset();
        self.clock.reset();
        self.ports.iter_mut().for_each(Port::reset);
        self.lines.reset();
        self.timer0.reset();
        self.timer2.reset();
        self.usart.reset();
        self.spi.reset();
        self.twi.reset();
        self.comparator.reset();
        self.converter.reset();
        // Timer 1 and the prescaler follow in `stand`, where the pins stand as they do in a reset.
        (self.start, self.back, self.is_new) = (None, None, true);
        self.follow();
    }

    /// So many cycles of the source are a time like this one, whole ones and not fewer.
    fn count(&self, delay: Delay) -> u64 {
        let of = |part: u32, base: u64| (u64::from(part) * self.hz).div_ceil(base);
        let steady = u64::from(delay.cycles) + of(delay.watchdog, WATCHDOG);
        steady.max(of(delay.microseconds, 1_000_000))
    }

    /// A cycle of the source before the first instruction.
    fn stand<A: Around>(&mut self, around: &mut A) {
        self.pass(around, 1);
        // What these two see now is how the pins stand in a reset, and not a change that comes with it.
        self.look();
        self.timer1.reset();
        self.prescaler.reset();
        if self.reset.is_held() || !self.has_clock {
            return;
        }
        let left = match self.start {
            Some(left) => left - 1,
            None => self.count(self.clock.fuses().after_a_reset()),
        };
        self.start = Some(left);
        self.is_new = left > 0;
    }

    /// So many cycles of the source pass, for all that does not go by the clock of the processor.
    fn pass<A: Around>(&mut self, around: &mut A, cycles: u32) {
        let cycles = u64::from(cycles);
        self.cycles += cycles;
        around.passes(cycles, self.hz);
        for _ in 0..self.calibrated.turns(cycles, self.hz) {
            self.eeprom.tick();
            self.flash.tick();
        }
        let mode = self.clock.asleep();
        // The crystal of timer 2 stands still in power-down and in standby (§18.9).
        let swings = mode.is_none_or(|mode| mode.running(true).timer2);
        for _ in 0..self.watch_crystal.turns(cycles, self.hz) {
            if swings && self.timer2.edge(mode.is_none()) {
                self.prescaler.timer2_was_reset();
            }
        }
        for _ in 0..self.watchdog.turns(cycles, self.hz) {
            // The time before the first instruction is a part of the reset (§11.1), and the watchdog counts from its end.
            if !self.is_new && self.reset.tick() {
                self.begin();
            }
        }
        if self.reset.watch(self.clock.watches_the_supply()) {
            self.begin();
        }
        let outside = around.pins(self.levels());
        if self.connect(outside) {
            self.begin();
        }
    }

    /// The voltages of the pins, for which the outside is asked.
    fn volts<A: Around>(&self, around: &mut A, pin: Analog) -> u32 {
        around.volts(pin).unwrap_or_else(|| {
            let bit = match pin {
                Analog::Channel(channel @ 0..=5) => 1 << (pins::C + channel as u32),
                Analog::Plus => 1 << (pins::D + 6),
                Analog::Minus => 1 << (pins::D + 7),
                _ => 0,
            };
            if self.levels().high & bit != 0 {
                self.supply * 1000
            } else {
                0
            }
        })
    }

    /// The voltages for the converter, and the flags that can start it (Table 24-6). While it is off, nobody has to look.
    fn for_the_converter<A: Around>(&mut self, around: &mut A) -> converter::Inputs {
        if self.peek(converter::ADCSRA) & 0x80 == 0 {
            return converter::Inputs::default();
        }
        let [first, second] = [0x35, 0x36].map(|at| self.peek(at));
        let is_set = |flags: u8, bit: u8, as_bit: u8| (flags >> bit & 1) << as_bit;
        let flags = u8::from(self.comparator.has_event()) << 1
            | is_set(self.peek(exint::EIFR), 0, 2)
            | is_set(first, 1, 3)
            | is_set(first, 0, 4)
            | is_set(second, 2, 5)
            | is_set(second, 0, 6)
            | is_set(second, 5, 7);
        converter::Inputs {
            pins: std::array::from_fn(|channel| self.volts(around, Analog::Channel(channel))),
            supply: self.supply * 1000,
            external: self.volts(around, Analog::Reference),
            reference: REFERENCE,
            sensor: SENSOR,
            flags,
        }
    }

    /// A cycle of the processor's clock, for every device.
    fn cycle<A: Around>(&mut self, around: &mut A) {
        if self.is_new {
            // A reset has cut the instruction off.
            return;
        }
        let shut = self.clock.shut(self.is_timer2_apart());
        let runs = |module: u8| shut & module == 0;
        let [b, _, d] = self.inputs();
        let wires = self.ports[1].levels();
        let is_input = |port: usize, bit: u8| self.ports[port].driven() >> bit & 1 == 0;
        let to_the_spi = spi::Inputs {
            select: b >> 2 & 1 != 0,
            is_select_input: is_input(0, 2),
            clock: b >> 5 & 1 != 0,
            to_slave: b >> 3 & 1 != 0,
            to_master: b >> 4 & 1 != 0,
        };
        let to_the_usart = usart::Inputs {
            receive: d & 1 != 0,
            clock: d >> 4 & 1 != 0,
            gives_clock: !is_input(2, 4),
        };
        let lent = self.converter.lends().filter(|_| runs(CONVERTER));
        let compared = Voltages {
            plus: self.volts(around, Analog::Plus),
            minus: self.volts(around, lent.map_or(Analog::Minus, Analog::Channel)),
            reference: REFERENCE,
        };
        let converted = self.for_the_converter(around);

        self.look();
        let ticks = self.prescaler.cycle();
        if runs(TIMER0) {
            self.timer0.cycle(ticks.of(0, self.timer0.select()));
        }
        if runs(TIMER1) {
            self.timer1.cycle(ticks.of(1, self.timer1.select()));
        }
        if runs(TIMER2) {
            self.timer2.cycle(ticks.resets_timer2);
        }
        if runs(USART) {
            self.usart.cycle(to_the_usart);
        }
        if runs(SPI) {
            self.spi.cycle(to_the_spi);
        }
        if runs(TWI) {
            self.twi.cycle(lines(wires));
        }
        if runs(CONVERTER) {
            self.converter.cycle(converted);
        }
        self.comparator.cycle(compared);
        self.lines.advance(1);
        self.halts += self.eeprom.cycle();
        self.flash.cycle();
        self.flash.set_eeprom_busy(self.eeprom.is_busy());
        self.eeprom.set_flash_busy(self.flash.is_busy());
        self.reset.cycle();
        self.prescaler.set_timer2_apart(self.is_timer2_apart());
        let length = self.clock.cycle();
        self.follow();
        self.ports.iter_mut().for_each(|port| port.advance(1));
        self.pass(around, length);
    }

    /// Something ends the sleep: an interrupt, or timer 2 with a clock of its own, which sets its flag only when the chip's clock is back.
    fn is_called(&self) -> bool {
        self.first().is_some() || self.is_timer2_apart() && self.timer2.wakes()
    }

    /// The processor sleeps in this mode, and a cycle passes (§10).
    fn doze<A: Around>(&mut self, around: &mut A, mode: Mode) {
        let running = mode.running(self.is_timer2_apart());
        if running.devices {
            self.cycle(around);
            return;
        }
        let shut = self.clock.shut(self.is_timer2_apart());
        if running.converter && shut & CONVERTER == 0 {
            let converted = self.for_the_converter(around);
            self.converter.cycle(converted);
        }
        if running.timer2 && !self.is_timer2_apart() && shut & TIMER2 == 0 {
            self.timer2.cycle(false);
        }
        // A call from another chip is heard without a clock.
        if !self.twi.leads() && shut & TWI == 0 {
            self.twi.cycle(lines(self.ports[1].levels()));
            self.follow();
        }
        self.look();
        let length = self.clock.cycle();
        self.pass(around, length);
    }

    /// SLEEP. Whether the processor sleeps now.
    fn sleep(&mut self) -> bool {
        let Some(mode) = self.clock.sleep() else {
            return false;
        };
        if mode.running(self.is_timer2_apart()).converter {
            self.converter.sleep();
        } else {
            self.timer2.sleep();
        }
        true
    }

    /// Something has ended the sleep. The clock needs its time to come back.
    fn wake(&mut self) {
        let delay = self.clock.wake();
        self.back = Some(self.count(delay));
    }

    /// The clock is back. What has woken the chip sets its flag within three cycles (§13.1, §18.9), unless it is gone again.
    fn open<A: Around>(&mut self, around: &mut A) {
        self.look();
        for _ in 0..3 {
            let is_near = self.lines.wakes() != 0 || self.is_timer2_apart() && self.timer2.wakes();
            if is_near && self.first().is_none() {
                self.cycle(around);
            }
        }
    }

    /// The levels of the pins of the three ports, as far as a device can see them.
    fn inputs(&self) -> [u8; 3] {
        std::array::from_fn(|port| self.ports[port].inputs())
    }

    /// The pins for those who wait for a change: ICP1 or the comparator, T0 and T1, and the external interrupts.
    fn look(&mut self) {
        let groups @ [b, _, d] = self.inputs();
        self.timer1
            .connect(self.comparator.captures().unwrap_or(b & 1 != 0));
        self.prescaler.connect(d >> 4 & 3);
        self.lines.connect(exint::Pins {
            lines: d >> 2 & 3,
            groups,
        });
    }

    /// Everything that asks for an interrupt, in the order of the vectors: bit 1 is INT0 (Table 12-6).
    fn asked(&self) -> u32 {
        let is_apart = self.is_timer2_apart();
        let mode = self.clock.asleep();
        let counts = |cause| mode.is_none_or(|mode| mode.ends_with(cause, is_apart));
        let when = |cause, asked: u32| if counts(cause) { asked } else { 0 };
        let one = |is_asked: bool, number: u32| u32::from(is_asked) << number;
        // A timer has its overflow in bit 0 and its two matches in the bits 1 and 2. The overflow comes last.
        let timer = |flags: u8, number: u32| u32::from(flags >> 1 & 3 | (flags & 1) << 2) << number;
        let is_deep = mode.is_some_and(|mode| !mode.running(is_apart).devices);
        let pins = if is_deep {
            self.lines.wakes()
        } else {
            self.lines.requests()
        };
        let serial = self.usart.requests();
        let second = self.timer1.requests();
        let other = timer(second, 11)
            | one(second & 1 << 5 != 0, 10)
            | timer(self.timer0.requests(), 14)
            | one(self.spi.requests(), 17)
            | one(serial & usart::RECEIVED != 0, 18)
            | one(serial & usart::EMPTY != 0, 19)
            | one(serial & usart::SENT != 0, 20)
            | one(self.comparator.requests(), 23);
        when(Cause::Pins, u32::from(pins) << 1)
            | when(Cause::Watchdog, one(self.reset.requests(), 6))
            | when(Cause::Timer2, timer(self.timer2.requests(), 7))
            | when(Cause::Other, other)
            | when(Cause::Converter, one(self.converter.requests(), 21))
            | when(
                Cause::Memory,
                one(self.eeprom.requests(), 22) | one(self.flash.requests(), 25),
            )
            | when(Cause::Address, one(self.twi.requests(), 24))
    }

    /// The interrupt that comes first.
    fn first(&self) -> Option<u32> {
        let asked = self.asked();
        (asked != 0).then(|| asked.trailing_zeros())
    }

    /// The processor takes this interrupt.
    fn take(&mut self, number: u32) {
        match number {
            ..=5 => self.lines.taken(1 << number >> 1),
            7..=9 => self.timer2.taken([2, 4, 1][number as usize - 7]),
            10..=13 => self.timer1.taken([0x20, 2, 4, 1][number as usize - 10]),
            14..=16 => self.timer0.taken([2, 4, 1][number as usize - 14]),
            6 => self.reset.taken(),
            17 => self.spi.taken(),
            20 => self.usart.taken(usart::SENT),
            21 => self.converter.taken(),
            23 => self.comparator.taken(),
            // The others ask until the program has done something.
            _ => {}
        }
    }
}

/// The two wires at the pins 5 and 4 of port C.
fn lines(levels: u8) -> Lines {
    Lines {
        clock: levels >> 5 & 1 != 0,
        data: levels >> 4 & 1 != 0,
    }
}

#[cfg(test)]
mod tests;
