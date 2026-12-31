//! The nRF52833, Nordic's microcontroller with a Cortex-M4 and a radio (`MCU-NRF52833.3`). The micro:bit V2 has one.
//!
//! The devices are units of their own, the modules `nrf52833_…`, and the processor is [`semulith_armv7m`]. This is what the chip adds: its
//! address map ([`bus`]), the clocks and who runs from which, the way of an event through the interconnect to a task, the lines from the
//! devices to the processor, the resets, and what stands behind which pin ([`pins`]). The product specification gives all of it; what it
//! leaves open is a decision of the board's record.
//!
//! **Time** counts in cycles of 16 MHz, from which every device runs. The processor makes four of its cycles in one of them. An instruction
//! happens whole at its beginning; then its cycles pass for everything else, those among them that a memory makes it wait.
//!
//! What has no model yet: what encrypts for the radio, the NFC tag, the
//! comparators, the decoder, the sound units, and USB. An access to one of them is a fault, and counted.

pub mod bus;
pub mod pins;

use crate::nrf52833_acl::Lists;
use crate::nrf52833_clock::Clock;
use crate::nrf52833_egu::EventGenerator;
use crate::nrf52833_ficr::{Facts, Made as Factory};
use crate::nrf52833_gpio as gpio;
use crate::nrf52833_gpiote::PinEvents;
use crate::nrf52833_mwu::Watch;
use crate::nrf52833_nvmc::Flash;
use crate::nrf52833_power::{Part, Power, Reset, Section, Supply, Waker};
use crate::nrf52833_ppi::Interconnect;
use crate::nrf52833_pwm::Pulses;
use crate::nrf52833_radio::{Radio, Signal};
use crate::nrf52833_rng::RandomNumbers;
use crate::nrf52833_rtc::Counter;
use crate::nrf52833_saadc::Converter;
use crate::nrf52833_spim::{Can, Master as SpiMaster};
use crate::nrf52833_temp::Thermometer;
use crate::nrf52833_timer::Timer;
use crate::nrf52833_twim::Master;
use crate::nrf52833_uart::Port as OlderSerial;
use crate::nrf52833_uarte::Port as Serial;
use crate::nrf52833_wdt::{Doing, Watchdog};
use crate::nrf52_bus::{Block, EVENTS};
use crate::ram::Ram;
use bus::{Memory, OnBus};
use pins::{Levels, Wiring};
use semulith_armv7m::exceptions::EXTERNAL;
use semulith_armv7m::processor::Options;
use semulith_armv7m::{Processor, Step};
use semulith_core::env::{AccessWidth, ContractViolation};

/// The processor (§4.1.2): the choices that the chip made for it.
pub const CORTEX_M4F: Options = Options {
    interrupts: 48,
    priority_bits: 3,
    bit_band: false,
    // Its timer has no other clock than that of the processor.
    calibration: 1 << 31,
    ..Options::CORTEX_M4F
};

/// Cycles of the processor in a cycle of the devices.
const CYCLES: u64 = 4;
/// Cycles of the devices in a microsecond.
const MICROSECOND: u32 = 16;
/// So many cycles of the devices pass at once at most while the processor sleeps.
pub(crate) const NAP: u32 = 64;

/// The numbers of the devices (§4.2.4), which are those of their interrupts.
pub mod number {
    /// The clock control, and the power control beside it.
    pub const CLOCK_POWER: u32 = 0;
    /// The radio.
    pub const RADIO: u32 = 1;
    /// The first serial port. The second one is [`UARTE1`].
    pub const UARTE0: u32 = 2;
    /// The first two-wire master, and the first SPI master at the same place.
    pub const TWIM0: u32 = 3;
    /// The second one of both.
    pub const TWIM1: u32 = 4;
    /// The events of pins.
    pub const GPIOTE: u32 = 6;
    /// The converter.
    pub const SAADC: u32 = 7;
    /// The first three timers, one after the other.
    pub const TIMER0: u32 = 8;
    /// The first counter.
    pub const RTC0: u32 = 11;
    /// The thermometer.
    pub const TEMP: u32 = 12;
    /// The random numbers.
    pub const RNG: u32 = 13;
    /// The watchdog.
    pub const WDT: u32 = 16;
    /// The second counter.
    pub const RTC1: u32 = 17;
    /// The first of the six generators of events.
    pub const EGU0: u32 = 20;
    /// The last two timers, one after the other.
    pub const TIMER3: u32 = 26;
    /// The first pulse unit.
    pub const PWM0: u32 = 28;
    /// The controller of the flash, and the access lists beside it.
    pub const NVMC_ACL: u32 = 30;
    /// The interconnect.
    pub const PPI: u32 = 31;
    /// The watcher of the memory.
    pub const MWU: u32 = 32;
    /// The second pulse unit.
    pub const PWM1: u32 = 33;
    /// The third one.
    pub const PWM2: u32 = 34;
    /// The third SPI master.
    pub const SPIM2: u32 = 35;
    /// The third counter.
    pub const RTC2: u32 = 36;
    /// The floating-point unit of the processor.
    pub const FPU: u32 = 38;
    /// The second serial port.
    pub const UARTE1: u32 = 40;
    /// The fourth pulse unit.
    pub const PWM3: u32 = 45;
    /// The fourth SPI master, which can do more than the others.
    pub const SPIM3: u32 = 47;
}
use number::{
    CLOCK_POWER, EGU0, FPU, GPIOTE, MWU, NVMC_ACL, PPI, PWM0, PWM1, PWM2, PWM3, RADIO, RNG, RTC0,
    RTC1, RTC2, SAADC, SPIM2, SPIM3, TEMP, TIMER0, TIMER3, TWIM0, TWIM1, UARTE0, UARTE1, WDT,
};

/// What the chip's owner knows and the specification leaves open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Made {
    /// What the maker wrote into the factory registers of this chip.
    pub factory: Factory,
    /// The supply.
    pub supply: Supply,
    /// Microseconds that the crystal of the fast clock needs before it settles.
    pub power_up: u32,
    /// From this number the random numbers come.
    pub seed: u64,
    /// How warm the chip is, in quarters of a degree Celsius.
    pub quarters: i32,
}

/// What is around the chip.
pub trait Around {
    /// A cycle of 16 MHz goes by, and the chip does this with its pins. The answer is what the outside does with them.
    fn passes(&mut self, ours: Levels) -> Levels;

    /// The voltage that the outside makes at a pin, in microvolts, if it is another one than those of the two levels. The converter asks.
    fn microvolts(&mut self, pin: u32) -> Option<i32> {
        let _ = pin;
        None
    }

    /// A cycle goes by in which the chip's radio has to do with the air. It gives this to it, and the answer is what arrives at its antenna.
    /// When that is over, it gives `None` once more.
    fn air(&mut self, ours: Option<Signal>) -> Option<Signal> {
        let _ = ours;
        None
    }
}

/// What a program did that no register tells it, by how often.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Notes {
    /// Accesses to a device that has no model, and tasks of one, or of a kind of radio that has none.
    pub unmodelled: u64,
    /// Accesses to an address where nothing is.
    pub unmapped: u64,
    /// Accesses to a place in a device where no register is, or none for this.
    pub strays: u64,
    /// Accesses to a section of the memory that is off. They read 0 and write nothing.
    pub powered_down: u64,
    /// Stores in the flash or in the user's settings that did nothing.
    pub ignored: u64,
    /// Bytes for the older serial port that came while it could not take them.
    pub lost: u64,
    /// Cycles of 16 MHz in which the chip and the outside drove a pin to different levels.
    pub fights: u64,
    /// Resets since power was applied.
    pub resets: u64,
}

/// The chip.
#[derive(Clone, Debug)]
pub struct Nrf52833 {
    cpu: Processor,
    /// The word that the processor has fetched last. A program that goes straight on does not wait for its second half.
    held: Option<u32>,
    /// Its last step left it where it was: it sleeps, or it jumped to where it is.
    stays: bool,
    /// Cycles of the processor since the last whole cycle of the devices.
    part: u64,
    rest: Rest,
}

/// The chip but for its processor.
#[derive(Clone, Debug)]
struct Rest {
    ram: Ram,
    flash: Flash,
    /// Cycles of the devices that the flash has gone ahead, because the processor waited for it.
    ahead: u64,
    lists: Lists,
    watch: Watch,
    facts: Facts,
    clock: Clock,
    power: Power,
    egus: [EventGenerator; 6],
    timers: [Timer; 5],
    counters: [Counter; 3],
    watchdog: Watchdog,
    random: RandomNumbers,
    thermometer: Thermometer,
    converter: Converter,
    radio: Radio,
    /// The radio has given something to the air in the last cycle, or has listened to it.
    was_in_the_air: bool,
    interconnect: Interconnect,
    pin_events: PinEvents,
    ports: [gpio::Port; 2],
    serials: [Serial; 2],
    /// The port at the address of the first one. The two share their registers, and one of them is on.
    older: OlderSerial,
    masters: [Master; 2],
    /// The first two share the places and the registers of the two-wire masters.
    spis: [SpiMaster; 4],
    /// At the places 2, 3 and 4 there are two devices, of which one is on. This says for each whether the second one was the last.
    is_second: [bool; 3],
    pulses: [Pulses; 4],
    wiring: Wiring,
    /// The interrupts that the devices request, but for that of the processor's own unit.
    lines: u64,
    /// The sections of the memory that have lost what they had, two bits for each part.
    lost: u32,
    /// Cycles of the devices since power was applied.
    ticks: u64,
    /// The cycle within a microsecond.
    beat: u32,
    notes: Notes,
}

impl Nrf52833 {
    /// The chip when power is applied. `flash` is what its flash holds from address 0 on, and `user` what the user's settings are.
    #[must_use]
    pub fn new(made: &Made) -> Self {
        Self {
            cpu: Processor::new(CORTEX_M4F),
            held: None,
            stays: false,
            part: 0,
            rest: Rest::new(made),
        }
    }

    /// The flash and the user's settings, for a tool that writes them before the run. [`Nrf52833::start`] then lets them count.
    pub fn flash_mut(&mut self) -> &mut Flash {
        &mut self.rest.flash
    }

    /// The flash.
    #[must_use]
    pub fn flash(&self) -> &Flash {
        &self.rest.flash
    }

    /// Everything begins with the first instruction, as when power is applied.
    ///
    /// # Errors
    /// The model broke its contract.
    pub fn start(&mut self) -> Result<(), ContractViolation> {
        self.reset(Reset::PowerOn)
    }

    /// The processor, to look at.
    #[must_use]
    pub fn processor(&self) -> &Processor {
        &self.cpu
    }

    /// Cycles of 16 MHz since power was applied.
    #[must_use]
    pub fn ticks(&self) -> u64 {
        self.rest.ticks
    }

    /// What a program did that no register tells it.
    #[must_use]
    pub fn notes(&self) -> Notes {
        let mut notes = self.rest.notes;
        notes.lost += self.rest.older.lost();
        notes.unmodelled += self.rest.radio.missed();
        notes
    }

    /// What the chip does with its pins.
    #[must_use]
    pub fn levels(&self) -> Levels {
        self.rest.wiring.ours()
    }

    /// Whether a serial port listens at this pin.
    #[must_use]
    pub fn hears(&self, pin: u32) -> bool {
        let is_rxd = |serial: &Serial| serial.is_listening() && serial.inputs()[1] == Some(pin);
        let older = &self.rest.older;
        self.rest.serials.iter().any(is_rxd)
            || older.is_listening() && older.inputs()[1] == Some(pin)
    }

    /// Whether the chip is in its deepest sleep.
    #[must_use]
    pub fn is_off(&self) -> bool {
        self.rest.power.is_off()
    }

    /// The chip has another temperature now, in quarters of a degree Celsius.
    pub fn warm_to(&mut self, quarters: i32) {
        self.rest.thermometer.warm_to(quarters);
    }

    /// The supply is another one now.
    ///
    /// # Errors
    /// The model broke its contract.
    pub fn supply(&mut self, supply: Supply) -> Result<(), ContractViolation> {
        self.rest.watch_the_supply();
        let why = self.rest.power.supply(supply);
        self.rest.has_written(CLOCK_POWER);
        why.map_or(Ok(()), |why| self.reset(why))
    }

    /// The supply of the USB socket comes or goes.
    ///
    /// # Errors
    /// The model broke its contract.
    pub fn usb_supply(&mut self, is_there: bool) -> Result<(), ContractViolation> {
        let why = self.rest.power.usb_supply(is_there);
        self.rest.hear(CLOCK_POWER);
        why.map_or(Ok(()), |why| self.reset(why))
    }

    /// Copy what the memory holds from `address` on into `out`.
    ///
    /// # Errors
    /// [`crate::bus::OutsideRam`], with `out` as it was.
    pub fn read_ram(&self, address: u64, out: &mut [u8]) -> Result<(), crate::bus::OutsideRam> {
        let at = bus::DATA_RAM.offset(address, out.len() as u64);
        let at = at.ok_or(crate::bus::OutsideRam)?;
        self.rest.ram.read(at as usize, out);
        Ok(())
    }

    /// Nothing but the outside can move the chip any more: the processor sleeps or jumps to where it is, and no device runs that could
    /// interrupt it, change a pin or reset the chip.
    #[must_use]
    pub fn rests(&self) -> bool {
        let rest = &self.rest;
        if rest.power.is_off() {
            return true;
        }
        // Its timer stands while it sleeps.
        let ticks = self.cpu.timer().will_interrupt() && !rest.power.is_asleep();
        let runs = rest.works()
            || rest.counters.iter().any(Counter::needs_its_clock)
            || rest.watchdog.is_running()
            || rest.clock.is_changing();
        self.stays && !ticks && !runs && !self.cpu.is_called()
    }

    /// Whether the processor would go on from where it stays or sleeps if this interrupt came.
    #[must_use]
    pub fn listens_to(&self, line: u32) -> bool {
        self.cpu.would_go_on(EXTERNAL + line as u8)
    }

    /// One step: what the processor does, and then the time that it takes. `None` if it cannot do anything now: the chip is held in reset
    /// or is in its deepest sleep, or the flash is busy from which the program runs.
    ///
    /// # Errors
    /// The model broke its contract. Never the program's doing.
    pub fn step<A: Around>(&mut self, around: &mut A) -> Result<Option<Step>, ContractViolation> {
        if self.rest.wiring.is_held() || self.rest.power.is_off() {
            self.pass(CYCLES, around)?;
            return Ok(None);
        }
        if self.rest.flash.halts(self.cpu.pc()) {
            // The processor's own timer goes on.
            self.cpu.pass(CYCLES);
            self.pass(CYCLES, around)?;
            return Ok(None);
        }
        let mut lines = [0; 8];
        (lines[0], lines[1]) = (self.lines() as u32, (self.lines() >> 32) as u32);
        self.cpu.drive(&lines, self.rest.watch.is_urgent());
        let mut bus = OnBus::new(&mut self.rest, &mut self.held);
        let from = (self.cpu.pc(), self.cpu.r(13));
        let step = self.cpu.act(&mut bus)?;
        let cycles = u64::from(self.cpu.cost()) + bus.waited();
        self.rest.lists.advance(cycles);
        let is_asleep = step == Step::Asleep;
        if self.rest.power.is_asleep() != is_asleep {
            self.rest.power.sleep(is_asleep);
            self.rest.watch_the_supply();
        }
        self.stays = match step {
            Step::Instruction => {
                // An instruction whose accesses are watched does something each time.
                (self.cpu.pc(), self.cpu.r(13)) == from && !self.rest.watch.is_busy()
            }
            Step::Exception(_) => false,
            Step::Asleep | Step::LockedUp | Step::Halted(_) => true,
        };
        if is_asleep {
            // "The SysTick's clock will only tick when the CPU is running" (§4.1).
            self.nap(around)?;
            return Ok(Some(step));
        }
        self.cpu.pass(cycles);
        if self.cpu.reset_requested() {
            self.reset(Reset::Soft)?;
        } else if step == Step::LockedUp {
            self.reset(Reset::Lockup)?;
        }
        self.pass(cycles, around)?;
        Ok(Some(step))
    }

    /// The processor sleeps until the devices ask for something else than before, or for a while.
    fn nap<A: Around>(&mut self, around: &mut A) -> Result<(), ContractViolation> {
        let lines = self.rest.lines;
        for _ in 0..NAP {
            let was_reset = self.pass(CYCLES, around)?;
            if was_reset || self.rest.lines != lines {
                break;
            }
        }
        Ok(())
    }

    /// The interrupts. That of the floating-point unit is there while one of its flags is.
    fn lines(&self) -> u64 {
        self.rest.lines | u64::from(self.cpu.fpscr() & 0x9F != 0) << FPU
    }

    /// So many cycles of the processor's clock pass. The answer is whether the chip was reset.
    fn pass<A: Around>(&mut self, cycles: u64, around: &mut A) -> Result<bool, ContractViolation> {
        if self.rest.watch.is_busy() {
            self.rest.watch.advance(cycles);
            self.rest.hear(MWU);
        }
        self.part += cycles;
        while self.part >= CYCLES {
            self.part -= CYCLES;
            if let Some(why) = self.rest.tick(around) {
                self.reset(why)?;
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The chip is reset, and its processor reads where the program begins.
    fn reset(&mut self, why: Reset) -> Result<(), ContractViolation> {
        self.rest.reset(why);
        (self.held, self.stays, self.part) = (None, false, 0);
        self.cpu = Processor::new(CORTEX_M4F);
        let mut bus = OnBus::new(&mut self.rest, &mut self.held);
        self.cpu.reset(&mut bus)
    }
}

/// The last two timers have six registers for a time, and the others four.
fn timers() -> [Timer; 5] {
    std::array::from_fn(|n| Timer::new(n > 2))
}

/// The first counter has three registers for a time, and the others four.
fn counters() -> [Counter; 3] {
    std::array::from_fn(|n| Counter::new(n > 0))
}

fn ports() -> [gpio::Port; 2] {
    [gpio::Port::new(32), gpio::Port::new(10)]
}

impl Rest {
    fn new(made: &Made) -> Self {
        Self {
            ram: Ram::complemented(bus::DATA_RAM.base, bus::DATA_RAM.size),
            flash: Flash::new(),
            ahead: 0,
            lists: Lists::new(),
            watch: Watch::new(),
            facts: Facts::new(made.factory.clone()),
            clock: Clock::new(made.power_up),
            power: Power::new(made.supply),
            egus: std::array::from_fn(|_| EventGenerator::new()),
            timers: timers(),
            counters: counters(),
            watchdog: Watchdog::new(),
            random: RandomNumbers::new(made.seed),
            thermometer: Thermometer::new(made.quarters),
            converter: Converter::new(),
            radio: Radio::new(),
            was_in_the_air: false,
            interconnect: Interconnect::new(),
            pin_events: PinEvents::new(),
            ports: ports(),
            serials: [Serial::new(), Serial::new()],
            older: OlderSerial::new(),
            masters: [Master::new(), Master::new()],
            spis: [Can::Less, Can::Less, Can::Less, Can::All]
                .map(|can| SpiMaster::new(can).for_pins_every(CYCLES as u32)),
            is_second: [false; 3],
            pulses: std::array::from_fn(|_| Pulses::new()),
            wiring: Wiring::new(),
            lines: 0,
            lost: 0,
            ticks: 0,
            beat: 0,
            notes: Notes::default(),
        }
    }

    /// The parts of the chip that a reset reaches (§5.3.6.8).
    fn reset(&mut self, why: Reset) {
        self.flash.reset();
        self.lists.reset();
        self.watch.reset();
        self.clock.reset(why);
        self.power.reset(why);
        self.egus.fill_with(EventGenerator::new);
        self.timers = timers();
        self.counters = counters();
        self.random = self.random.after_a_reset();
        self.thermometer = Thermometer::new(self.thermometer.quarters());
        self.converter.reset();
        self.notes.unmodelled += self.radio.missed();
        self.radio = Radio::new();
        self.interconnect = Interconnect::new();
        self.pin_events = PinEvents::new();
        self.serials.fill_with(Serial::new);
        self.notes.lost += self.older.lost();
        self.notes.resets += u64::from(why != Reset::PowerOn);
        self.older = OlderSerial::new();
        self.masters.fill_with(Master::new);
        self.spis.iter_mut().for_each(SpiMaster::reset);
        self.is_second = [false; 3];
        self.pulses.fill_with(Pulses::new);
        if why.reaches(Part::Pins) {
            self.ports = ports();
        }
        if why.reaches(Part::Watchdog) {
            self.watchdog = Watchdog::new();
        }
        (self.ahead, self.lines, self.beat) = (0, 0, 0);
        self.wiring.settings_count(self.flash.settings());
        let guard = self.flash.settings()[bus::APPROTECT];
        self.flash.protect(!matches!(guard, 0xFF | 0x5A));
        self.watch_the_supply();
        self.need_slow_clock();
        // The watchdog may go on, and with it what it asks for.
        self.hear(WDT);
    }

    /// The devices at the place with this number. Five of them have two. If these have the same registers, the one that was on last comes first.
    fn at(&mut self, number: u32) -> Option<[Option<&mut dyn Block>; 2]> {
        let at = |first: u32| (number - first) as usize;
        let one: &mut dyn Block = match number {
            CLOCK_POWER => return Some([Some(&mut self.clock), Some(&mut self.power)]),
            UARTE0..=4 => {
                let n = at(UARTE0);
                let mut two: [&mut dyn Block; 2] = match number {
                    UARTE0 => [&mut self.serials[0], &mut self.older],
                    _ => [&mut self.masters[n - 1], &mut self.spis[n - 1]],
                };
                if self.is_second[n] {
                    two.reverse();
                }
                return Some(two.map(Some));
            }
            NVMC_ACL => return Some([Some(&mut self.flash), Some(&mut self.lists)]),
            RADIO => &mut self.radio,
            UARTE1 => &mut self.serials[1],
            GPIOTE => &mut self.pin_events,
            SAADC => &mut self.converter,
            TIMER0..=10 => &mut self.timers[at(TIMER0)],
            TIMER3..=27 => &mut self.timers[3 + at(TIMER3)],
            RTC0 => &mut self.counters[0],
            RTC1 => &mut self.counters[1],
            RTC2 => &mut self.counters[2],
            TEMP => &mut self.thermometer,
            RNG => &mut self.random,
            WDT => &mut self.watchdog,
            EGU0..=25 => &mut self.egus[at(EGU0)],
            PPI => &mut self.interconnect,
            PWM0 => &mut self.pulses[0],
            PWM1 => &mut self.pulses[1],
            PWM2 => &mut self.pulses[2],
            PWM3 => &mut self.pulses[3],
            SPIM2 => &mut self.spis[2],
            SPIM3 => &mut self.spis[3],
            MWU => &mut self.watch,
            _ => return None,
        };
        Some([Some(one), None])
    }

    /// What the devices with this number have to say: their events go to the interconnect, and their interrupt to the processor.
    fn hear(&mut self, number: u32) {
        let (mut raised, mut is_requested) = ([0; 2], false);
        for (block, raised) in self.at(number).into_iter().flatten().zip(&mut raised) {
            if let Some(block) = block {
                let signals = block.signals();
                *raised = signals.take_raised();
                is_requested |= signals.is_requested();
            }
        }
        self.lines = self.lines & !(1 << number) | u64::from(is_requested) << number;
        let base = bus::DEVICES.base as u32 + number * 0x1000 + EVENTS as u32;
        for mut events in raised {
            while events != 0 {
                self.interconnect.notice(base + 4 * events.trailing_zeros());
                events &= events - 1;
            }
        }
    }

    /// An event has reached a task through the interconnect.
    fn begin(&mut self, task: u32) {
        let Some(offset) = task.checked_sub(bus::DEVICES.base as u32) else {
            return;
        };
        let (number, offset) = (offset / 0x1000, offset % 0x1000);
        // The end of a channel is the register of a task, and nothing else (§6.21).
        if offset >= 0x80 {
            return;
        }
        let Some(blocks) = self.at(number) else {
            self.notes.unmodelled += 1;
            return;
        };
        for block in blocks.into_iter().flatten() {
            // At an address between two registers it finds nothing to start.
            let _ = block.store(offset.into(), AccessWidth::W, 1);
        }
        self.has_written(number);
    }

    /// Bring everything into agreement that a store in a device may have changed.
    fn has_written(&mut self, number: u32) {
        self.hear(number);
        match number {
            CLOCK_POWER => {
                self.flash.supply_is_low(self.power.locks_the_flash());
                self.sections_change();
                if self.power.is_off() {
                    self.clock.turn_off();
                }
            }
            UARTE0 | TWIM0 | TWIM1 => {
                let on = [
                    [self.serials[0].is_on(), self.older.is_on()],
                    [self.masters[0].is_on(), self.spis[0].is_on()],
                    [self.masters[1].is_on(), self.spis[1].is_on()],
                ];
                for (is_second, on) in self.is_second.iter_mut().zip(on) {
                    *is_second = *is_second && !on[0] || on[1];
                }
                self.wiring.retake();
            }
            GPIOTE | UARTE1 | PWM0 | PWM1 | PWM2 | PWM3 | SPIM2 | SPIM3 => self.wiring.retake(),
            RTC0 | RTC1 | RTC2 | WDT => self.need_slow_clock(),
            _ => {}
        }
    }

    /// Whether a device is at work that counts with the fast clock.
    fn works(&self) -> bool {
        self.timers.iter().any(Timer::is_running)
            || self.random.is_running()
            || self.thermometer.is_measuring()
            || self.converter.is_working()
            || self.radio.is_working()
            || self.serials.iter().any(Serial::is_working)
            || self.older.is_working()
            || self.masters.iter().any(Master::is_working)
            || self.spis.iter().any(SpiMaster::is_working)
            || self.pulses.iter().any(Pulses::is_working)
            || self.flash.is_busy()
    }

    /// The supply is watched only while the fast clock runs (§5.3.1.5): for the processor, for a device that works or listens, or because
    /// the program wants it.
    fn watch_the_supply(&mut self) {
        let is_needed = !self.power.is_asleep()
            || self.works()
            || self.serials.iter().any(Serial::is_listening)
            || self.older.is_listening()
            || self.radio.is_in_the_air()
            || self.clock.has_crystal()
            || self.power.has_constant_latency();
        self.power.fast_clock(is_needed);
        self.flash.supply_is_low(self.power.locks_the_flash());
    }

    /// The slow clock runs if the watchdog or a counter needs it.
    fn need_slow_clock(&mut self) {
        let is_needed =
            self.watchdog.is_running() || self.counters.iter().any(Counter::needs_its_clock);
        self.clock.need(is_needed);
    }

    /// A section of the memory that is off loses what it has.
    fn sections_change(&mut self) {
        for part in 0..bus::PARTS {
            for section in 0..2 {
                let bit = 1 << (2 * part + section as usize);
                let is_lost = self.power.section(part, section) == Section::IsOff;
                if is_lost && self.lost & bit == 0 {
                    let (at, size) = bus::section(part, section);
                    let blank = Ram::complemented(bus::DATA_RAM.base, bus::DATA_RAM.size);
                    let mut bytes = vec![0; size];
                    blank.read(at, &mut bytes);
                    self.ram.write(at, &bytes);
                }
                self.lost = self.lost & !bit | if is_lost { bit } else { 0 };
            }
        }
    }

    /// A cycle of 16 MHz. The answer is whether the chip is to be reset.
    fn tick<A: Around>(&mut self, around: &mut A) -> Option<Reset> {
        self.ticks += 1;
        if self.power.is_off() {
            if std::mem::take(&mut self.was_in_the_air) {
                around.air(None);
            }
            return self.pins_move(around);
        }
        self.pin_events.tick();
        let mut channels = self.interconnect.tick();
        while channels != 0 {
            for task in self.interconnect.tasks(channels.trailing_zeros()) {
                self.begin(task);
            }
            channels &= channels - 1;
        }
        for (n, place) in [TIMER0, TIMER0 + 1, TIMER0 + 2, TIMER3, TIMER3 + 1]
            .into_iter()
            .enumerate()
        {
            let is_running = self.timers[n].is_running();
            // One that rests has to know too that a cycle has passed. Until then a STOP is stronger than a START.
            self.timers[n].tick();
            if is_running {
                self.hear(place);
            }
        }
        if self.ahead > 0 {
            self.ahead -= 1;
        } else {
            self.flash.advance(1);
        }
        self.beat += 1;
        if self.beat == MICROSECOND {
            self.beat = 0;
            self.power.step();
            self.random.step();
            self.thermometer.step();
            [RNG, TEMP].into_iter().for_each(|number| self.hear(number));
        }
        let edge = self.clock.tick();
        self.hear(CLOCK_POWER);
        if let Some(is_rising) = edge {
            if self.slow_clock(is_rising) {
                return Some(Reset::Watchdog);
            }
        }
        self.serial_lines();
        self.two_wires();
        self.spis();
        self.pulses();
        self.radio(around);
        self.converts(around);
        self.pins_move(around)
    }

    /// The slow clock has an edge. The answer is whether the watchdog has had enough.
    fn slow_clock(&mut self, is_rising: bool) -> bool {
        for (counter, place) in [RTC0, RTC1, RTC2].into_iter().enumerate() {
            self.counters[counter].clock(is_rising);
            self.hear(place);
        }
        let doing = if self.power.is_asleep() {
            Doing::Sleeps
        } else {
            Doing::Runs
        };
        let bites = is_rising && self.watchdog.step(doing);
        self.hear(WDT);
        self.need_slow_clock();
        bites
    }

    /// The serial ports work for a cycle.
    fn serial_lines(&mut self) {
        let levels = self.wiring.inputs();
        // Without a pin nobody asks for a pause, and nobody sends.
        let arrives = |[cts, rxd]: [Option<u32>; 2]| {
            let is_high = |pin: u32| levels >> pin & 1 != 0;
            (cts.is_some_and(is_high), rxd.is_none_or(is_high))
        };
        for (serial, place) in [UARTE0, UARTE1].into_iter().enumerate() {
            let port = &mut self.serials[serial];
            if !port.is_on() {
                continue;
            }
            let (cts, rxd) = arrives(port.inputs());
            port.set_cts(cts);
            port.set_rx(rxd);
            let before = port.outputs();
            let (ram, lost) = (&mut self.ram, self.lost);
            port.advance(1, &mut Memory { ram, lost });
            if port.outputs() != before {
                self.wiring.retake();
            }
            self.hear(place);
        }
        if self.older.is_on() {
            let (cts, rxd) = arrives(self.older.inputs());
            self.older.set_cts(cts);
            self.older.set_rx(rxd);
            let before = self.older.outputs();
            self.older.advance(1);
            if self.older.outputs() != before {
                self.wiring.retake();
            }
            self.hear(UARTE0);
        }
    }

    /// The two-wire masters work for a cycle.
    fn two_wires(&mut self) {
        let levels = self.wiring.inputs();
        for (n, place) in [TWIM0, TWIM1].into_iter().enumerate() {
            let master = &mut self.masters[n];
            if !master.is_on() {
                continue;
            }
            let before = master.lines();
            // A line without a pin is the master's own affair.
            let [scl, sda] = before.map(|line| line.is_some_and(|(pin, _)| levels >> pin & 1 != 0));
            master.set_scl(scl);
            master.set_sda(sda);
            let (ram, lost) = (&mut self.ram, self.lost);
            master.advance(1, &mut Memory { ram, lost });
            if master.lines() != before {
                self.wiring.retake();
            }
            self.hear(place);
        }
    }

    /// The SPI masters work for a cycle, which has four of theirs. What they read is the level that a pin had before it.
    fn spis(&mut self) {
        let levels = self.wiring.inputs();
        for (n, place) in [TWIM0, TWIM1, SPIM2, SPIM3].into_iter().enumerate() {
            let master = &mut self.spis[n];
            if !master.is_on() {
                continue;
            }
            // Without a pin the master reads nothing, whatever this says.
            master.set_miso(master.input().is_some_and(|pin| levels >> pin & 1 != 0));
            let before = master.outputs();
            let (ram, lost) = (&mut self.ram, self.lost);
            master.advance(CYCLES, &mut Memory { ram, lost });
            if master.outputs() != before {
                self.wiring.retake();
            }
            self.hear(place);
        }
    }

    /// The pulse units work for a cycle.
    fn pulses(&mut self) {
        for (n, place) in [PWM0, PWM1, PWM2, PWM3].into_iter().enumerate() {
            let unit = &mut self.pulses[n];
            if !unit.is_working() {
                continue;
            }
            let before = unit.outputs();
            let (ram, lost) = (&mut self.ram, self.lost);
            unit.advance(1, &mut Memory { ram, lost });
            if unit.outputs() != before {
                self.wiring.retake();
            }
            self.hear(place);
        }
    }

    /// The radio works for a cycle.
    fn radio<A: Around>(&mut self, around: &mut A) {
        let is_in_the_air = self.radio.is_in_the_air();
        if is_in_the_air || self.was_in_the_air {
            self.radio.hears(around.air(self.radio.sends()));
        }
        self.was_in_the_air = is_in_the_air;
        if self.radio.is_working() {
            let (ram, lost) = (&mut self.ram, self.lost);
            self.radio.advance(1, &mut Memory { ram, lost });
            self.hear(RADIO);
        }
    }

    /// The converter works for a cycle. A pin has the voltage that the outside makes there. If it makes none, the pin is at one of the two
    /// levels, or nothing drives it.
    fn converts<A: Around>(&mut self, around: &mut A) {
        if !self.converter.is_working() {
            return;
        }
        if self.converter.is_about_to_look() {
            let Supply { vdd, vddh } = self.power.supplied();
            let microvolts = |millivolts: u32| 1000 * millivolts as i32;
            // Without a supply of its own, VDDH is wired to VDD (§5.2).
            let [vdd, vddh] = [vdd, vddh.unwrap_or(vdd)].map(microvolts);
            self.converter.set_supply(vdd, vddh);
            for (input, pin) in pins::ANALOG.into_iter().enumerate() {
                let level = self
                    .wiring
                    .level(pin)
                    .map(|is_high| if is_high { vdd } else { 0 });
                self.converter
                    .set_pin(input, around.microvolts(pin).or(level));
            }
        }
        let (ram, lost) = (&mut self.ram, self.lost);
        self.converter.advance(1, &mut Memory { ram, lost });
        self.hear(SAADC);
    }

    /// The outside and the chip agree on the levels of the pins. The answer is whether the chip is to be reset.
    fn pins_move<A: Around>(&mut self, around: &mut A) -> Option<Reset> {
        let was_held = self.wiring.is_held();
        let outputs = self.serials.each_ref().map(Serial::outputs);
        let has_moved = self.wiring.settle(
            &mut self.ports,
            &self.pin_events,
            &[outputs[0], outputs[1], self.older.outputs()],
            &self.masters.each_ref().map(Master::lines),
            self.pulses
                .iter()
                .map(Pulses::outputs)
                .chain(self.spis.iter().map(SpiMaster::outputs)),
            around,
        );
        self.notes.fights += u64::from(self.wiring.fights());
        if has_moved {
            self.pin_events
                .see(self.ports.each_ref().map(gpio::Port::inputs));
            for port in &mut self.ports {
                if port.take_edge() {
                    self.pin_events.detects();
                }
            }
            self.hear(GPIOTE);
        }
        if self.wiring.is_held() && !was_held {
            return Some(Reset::Pin);
        }
        // A pin wakes the chip from its deepest sleep, at once if it is so already.
        let detects = self.ports.iter().any(gpio::Port::detects);
        (self.power.is_off() && detects).then_some(Reset::WakeUp(Waker::Pin))
    }
}

#[cfg(test)]
mod tests;
