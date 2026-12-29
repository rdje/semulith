//! The FE310-G002, `SiFive`'s 32-bit microcontroller: the E31 core's surroundings on one chip (`MCU-FE310.3`).
//!
//! The devices are units of their own ([`crate::prci`], [`crate::gpio`], [`crate::aon`], [`crate::pwm`], [`crate::spi`],
//! [`crate::otp`], [`crate::uart`], [`crate::clint`], [`crate::plic`]). This is what the chip adds: its address map, the
//! path that a reset takes to the first program, two clocks, the lines from the devices to the interrupt
//! controller, and which device stands behind which pin. The manual (v19p07) gives all of it; what it leaves open is a
//! decision of the board's record.
//!
//! **Time.** A step of the core is one cycle of `hfclk`, which the program chooses. The slow clock runs beside it at
//! its own frequency. While the core is held in reset, or its clock stands still, a step is one cycle of the slow clock.
use crate::aon::{self, Aon, Cause};
use crate::bus::{self, Region};
use crate::clint::Clint;
use crate::gpio::{Control, Function, Gpio};
use crate::otp::Otp;
use crate::plic::{self, Plic};
use crate::prci::{self, Prci};
use crate::pwm::Pwm;
use crate::ram::Ram;
use crate::spi::{self, Frame, Spi, Wires};
use crate::uart::{self, Uart};
use semulith_core::env::{AccessWidth, BoundaryError, Environment, Failure, Request, Response};
use semulith_core::exec_rv64gc::HartObserver;
use semulith_core::inputs::Inputs;
use semulith_core::interrupts;
use semulith_core::outcome::ModelError;
use semulith_core::privilege::PrivilegedHart;
use semulith_core::state_e31::ArchitecturalState;

/// The address map (Table 4), without the reserved ranges, the debug block and the I²C block.
pub mod map {
    use super::Region;

    macro_rules! regions {
        ($($name:ident $base:literal $size:literal $doc:literal;)*) => {$(
            #[doc = $doc]
            pub const $name: Region = Region { base: $base, size: $size };
        )*};
    }
    regions! {
        MODE 0x1000 0x1000 "The small ROM that the core starts in, and the mode pins.";
        MASK_ROM 0x1_0000 0x2000 "The mask ROM.";
        OTP_MEMORY 0x2_0000 0x2000 "The memory that is programmed once.";
        CLINT 0x0200_0000 0x1_0000 "The timer block.";
        ITIM 0x0800_0000 0x2000 "The memory for instructions.";
        PLIC 0x0C00_0000 0x400_0000 "The interrupt controller.";
        AON 0x1000_0000 0x1000 "The always-on domain.";
        PRCI 0x1000_8000 0x1000 "The clock generator.";
        OTP 0x1001_0000 0x1000 "The registers of the memory that is programmed once.";
        GPIO 0x1001_2000 0x1000 "The pins.";
        UART0 0x1001_3000 0x1000 "The first serial port.";
        QSPI0 0x1001_4000 0x1000 "The serial interface with the flash memory.";
        PWM0 0x1001_5000 0x1000 "The first modulator.";
        UART1 0x1002_3000 0x1000 "The second serial port.";
        SPI1 0x1002_4000 0x1000 "The second serial interface.";
        PWM1 0x1002_5000 0x1000 "The second modulator.";
        SPI2 0x1003_4000 0x1000 "The third serial interface.";
        PWM2 0x1003_5000 0x1000 "The third modulator.";
        FLASH 0x2000_0000 0x2000_0000 "The window that shows the flash memory.";
        DTIM 0x8000_0000 0x4000 "The memory for data.";
    }
}

/// Where the core begins after a reset (§5.1).
pub const RESET_VECTOR: u64 = 0x1004;

/// The mode ROM (Table 6): seven words, and for each value of the pins the address it leads to (Table 7).
const MODE_ROM: [u32; 6] = [
    0x0000_0297, // auipc t0, 0
    0xFFC2_A303, // lw t1, -4(t0)
    0x0033_1313, // slli t1, t1, 3
    0x0062_82B3, // add t0, t0, t1
    0x0FC2_A283, // lw t0, 252(t0)
    0x0002_8067, // jr t0
];
const MODE_TARGETS: [u32; 4] = [0x1004, 0x2000_0000, 0x2_0000, 0x1_0000];

/// The mask ROM's one instruction, a jump to the memory that is programmed once (§5.1.1).
const MASK_ROM: u32 = 0x0001_006F;

/// The interrupt sources (Table 26): the first number of each device.
const SOURCES: usize = 52;
const SOURCE_WATCHDOG: u32 = 1;
const SOURCE_RTC: u32 = 2;
const SOURCE_UART: u32 = 3;
const SOURCE_SPI: u32 = 5;
const SOURCE_GPIO: u32 = 8;
const SOURCE_PWM: u32 = 40;

/// The pins behind which the devices stand (Table 53), signal by signal.
const UART_RX: [u32; 2] = [16, 23];
const UART_TX: [u32; 2] = [17, 18];
const PWM_PINS: [[u32; 4]; 3] = [[0, 1, 2, 3], [20, 19, 21, 22], [10, 11, 12, 13]];
const SPI1_SELECTS: [u32; 4] = [2, 8, 9, 10];
const SPI1_CLOCK: u32 = 5;
const SPI2_SELECT: u32 = 26;
const SPI2_CLOCK: u32 = 29;

/// What the chip's owner knows and the manual leaves to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Made {
    /// What makes the fast clock.
    pub clocks: prci::Sources,
    /// What makes the slow clock.
    pub slow: aon::Sources,
    /// The level of the two mode pins.
    pub mode: u32,
    /// What is in the memory that is programmed once.
    pub otp: Vec<u8>,
    /// How many frames each queue of a serial interface holds.
    pub depth: usize,
}

/// One character on its way out of a serial port.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Character {
    /// Which port sent it.
    pub port: usize,
    /// The character.
    pub byte: u8,
    /// How long a bit of it was, in cycles.
    pub bit: u64,
    /// The cycles in a second while it left.
    pub hz: u64,
}

/// What is around the chip.
pub trait Around {
    /// What hangs on the lines of the serial interface that is for the flash memory.
    fn flash(&mut self) -> &mut impl Wires;
    /// The chip drives these pins, and no others. The answer is what the outside drives.
    fn pins(&mut self, ours: Control) -> Control;
    /// A character has left whole.
    fn hear(&mut self, character: Character);
    /// A cycle passes, `hz` of which make a second, and the first serial port listens. A character may have arrived
    /// whole; `bit` says how many cycles the port takes a bit for.
    fn speak(&mut self, hz: u64, bit: u64) -> Option<u8>;
    /// A cycle passes, `hz` of which make a second. While the core does not run it is one of the slow clock.
    fn passes(&mut self, hz: u64);
}

/// Lines with nothing on them. A line that nobody drives reads low, as a pin without a pull-up does.
struct Nothing;

impl Wires for Nothing {
    fn select(&mut self, _levels: u32) {}
    fn transfer(&mut self, _frame: Frame) -> u8 {
        0
    }
}

/// A serial port with the character that is leaving.
#[derive(Clone, Debug)]
struct Port {
    uart: Uart,
    leaving: Option<(u8, u64)>,
    left: u64,
}

impl Port {
    fn new() -> Self {
        let shape = uart::Shape {
            div_bits: 16,
            div_init: 3,
        };
        Self {
            uart: Uart::clocked(shape),
            leaving: None,
            left: 0,
        }
    }

    /// One cycle. The character that has left, with the length of its bits.
    fn tick(&mut self) -> Option<(u8, u64)> {
        let mut gone = None;
        if self.left > 0 {
            self.left -= 1;
            if self.left == 0 {
                gone = self.leaving.take();
            }
        }
        if self.leaving.is_none() {
            if let Some((byte, bits)) = self.uart.begin() {
                let bit = self.uart.bit();
                self.leaving = Some((byte, bit));
                self.left = bits * bit;
            }
        }
        gone
    }
}

/// The chip but for its core, whose state the caller holds.
#[derive(Clone, Debug)]
pub struct Fe310 {
    made: Made,
    itim: Ram,
    dtim: Ram,
    clint: Clint,
    plic: Plic,
    aon: Aon,
    prci: Prci,
    otp: Otp,
    gpio: Gpio,
    ports: [Port; 2],
    spis: [Spi; 3],
    pwms: [Pwm; 3],
    /// The frequency of the fast clock, or 0, and how much of a cycle of the slow one has passed, in parts of it.
    hz: u64,
    slow_hz: u64,
    slow_part: u64,
    /// The levels that the interrupt controller has been given, each source at its bit.
    lines: u64,
    notifies: bool,
    /// What the outside drives, as the pins have been told.
    outside: Control,
    behind: [Function; 2],
    /// The core is held in reset.
    is_held: bool,
    is_powered: bool,
    cycles: u64,
    slow_cycles: u64,
    /// Accesses to the I²C block, which has no model, and which the program is told by a fault.
    unmodelled: u64,
}

/// The I²C block's place (Table 4).
const I2C0: Region = Region {
    base: 0x1001_6000,
    size: 0x1000,
};

impl Fe310 {
    /// The chip when power is applied. The core is held in reset until the power unit has run its wakeup program.
    #[must_use]
    pub fn new(made: Made) -> Self {
        let shape = |selects, flash| spi::Shape {
            selects,
            flash,
            depth: made.depth,
        };
        let mut chip = Self {
            itim: Ram::complemented(map::ITIM.base, map::ITIM.size),
            dtim: Ram::complemented(map::DTIM.base, map::DTIM.size),
            clint: Clint::new(1),
            plic: Plic::new(plic::Shape {
                sources: SOURCES,
                contexts: 1,
                priority_bits: 3,
            }),
            aon: Aon::new(made.slow.clone()),
            prci: Prci::new(made.clocks.clone()),
            otp: Otp::new(&made.otp),
            gpio: Gpio::new(),
            ports: [Port::new(), Port::new()],
            spis: [
                Spi::new(shape(1, true)),
                Spi::new(shape(4, false)),
                Spi::new(shape(1, false)),
            ],
            pwms: [Pwm::new(8), Pwm::new(16), Pwm::new(16)],
            hz: 0,
            slow_hz: 0,
            slow_part: 0,
            lines: 0,
            notifies: false,
            outside: Control::default(),
            behind: [Function::default(); 2],
            is_held: true,
            is_powered: true,
            cycles: 0,
            slow_cycles: 0,
            unmodelled: 0,
            made,
        };
        chip.clocks_changed();
        chip
    }

    /// The reset pin was low for a while.
    pub fn press_reset(&mut self) {
        self.aon.reset(Cause::External);
        self.hold();
    }

    /// Say whether the wakeup pin is low.
    pub fn press_wakeup(&mut self, is_low: bool) {
        self.aon.dwakeup(is_low);
    }

    /// Place `image` at `addr` in one of the chip's two memories, before the run.
    ///
    /// # Errors
    /// [`bus::OutsideRam`], with nothing written.
    pub fn load_image(&mut self, addr: u64, image: &[u8]) -> Result<(), bus::OutsideRam> {
        let len = image.len() as u64;
        for (region, ram) in [(map::DTIM, &mut self.dtim), (map::ITIM, &mut self.itim)] {
            if let Some(at) = region.offset(addr, len) {
                ram.write(at as usize, image);
                return Ok(());
            }
        }
        Err(bus::OutsideRam)
    }

    /// Copy what one of the chip's two memories holds at `addr` into `out`.
    ///
    /// # Errors
    /// [`bus::OutsideRam`], with `out` as it was.
    pub fn read_ram(&self, addr: u64, out: &mut [u8]) -> Result<(), bus::OutsideRam> {
        let len = out.len() as u64;
        for (region, ram) in [(map::DTIM, &self.dtim), (map::ITIM, &self.itim)] {
            if let Some(at) = region.offset(addr, len) {
                ram.read(at as usize, out);
                return Ok(());
            }
        }
        Err(bus::OutsideRam)
    }

    /// The frequency of the core's clock in Hz. `None` if it stands still.
    #[must_use]
    pub fn hfclk(&self) -> Option<u64> {
        (self.hz != 0).then_some(self.hz)
    }

    /// Cycles of the core's clock and of the slow clock since power was applied.
    #[must_use]
    pub fn cycles(&self) -> (u64, u64) {
        (self.cycles, self.slow_cycles)
    }

    /// Accesses to the I²C block, which has no model.
    #[must_use]
    pub fn unmodelled(&self) -> u64 {
        self.unmodelled
    }

    /// The timer block, the clock generator and the pins, for what they noted.
    #[must_use]
    pub fn gpio(&self) -> &Gpio {
        &self.gpio
    }

    /// The core runs: it is not held in reset, and its clock does not stand still.
    #[must_use]
    pub fn runs(&self) -> bool {
        !self.is_held && self.hz != 0
    }

    /// The core, if its program does nothing more by itself, does nothing for ever: no interrupt that it listens to can
    /// come, the power unit does nothing by itself, and no character is still leaving. Which of its devices the program
    /// listens to is not asked, so one that waits for a device may be thought to wait on.
    pub fn rests(&self, hart: &mut ArchitecturalState) -> bool {
        if self.aon.may_act() {
            return false;
        }
        if !self.runs() {
            return true;
        }
        if self.ports.iter().any(|port| port.leaving.is_some()) {
            return false;
        }
        // The chip drives the levels again at its next step.
        hart.drive(Inputs {
            machine_timer: true,
            machine_external: true,
            ..self.inputs()
        });
        if hart.hart_state().is_waiting() {
            !interrupts::wake_pending(hart)
        } else {
            interrupts::pending(hart).is_none()
        }
    }

    /// One step: an instruction of `hart` and a cycle of its clock, or a cycle of the slow clock if the core does not run.
    ///
    /// # Errors
    /// The processor's model or its contract failed. Never the program's doing.
    pub fn step<A: Around>(
        &mut self,
        hart: &mut ArchitecturalState,
        around: &mut A,
        seen: &mut dyn HartObserver,
    ) -> Result<(), ModelError> {
        if !self.runs() {
            // If the slow clock stands still as well, nothing moves until a reset.
            if self.slow_hz != 0 {
                self.slow_cycle(hart);
                around.passes(self.slow_hz);
            }
            self.pins_move(around);
            return Ok(());
        }
        hart.drive(self.inputs());
        bus::step(&mut OnBus { chip: self, around }, hart, seen)?;
        self.cycle(hart, around);
        Ok(())
    }

    /// What the core is handed before its next step. It has no time register of its own.
    fn inputs(&self) -> Inputs {
        Inputs {
            machine_software: self.clint.software_pending(0),
            machine_timer: self.clint.timer_pending(0),
            machine_external: self.notifies,
            ..Inputs::default()
        }
    }

    /// One cycle of the fast clock.
    fn cycle<A: Around>(&mut self, hart: &mut ArchitecturalState, around: &mut A) {
        self.cycles += 1;
        if self.hz == 0 {
            // The instruction has stopped its own clock. Only the slow one goes on.
            return;
        }
        self.otp.advance(1, self.hz);
        around.passes(self.hz);
        for (port, serial) in self.ports.iter_mut().enumerate() {
            if let Some((byte, bit)) = serial.tick() {
                let given = self.gpio.is_given(UART_TX[port], 0);
                if given {
                    let hz = self.hz;
                    around.hear(Character {
                        port,
                        byte,
                        bit,
                        hz,
                    });
                }
            }
        }
        let port = &mut self.ports[0].uart;
        if port.listens() && self.gpio.is_given(UART_RX[0], 0) {
            if let Some(byte) = around.speak(self.hz, port.bit()) {
                port.arrives(byte);
            }
        }
        self.spis[0].advance(1, around.flash());
        for spi in &mut self.spis[1..] {
            spi.advance(1, &mut Nothing);
        }
        for pwm in &mut self.pwms {
            pwm.advance(1);
        }
        self.slow_part += self.slow_hz;
        while self.slow_part >= self.hz {
            self.slow_part -= self.hz;
            self.slow_cycle(hart);
            if self.is_held {
                break;
            }
        }
        self.pins_move(around);
        self.lines_reach_the_controller();
    }

    /// One cycle of the slow clock.
    fn slow_cycle(&mut self, hart: &mut ArchitecturalState) {
        self.slow_cycles += 1;
        // If the watchdog bites, the power unit takes the core's reset up again, like at every other reset.
        let _ = self.aon.tick();
        if !self.is_held {
            self.clint.tick(1);
        }
        let outputs = self.aon.outputs();
        if outputs & aon::PMU_OUT_0 == 0 && self.is_powered {
            // The board takes the core's supply away, and what the two memories held is gone.
            self.itim = Ram::complemented(map::ITIM.base, map::ITIM.size);
            self.dtim = Ram::complemented(map::DTIM.base, map::DTIM.size);
        }
        self.is_powered = outputs & aon::PMU_OUT_0 != 0;
        let held = outputs & (aon::CORERST | aon::HFCLKRST) != 0;
        if held && !self.is_held {
            self.hold();
        } else if !held && self.is_held {
            self.is_held = false;
            hart.reset(RESET_VECTOR);
        }
        self.clocks_changed();
        self.lines_reach_the_controller();
    }

    /// The core's domain is in reset: everything but the always-on domain and what the memories hold.
    fn hold(&mut self) {
        self.is_held = true;
        self.clint.reset();
        self.plic.reset();
        self.prci.reset();
        self.otp.reset();
        self.gpio.reset();
        self.ports = [Port::new(), Port::new()];
        self.spis.iter_mut().for_each(Spi::reset);
        self.pwms.iter_mut().for_each(Pwm::reset);
        self.lines = 0;
        self.notifies = false;
        self.clocks_changed();
    }

    /// The program may have chosen other frequencies. The part of a slow cycle that has passed stays that part.
    fn clocks_changed(&mut self) {
        let hz = self.prci.hfclk().unwrap_or(0);
        if self.hz != hz {
            if hz != 0 && self.hz != 0 {
                let part = u128::from(self.slow_part) * u128::from(hz) / u128::from(self.hz);
                self.slow_part = part as u64;
            } else {
                self.slow_part = 0;
            }
            self.hz = hz;
        }
        self.slow_hz = self.aon.lfclk().unwrap_or(0);
    }

    /// The devices behind the pins may have moved them.
    fn pins_move(&mut self, around: &mut impl Around) {
        let behind = self.functions();
        for (which, function) in behind.into_iter().enumerate() {
            if self.behind[which] != function {
                self.behind[which] = function;
                self.gpio.function(which, function);
            }
        }
        let outside = around.pins(self.gpio.pins());
        if self.outside != outside {
            self.outside = outside;
            self.gpio.outside(outside);
        }
    }

    /// What the devices want at the pins that are given to them. A pin of a serial block shows its level at rest: the
    /// characters go from end to end whole.
    fn functions(&self) -> [Function; 2] {
        let pin = |number: u32| 1 << number;
        let mut serial = Function::default();
        let mut drives = |number: u32, level: bool| {
            serial.output.pins |= pin(number);
            serial.output.value |= u32::from(level) << number;
            serial.output_en.pins |= pin(number);
            serial.output_en.value |= pin(number);
        };
        UART_TX.iter().for_each(|number| drives(*number, true));
        let levels = self.spis[1].levels();
        for (which, number) in SPI1_SELECTS.iter().enumerate() {
            drives(*number, levels >> which & 1 != 0);
        }
        drives(SPI1_CLOCK, self.spis[1].rests_high());
        drives(SPI2_SELECT, self.spis[2].levels() & 1 != 0);
        drives(SPI2_CLOCK, self.spis[2].rests_high());
        for number in UART_RX {
            serial.input_en.pins |= pin(number);
            serial.input_en.value |= pin(number);
        }
        let mut waves = Function::default();
        for (pwm, pins) in self.pwms.iter().zip(PWM_PINS) {
            let outputs = pwm.outputs();
            for (which, number) in pins.iter().enumerate() {
                waves.output.pins |= pin(*number);
                waves.output.value |= (outputs >> which & 1) << number;
            }
        }
        waves.output_en = Control {
            pins: waves.output.pins,
            value: waves.output.pins,
        };
        [serial, waves]
    }

    /// The levels of the devices' interrupts, each at the bit of its source's number (Table 26).
    fn levels(&self) -> u64 {
        let at = |source: u32, level: bool| u64::from(level) << source;
        let mut lines = at(SOURCE_WATCHDOG, self.aon.watchdog_interrupt());
        lines |= at(SOURCE_RTC, self.aon.rtc_interrupt());
        for (source, port) in (SOURCE_UART..).zip(&self.ports) {
            lines |= at(source, port.uart.interrupt());
        }
        for (source, spi) in (SOURCE_SPI..).zip(&self.spis) {
            lines |= at(source, spi.interrupt());
        }
        lines |= u64::from(self.gpio.interrupts()) << SOURCE_GPIO;
        for (source, pwm) in (SOURCE_PWM..).step_by(4).zip(&self.pwms) {
            lines |= u64::from(pwm.pending()) << source;
        }
        lines
    }

    fn lines_reach_the_controller(&mut self) {
        if self.is_held {
            return;
        }
        let lines = self.levels();
        let mut changed = lines ^ self.lines;
        let mut looks = self.plic.pass() || changed != 0;
        while changed != 0 {
            let source = changed.trailing_zeros();
            self.plic.drive(source as usize, lines >> source & 1 != 0);
            changed &= changed - 1;
            looks = true;
        }
        self.lines = lines;
        if looks {
            self.notifies = self.plic.notifies(0);
        }
    }

    /// The mode ROM as the core reads it.
    fn mode_rom(&self, offset: u64) -> u32 {
        let word = offset as usize / 4;
        match word {
            0 => self.made.mode & 0b11,
            1..=6 => MODE_ROM[word - 1],
            0x40..=0x47 if word.is_multiple_of(2) => MODE_TARGETS[(word - 0x40) / 2],
            _ => 0,
        }
    }

    /// A load of `width` at `offset`, or a store of `data`, in the device at `region`.
    fn device(
        &mut self,
        region: Region,
        offset: u64,
        width: AccessWidth,
        data: Option<u64>,
    ) -> Result<u64, Failure> {
        macro_rules! either {
            ($device:expr) => {{
                let device = $device;
                match data {
                    None => device.load(offset, width),
                    Some(data) => device.store(offset, width, data).map(|()| 0),
                }
            }};
        }
        let answer = match region {
            // The block itself takes any width at a reserved offset.
            map::CLINT if width.bytes() < 4 => Err(Failure::AccessFault),
            map::CLINT => either!(&mut self.clint),
            map::PLIC => {
                let answer = either!(&mut self.plic);
                self.notifies = self.plic.notifies(0);
                answer
            }
            map::AON => either!(&mut self.aon),
            map::PRCI => either!(&mut self.prci),
            map::OTP => either!(&mut self.otp),
            map::GPIO => either!(&mut self.gpio),
            map::UART0 => either!(&mut self.ports[0].uart),
            map::UART1 => either!(&mut self.ports[1].uart),
            map::QSPI0 => either!(&mut self.spis[0]),
            map::SPI1 => either!(&mut self.spis[1]),
            map::SPI2 => either!(&mut self.spis[2]),
            map::PWM0 => either!(&mut self.pwms[0]),
            map::PWM1 => either!(&mut self.pwms[1]),
            _ => either!(&mut self.pwms[2]),
        };
        if data.is_some() && matches!(region, map::PRCI | map::AON) {
            self.clocks_changed();
        }
        answer
    }
}

/// The devices that take loads, stores and atomic operations (Table 4, attribute A).
const DEVICES: [Region; 15] = [
    map::CLINT,
    map::PLIC,
    map::AON,
    map::PRCI,
    map::OTP,
    map::GPIO,
    map::UART0,
    map::QSPI0,
    map::PWM0,
    map::UART1,
    map::SPI1,
    map::PWM1,
    map::SPI2,
    map::PWM2,
    I2C0,
];

/// The chip with what is around it, as the core's requests reach them.
struct OnBus<'a, A> {
    chip: &'a mut Fe310,
    around: &'a mut A,
}

impl<A: Around> Environment for OnBus<'_, A> {
    fn request(&mut self, request: Request) -> Result<Response, BoundaryError> {
        let (addr, width) = bus::target(request)?;
        let len = width.bytes();
        let chip = &mut *self.chip;
        // The chip refuses a load-reserved wherever it goes, and with it a store-conditional, which never has a reservation
        // (§3.5).
        if matches!(
            request,
            Request::LoadReserved { .. } | Request::StorePermission { .. }
        ) {
            return Err(Failure::AccessFault.into());
        }
        for (region, ram) in [(map::DTIM, &mut chip.dtim), (map::ITIM, &mut chip.itim)] {
            if let Some(offset) = region.offset(addr, len) {
                return Ok(bus::memory(ram, request, offset as usize, len as usize));
            }
        }
        let data = match request {
            Request::Store { data, .. } => Some(data),
            _ => None,
        };
        let is_fetch = matches!(request, Request::Fetch { .. } | Request::FetchParcel { .. });
        let is_load = matches!(request, Request::Load { .. });
        if is_fetch || is_load {
            if let Some(value) = chip.read_only(addr, width, self.around.flash()) {
                let value = value?;
                return Ok(match request {
                    Request::Fetch { .. } => Response::Fetch(value as u32),
                    Request::FetchParcel { .. } => Response::FetchParcel(value as u16),
                    _ => Response::Load(value),
                });
            }
        }
        if is_fetch {
            return Err(Failure::AccessFault.into());
        }
        let there = DEVICES
            .iter()
            .find_map(|r| Some((*r, r.offset(addr, len)?)));
        let (region, offset) = there.ok_or(Failure::AccessFault)?;
        if region == I2C0 {
            chip.unmodelled += 1;
            return Err(Failure::AccessFault.into());
        }
        let answer = chip.device(region, offset, width, data)?;
        Ok(data.map_or(Response::Load(answer), |_| Response::StoreDone))
    }
}

impl Fe310 {
    /// A read of a memory that no program writes. `None` if none is there.
    fn read_only(
        &mut self,
        addr: u64,
        width: AccessWidth,
        flash: &mut impl Wires,
    ) -> Option<Result<u64, Failure>> {
        let len = width.bytes();
        let part = |word: u32, offset: u64| {
            u64::from(word) >> (8 * (offset % 4)) & (u64::MAX >> (64 - 8 * len))
        };
        if let Some(offset) = map::FLASH.offset(addr, len) {
            return Some(self.spis[0].read(offset, width, flash));
        }
        if let Some(offset) = map::OTP_MEMORY.offset(addr, len) {
            return Some(self.otp.read(offset, width));
        }
        if let Some(offset) = map::MASK_ROM.offset(addr, len) {
            let word = if offset < 4 { MASK_ROM } else { 0 };
            return Some(Ok(part(word, offset)));
        }
        let offset = map::MODE.offset(addr, len)?;
        Some(Ok(part(self.mode_rom(offset), offset)))
    }
}

#[cfg(test)]
mod tests;
