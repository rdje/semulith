//! The RP2040, Raspberry Pi's microcontroller with two Cortex-M0+ processors (`MCU-RP2040.3`).
//!
//! The devices are units of their own, the modules `rp2040_…`, and the processor is [`semulith_armv6m`]. This is what the chip adds: its
//! address map ([`bus`]), the way from the first volt to the first instruction, the clocks and who runs from which, the lines from
//! the devices to the processors, and what stands behind which pin ([`pins`], [`flash`]). The data sheet gives all of it; what it leaves
//! open is a decision of the board's record.
//!
//! **Time** counts in cycles of the system's clock, which the program chooses. An instruction happens whole at its beginning; then its
//! cycles pass for everything else, those that the bus makes it wait among them. Every other clock goes on by its own frequency
//! beside this one, to the last cycle and without rounding. While the system's clock stands, time passes in microseconds.
//!
//! What has no model yet: DMA, the programmable blocks, PWM, SPI, I²C, the converter, and the clock of the date. An access to
//! one of them is a fault, and counted.

pub mod bus;
pub mod flash;
pub mod pins;
pub mod rom;

use crate::ram::Ram;
use crate::rp2040_busctrl::Fabric;
use crate::rp2040_clocks::{Clock, Clocks, Sources};
use crate::rp2040_io::{Bank, Signal, To};
use crate::rp2040_pads::{Outside, Pads};
use crate::rp2040_pll::Pll;
use crate::rp2040_psm::{self as psm, Psm};
use crate::rp2040_resets::{Part, Resets};
use crate::rp2040_rosc::Rosc;
use crate::rp2040_sio::Sio;
use crate::rp2040_ssi::Ssi;
use crate::rp2040_sys::{Identity, Platform, Settings};
use crate::rp2040_timer::Timer;
use crate::rp2040_uart::Uart;
use crate::rp2040_usb::{Host, Unplugged, Usb};
use crate::rp2040_vreg::{Output, Supply};
use crate::rp2040_watchdog::Watchdog;
use crate::rp2040_xip::Cache;
use crate::rp2040_xosc::Xosc;
use crate::spi::Wires;
use bus::OnBus;
use flash::Behind;
use pins::Levels;
use semulith_armv6m::exceptions::{EXTERNAL, NMI, SYS_TICK};
use semulith_armv6m::{Options, Processor, Step};
use semulith_core::env::ContractViolation;

/// The two processors (§2.4): the choices that the chip made for them. All 32 interrupts are there for a program, though no device
/// has the last six (§2.3.2).
pub const CORTEX_M0P: Options = Options {
    cpuid: 0x410C_C601,
    interrupts: 32,
    regions: 8,
    vector_mask: 0xFFFF_FF00,
    unprivileged: true,
    debug: true,
    multiplier: 1,
    timer: true,
    calibration: 0,
    debugger: false,
};

/// Time while the system's clock stands: so many steps in a second.
const STILL: u64 = 1_000_000;
/// So many cycles pass at once at most, so that no pin moves much later than it should.
const SLICE: u64 = 32;
const NANOSECONDS: u64 = 1_000_000_000;

/// The clock gates that a model looks at, as bits of `ENABLED0` and `ENABLED1` (§2.15.7).
const CLK_SYS_SIO: u32 = 1 << 23;
const CLK_SYS_TIMER: u32 = 1 << 5;
const CLK_PERI_UART: [u32; 2] = [1 << 6, 1 << 8];
const CLK_SYS_UART: [u32; 2] = [1 << 7, 1 << 9];
const CLK_SYS_XIP: u32 = 1 << 13;
const CLK_USB: u32 = 1 << 10 | 1 << 11;
/// What the clock of USB has to be.
const USB_HZ: u64 = 48_000_000;

/// The interrupts (Table 80): the first number of each device.
const IRQ_TIMER: u32 = 0;
const IRQ_USB: u32 = 5;
const IRQ_XIP: u32 = 6;
const IRQ_IO_BANK0: u32 = 13;
const IRQ_IO_QSPI: u32 = 14;
const IRQ_SIO: u32 = 15;
const IRQ_CLOCKS: u32 = 17;
const IRQ_UART: u32 = 20;

/// The parts of the chip that the reset controller holds and that have a model.
const HELD: [Part; 14] = [
    Part::Busctrl,
    Part::IoBank0,
    Part::IoQspi,
    Part::PadsBank0,
    Part::PadsQspi,
    Part::PllSys,
    Part::PllUsb,
    Part::Syscfg,
    Part::Sysinfo,
    Part::Tbman,
    Part::Timer,
    Part::Uart0,
    Part::Uart1,
    Part::Usbctrl,
];

/// What the chip's owner knows and the data sheet leaves open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Made {
    /// What the boot ROM holds: up to 16 KiB from address 0 on. [`rom::own`] is a boot program for it.
    pub rom: Vec<u8>,
    /// How fast the ring oscillator swings with eight stages of the lowest drive, in Hz.
    pub ring: u64,
    /// The crystal, or the clock at its pin, in Hz.
    pub crystal: Option<u64>,
    /// What comes in at the two pins for clocks, in Hz, once a program gives them that function.
    pub clocks_in: [Option<u64>; 2],
}

/// What is around the chip.
pub trait Around {
    /// What hangs on the lines for the flash memory.
    fn flash(&mut self) -> &mut dyn Wires;
    /// What else hangs on the line that selects the flash memory. A button of the board pulls it low there.
    fn on_select(&mut self) -> Outside {
        Outside::Open
    }
    /// The 30 pins have these levels, and the chip drives those that it says. The answer is what the outside does with them.
    fn pins(&mut self, ours: Levels) -> Levels;
    /// So many cycles pass, `hz` of which make a second.
    fn passes(&mut self, cycles: u64, hz: u64);
    /// What is at the other end of the two wires of USB.
    fn cable(&mut self) -> Option<&mut dyn Host> {
        None
    }
}

/// What a program did that no register tells it, by how often.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Notes {
    /// Accesses to a device that has no model.
    pub unmodelled: u64,
    /// Accesses to an address where nothing is.
    pub unmapped: u64,
    /// Writes to the boot ROM. They do nothing, and most of them are mistakes: address 0 is where a pointer to nothing points.
    pub rom_writes: u64,
    /// Accesses to a device that is held in reset. They read 0 and write nothing.
    pub held: u64,
    /// Accesses to a memory that is powered down. They work, which is more than the data sheet says.
    pub powered_down: u64,
    /// Reads of the flash memory that had no answer.
    pub unanswered: u64,
    /// Frames for the flash memory whose clock did not leave the chip.
    pub silent: u64,
    /// Exchanges of a computer with the USB controller while the clock of the processors was not faster than its own by a tenth. All are told here;
    /// the real chip may lose some (known error RP2040-E16).
    pub usb_slow: u64,
    /// Those while the clock of the controller was not one of 48 MHz.
    pub usb_odd: u64,
}

/// A clock beside that of the system: how fast it is, and what is left of a cycle, in parts of a cycle of the other one.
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

    /// The other clock is as fast as `new` now, and was as fast as `old`. The part of a cycle that has passed stays that part.
    fn rebase(&mut self, old: u64, new: u64) {
        self.part = (u128::from(self.part) * u128::from(new) / u128::from(old)) as u64;
    }
}

/// One processor, and how it stands in time.
#[derive(Clone, Debug)]
struct Core {
    cpu: Processor,
    /// It is out of reset.
    is_out: bool,
    /// The cycles until its next step.
    left: u64,
    /// Its last step left it where it was: it sleeps, or it jumped to where it is.
    stays: bool,
    /// The word that it has fetched last, and what follows in it: a program that goes straight on does not fetch it twice.
    held: Option<(u32, u32)>,
}

impl Core {
    fn new() -> Self {
        Self {
            cpu: Processor::new(CORTEX_M0P),
            is_out: false,
            left: 0,
            stays: false,
            held: None,
        }
    }
}

/// The chip.
#[derive(Clone, Debug)]
pub struct Rp2040 {
    cores: [Core; 2],
    rest: Rest,
}

/// The chip but for its processors.
#[derive(Clone, Debug)]
struct Rest {
    made: Made,
    /// The six memories, one behind the other. Only [`bus`] knows which word is in which.
    sram: Ram,
    supply: Supply,
    psm: Psm,
    /// The parts that the power-on state machine had let go when it was looked at last.
    out: u32,
    is_held: bool,
    resets: Resets,
    /// The parts that the reset controller held then, by their place in [`HELD`].
    held: [bool; HELD.len()],
    xosc: Xosc,
    rosc: Rosc,
    /// That of the system, and that of USB.
    plls: [Pll; 2],
    clocks: Clocks,
    watchdog: Watchdog,
    timer: Timer,
    sio: Sio,
    /// The bank for the board, and that for the flash memory.
    banks: [Bank; 2],
    pads: [Pads; 2],
    uarts: [Uart; 2],
    usb: Usb,
    ssi: Ssi,
    cache: Cache,
    identity: Identity,
    platform: Platform,
    settings: Settings,
    fabric: Fabric,
    wiring: pins::Wiring,
    /// The system's clock in Hz, or [`STILL`] if it stands.
    base: u64,
    is_still: bool,
    nanoseconds: Rate,
    crystal: Rate,
    ring: Rate,
    reference: Rate,
    peripheral: Rate,
    serial_bus: Rate,
    /// Something may have changed a clock.
    is_retimed: bool,
    cycles: u64,
    notes: Notes,
}

impl Rp2040 {
    /// The chip when power is applied. It begins to run by itself.
    #[must_use]
    pub fn new(made: Made) -> Self {
        let rate = |hz| Rate { hz, part: 0 };
        let mut supply = Supply::new();
        follow(&mut supply);
        let rest = Rest {
            sram: Ram::complemented(bus::SRAM.base, bus::SRAM.size),
            supply,
            psm: Psm::new(),
            out: 0,
            is_held: true,
            resets: Resets::new(),
            held: [true; HELD.len()],
            xosc: Xosc::new(),
            rosc: Rosc::new(made.ring),
            plls: [Pll::new(), Pll::new()],
            clocks: Clocks::new(),
            watchdog: Watchdog::new(),
            timer: Timer::new(),
            sio: Sio::new(),
            banks: [Bank::user(), Bank::flash()],
            pads: [Pads::user(), Pads::flash()],
            uarts: [Uart::new(), Uart::new()],
            usb: Usb::new(),
            ssi: Ssi::new(),
            cache: Cache::new(),
            identity: Identity::default(),
            platform: Platform::default(),
            settings: Settings::new(),
            fabric: Fabric::new(),
            wiring: pins::Wiring::new(),
            base: STILL,
            is_still: true,
            nanoseconds: rate(NANOSECONDS),
            crystal: rate(made.crystal.unwrap_or(0)),
            ring: rate(0),
            reference: rate(0),
            peripheral: rate(0),
            serial_bus: rate(0),
            is_retimed: true,
            cycles: 0,
            notes: Notes::default(),
            made,
        };
        Self {
            cores: [Core::new(), Core::new()],
            rest,
        }
    }

    /// The level of the pin `RUN`, which holds the chip in reset while it is low.
    pub fn set_run(&mut self, level: bool) {
        self.rest.supply.set_run(level);
    }

    /// The debug port for a rescue holds the chip in reset, or lets it go (§2.3.4.2). The boot program finds a flag then.
    pub fn set_rescue(&mut self, holds: bool) {
        self.rest.supply.set_rescue(holds);
    }

    /// A processor, to look at.
    #[must_use]
    pub fn processor(&self, number: usize) -> &Processor {
        &self.cores[number].cpu
    }

    /// Whether a processor is out of reset.
    #[must_use]
    pub fn is_out(&self, number: usize) -> bool {
        self.cores[number].is_out
    }

    /// How fast a clock is now, in Hz. `None` if it stands.
    #[must_use]
    pub fn frequency(&self, clock: Clock) -> Option<u64> {
        self.rest.clocks.output(clock)
    }

    /// The cycles since power was applied: those of the system's clock, and microseconds while it stood.
    #[must_use]
    pub fn cycles(&self) -> u64 {
        self.rest.cycles
    }

    /// What a program did that no register tells it.
    #[must_use]
    pub fn notes(&self) -> Notes {
        self.rest.notes
    }

    /// The levels at the 30 pins, and which of them the chip drives.
    #[must_use]
    pub fn levels(&self) -> Levels {
        self.rest.wiring.ours()
    }

    /// Whether a serial port takes characters at this pin.
    #[must_use]
    pub fn hears(&self, pin: usize) -> bool {
        match self.rest.banks[0].signal(pin) {
            Some(Signal::UartRx(n)) => self.rest.uarts[usize::from(n)].listens(),
            _ => false,
        }
    }

    /// Nothing but the outside can move a processor any more. Each one that is out of reset sleeps or jumps to where it is, or their clock
    /// stands; and nothing will come: no alarm, no tick of a processor's timer that interrupts, no bite of the watchdog, no clock that is about
    /// to begin, and no character that is still leaving.
    #[must_use]
    pub fn rests(&self) -> bool {
        if self.cores.iter().any(|core| core.is_out && !core.stays) && !self.rest.is_still {
            return false;
        }
        let rest = &self.rest;
        let begins = rest.xosc.is_running() && !rest.xosc.is_stable();
        if begins
            || rest.watchdog.is_on()
            || rest.clocks.next_event().is_some()
            || !self.cores.iter().any(|core| core.is_out)
        {
            return false;
        }
        if rest.is_still {
            return true;
        }
        if rest.uarts.iter().any(Uart::is_sending) {
            return false;
        }
        let mut awaited = rest.timer.awaited() | u32::from(rest.usb.will_tell()) << IRQ_USB;
        for (n, uart) in (0..).zip(&rest.uarts) {
            awaited |= u32::from(uart.will_remind()) << (IRQ_UART + n);
        }
        self.cores.iter().enumerate().all(|(which, core)| {
            let moves = |number| core.cpu.would_go_on(number);
            let ticks = core.cpu.timer().will_interrupt() && moves(SYS_TICK);
            let lines = rest.interrupts(which) | awaited;
            let calls = (0..32).any(|n| lines >> n & 1 != 0 && moves(EXTERNAL + n));
            let is_nmi = rest.settings.is_nmi(which, lines) && moves(NMI);
            let goes_on = core.cpu.is_called() || ticks || calls || is_nmi;
            !core.is_out || core.stays && !goes_on
        })
    }

    /// The USB controller, for what a program has asked of it and what it was not made for.
    #[must_use]
    pub const fn usb(&self) -> &Usb {
        &self.rest.usb
    }

    /// Whether a computer at the cable could make a processor go on that sleeps.
    #[must_use]
    pub fn answers_a_computer(&self) -> bool {
        self.rest.usb.listens() && self.listens_to(IRQ_USB)
    }

    /// Whether a processor would go on if the interrupt `line` came.
    #[must_use]
    pub fn listens_to(&self, line: u32) -> bool {
        let number = EXTERNAL + line as u8;
        let would = |core: &Core| core.is_out && core.cpu.would_go_on(number);
        self.cores.iter().any(would)
    }

    /// Write `image` to the memories from `addr` on, before the run. The addresses are those of the first range, where words go from one
    /// memory to the next.
    ///
    /// # Errors
    /// [`crate::bus::OutsideRam`], with nothing written.
    pub fn load_image(&mut self, addr: u64, image: &[u8]) -> Result<(), crate::bus::OutsideRam> {
        let at = bus::SRAM.offset(addr, image.len() as u64);
        let at = at.ok_or(crate::bus::OutsideRam)?;
        self.rest.sram.write(at as usize, image);
        Ok(())
    }

    /// Copy what the memories hold from `addr` on into `out`.
    ///
    /// # Errors
    /// [`crate::bus::OutsideRam`], with `out` as it was.
    pub fn read_ram(&self, addr: u64, out: &mut [u8]) -> Result<(), crate::bus::OutsideRam> {
        let at = bus::SRAM.offset(addr, out.len() as u64);
        self.rest
            .sram
            .read(at.ok_or(crate::bus::OutsideRam)? as usize, out);
        Ok(())
    }

    /// One step: what the processor does whose turn it is, and then the time to the next turn. The answer says which processor that was, and
    /// what it did. `None` if none runs yet, or if their clock stands.
    ///
    /// # Errors
    /// The model broke its contract. Never the program's doing.
    pub fn step<A: Around>(
        &mut self,
        around: &mut A,
    ) -> Result<Option<(usize, Step)>, ContractViolation> {
        let mut done = None;
        let mut left = 1;
        if !self.rest.is_still {
            if let Some(which) = self.turn() {
                if self.cores[which].left == 0 {
                    done = Some((which, self.act(which, around)?));
                }
            }
            left = self.turn().map_or(1, |which| self.cores[which].left);
        }
        while left > 0 {
            let cycles = left.min(SLICE);
            left -= cycles;
            if !self.rest.is_still {
                for core in &mut self.cores {
                    core.left = core.left.saturating_sub(cycles);
                }
            }
            let (was_held, base) = (self.rest.is_held, self.rest.base);
            self.pass(cycles, around)?;
            if self.rest.is_held != was_held || self.rest.base != base {
                break;
            }
        }
        Ok(done)
    }

    /// The processor whose next step comes first. If both come at the same time, processor 0 is the first.
    fn turn(&self) -> Option<usize> {
        let out = (0..2).filter(|which| self.cores[*which].is_out);
        out.min_by_key(|which| self.cores[*which].left)
    }

    /// A step of a processor. Its cycles are still to pass.
    fn act<A: Around>(&mut self, which: usize, around: &mut A) -> Result<Step, ContractViolation> {
        let Core { cpu, held, .. } = &mut self.cores[which];
        let lines = self.rest.interrupts(which);
        cpu.drive(lines, self.rest.settings.is_nmi(which, lines));
        let mut bus = OnBus::new(&mut self.rest, around, which, held);
        let from = (cpu.pc(), cpu.r(13));
        let step = cpu.act(&mut bus)?;
        let cycles = bus.cycles(cpu.cost().into());
        self.cores[which].left = cycles;
        self.cores[which].stays = match step {
            Step::Instruction => (self.cores[which].cpu.pc(), self.cores[which].cpu.r(13)) == from,
            Step::Exception(_) => false,
            Step::Asleep | Step::LockedUp | Step::Halted(_) => true,
        };
        let cpu = &mut self.cores[which].cpu;
        // Without its clock the timer of the processor stands too.
        if !cpu.sleeps_deeply() {
            cpu.pass(cycles);
        }
        let is_reset = cpu.reset_requested();
        if cpu.take_event_sent() {
            self.cores[1 - which].cpu.send_in_event();
        }
        if is_reset {
            self.start(which, around)?;
        }
        Ok(step)
    }

    /// A processor comes out of its reset, and reads where its program begins.
    fn start<A: Around>(&mut self, which: usize, around: &mut A) -> Result<(), ContractViolation> {
        let core = &mut self.cores[which];
        (core.is_out, core.stays, core.held) = (true, false, None);
        let mut bus = OnBus::new(&mut self.rest, around, which, &mut core.held);
        core.cpu.reset(&mut bus)
    }

    /// Let `cycles` cycles of the system's clock pass, or microseconds if it stands.
    fn pass<A: Around>(&mut self, cycles: u64, around: &mut A) -> Result<(), ContractViolation> {
        let is_asleep = self.cores.iter().all(|c| c.is_out && c.cpu.sleeps_deeply());
        let ticks = self.rest.pass(cycles, is_asleep, around);
        for core in &mut self.cores {
            if ticks > 0 && core.is_out && !core.cpu.sleeps_deeply() {
                core.cpu.reference_ticks(ticks);
            }
        }
        for (which, bit) in [psm::PROC0, psm::PROC1].into_iter().enumerate() {
            let is_out = self.rest.out & bit != 0;
            if is_out && !self.cores[which].is_out {
                self.cores[which].left = 0;
                self.start(which, around)?;
            }
            self.cores[which].is_out = is_out;
        }
        Ok(())
    }
}

/// The core's supply comes from the regulator, and follows it at once.
fn follow(supply: &mut Supply) {
    match supply.output() {
        Output::Regulated(millivolts) => {
            supply.set_core(millivolts);
            supply.set_output(millivolts);
        }
        Output::Grounded => {
            supply.set_core(0);
            supply.set_output(0);
        }
        Output::Released => {}
    }
}

impl Rest {
    /// As [`Rp2040::pass`]. The answer is how many ticks of the watchdog came.
    fn pass<A: Around>(&mut self, cycles: u64, is_asleep: bool, around: &mut A) -> u64 {
        let base = self.base;
        self.cycles += cycles;
        around.passes(cycles, base);
        self.supply.advance(self.nanoseconds.turns(cycles, base));
        self.power_changes();
        let mut ticks = 0;
        if !self.is_held {
            self.xosc.advance(self.crystal.turns(cycles, base));
            self.rosc.advance(self.ring.turns(cycles, base));
            let turns = self.reference.turns(cycles, base);
            self.psm.advance(turns, self.rosc.is_running());
            self.is_retimed |= self.clocks.next_event().is_some();
            self.clocks.advance(turns);
            ticks = self.reference_passes(turns);
            self.clocks.set_asleep(is_asleep);
            if !self.is_still {
                self.system_passes(cycles, around);
            }
            let turns = self.peripheral.turns(cycles, base);
            let gates = self.clocks.enabled()[1];
            for (n, uart) in self.uarts.iter_mut().enumerate() {
                let needs = CLK_PERI_UART[n] | CLK_SYS_UART[n];
                if gates & needs == needs {
                    uart.advance(turns);
                }
            }
            let turns = self.serial_bus.turns(cycles, base);
            if gates & CLK_USB == CLK_USB {
                let before = self.usb.notes().exchanges;
                match around.cable() {
                    Some(host) => self.usb.advance(turns, host),
                    None => self.usb.advance(turns, &mut Unplugged),
                }
                let count = self.usb.notes().exchanges - before;
                let hz = self.serial_bus.hz;
                // The clock of the processors has to be faster by a tenth (known error RP2040-E16).
                self.notes.usb_slow += if 10 * base < 11 * hz { count } else { 0 };
                self.notes.usb_odd += if hz == USB_HZ { 0 } else { count };
            }
        }
        self.settle();
        self.pins_move(around);
        ticks
    }

    /// Bring everything into agreement that a write may have changed: resets and clocks.
    fn settle(&mut self) {
        self.power_changes();
        self.parts_change();
        self.resets_change();
        self.clocks_change();
    }

    /// Cycles of the reference clock: the watchdog and what lives from its ticks. The answer is how many came.
    fn reference_passes(&mut self, turns: u64) -> u64 {
        let mut ticks = 0;
        let has_timer =
            self.clocks.enabled()[1] & CLK_SYS_TIMER != 0 && !self.resets.is_held(Part::Timer);
        for _ in 0..turns {
            if self.watchdog.cycle() {
                ticks += 1;
                if has_timer {
                    self.timer.tick();
                }
            }
            if self.watchdog.takes_reset() {
                self.psm.fire();
                self.resets.watchdog_fires();
            }
        }
        ticks
    }

    /// Cycles of the system's clock, for the devices that run from it.
    fn system_passes<A: Around>(&mut self, cycles: u64, around: &mut A) {
        let gates = self.clocks.enabled();
        if gates[0] & CLK_SYS_SIO != 0 && self.out & psm::SIO != 0 {
            self.sio.advance(cycles);
        }
        self.fabric.advance();
        if gates[1] & CLK_SYS_XIP != 0 && self.out & psm::XIP != 0 {
            let (cache, ssi, mut lines) = self.flash_lines(around.flash());
            cache.advance(cycles, &mut Behind::new(ssi, &mut lines));
            ssi.advance(cycles, &mut lines);
        }
    }

    /// The supply may hold the chip in reset, or let it go.
    fn power_changes(&mut self) {
        follow(&mut self.supply);
        let is_held = self.supply.is_held();
        if is_held && !self.is_held {
            self.psm.reset();
            self.watchdog.reset();
        }
        self.is_held = is_held;
    }

    /// The power-on state machine may have put parts into reset.
    fn parts_change(&mut self) {
        let out = self.psm.out();
        let gone = self.out & !out;
        self.out = out;
        if gone == 0 {
            return;
        }
        if gone & psm::ROSC != 0 {
            self.rosc.reset();
        }
        if gone & psm::XOSC != 0 {
            self.xosc.reset();
        }
        if gone & psm::CLOCKS != 0 {
            self.clocks.reset();
        }
        if gone & psm::RESETS != 0 {
            self.resets.reset();
        }
        if gone & psm::XIP != 0 {
            self.cache.reset();
            self.ssi.reset();
            self.wiring.release();
        }
        if gone & psm::VREG_AND_CHIP_RESET != 0 {
            self.supply.reset();
        }
        if gone & psm::SIO != 0 {
            self.sio.reset();
        }
        self.is_retimed = true;
    }

    /// The reset controller may have put devices into reset.
    fn resets_change(&mut self) {
        for (at, part) in HELD.into_iter().enumerate() {
            let is_held = self.resets.is_held(part);
            if is_held && !self.held[at] {
                self.reset(part);
            }
            self.held[at] = is_held;
        }
    }

    fn reset(&mut self, part: Part) {
        match part {
            Part::Busctrl => self.fabric.reset(),
            Part::IoBank0 => self.banks[0].reset(),
            Part::IoQspi => self.banks[1].reset(),
            Part::PadsBank0 => self.pads[0].reset(),
            Part::PadsQspi => self.pads[1].reset(),
            Part::PllSys => self.plls[0].reset(),
            Part::PllUsb => self.plls[1].reset(),
            Part::Syscfg => self.settings.reset(),
            Part::Timer => self.timer.reset(),
            Part::Uart0 => self.uarts[0].reset(),
            Part::Uart1 => self.uarts[1].reset(),
            Part::Usbctrl => self.usb.reset(),
            // They only show what they are.
            _ => {}
        }
        self.wiring.rewire();
        self.is_retimed = true;
    }

    /// The sources of the clocks may have changed, or what a program makes of them.
    fn clocks_change(&mut self) {
        let has_crystal = self.xosc.has_output();
        let xosc = self.made.crystal.filter(|_| has_crystal);
        if !self.is_retimed && self.wiring.crystal == xosc {
            return;
        }
        (self.is_retimed, self.wiring.crystal) = (false, xosc);
        for pll in &mut self.plls {
            pll.set_reference(xosc);
        }
        let clock_in = |n: usize, pin: usize| {
            let is_given = self.banks[0].signal(pin) == Some(Signal::ClockIn(n as u8));
            self.made.clocks_in[n].filter(|_| is_given)
        };
        self.clocks.set_sources(Sources {
            pll_sys: self.plls[0].output(),
            pll_usb: self.plls[1].output(),
            rosc: self.rosc.output(),
            rosc_ph: self.rosc.second_output(),
            xosc,
            gpin0: clock_in(0, 20),
            gpin1: clock_in(1, 22),
        });
        let system = self.clocks.output(Clock::Sys);
        let base = system.unwrap_or(STILL);
        if base != self.base {
            for rate in [
                &mut self.nanoseconds,
                &mut self.crystal,
                &mut self.ring,
                &mut self.reference,
                &mut self.peripheral,
                &mut self.serial_bus,
            ] {
                rate.rebase(self.base, base);
            }
            self.base = base;
        }
        self.is_still = system.is_none();
        self.ring.hz = self.rosc.output().unwrap_or(0);
        self.reference.hz = self.clocks.output(Clock::Ref).unwrap_or(0);
        self.peripheral.hz = self.clocks.output(Clock::Peri).unwrap_or(0);
        self.serial_bus.hz = self.clocks.output(Clock::Usb).unwrap_or(0);
    }

    /// The levels of the interrupts as the processor `which` has them (Table 80).
    fn interrupts(&self, which: usize) -> u32 {
        let at = |number: u32, level: bool| u32::from(level) << number;
        let to = [To::First, To::Second][which];
        let mut lines = (0..4).fold(0, |lines, alarm| {
            lines | at(IRQ_TIMER + alarm, self.timer.is_requested(alarm as usize))
        });
        lines |= at(IRQ_USB, self.usb.is_requested());
        lines |= at(IRQ_XIP, self.ssi.is_requested());
        lines |= at(IRQ_IO_BANK0, self.banks[0].interrupt(to));
        lines |= at(IRQ_IO_QSPI, self.banks[1].interrupt(to));
        lines |= at(IRQ_CLOCKS, self.clocks.interrupt());
        for (n, uart) in (0..).zip(&self.uarts) {
            lines |= at(IRQ_SIO + n, self.sio.interrupt(n as usize));
            lines |= at(IRQ_UART + n, uart.is_requested());
        }
        lines
    }
}

#[cfg(test)]
mod tests;
