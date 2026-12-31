//! The RP2350, the microcontroller of the Raspberry Pi Pico 2, with its two RISC-V processors (`MCU-RP2350.3`).
//!
//! The devices are units of their own, the modules `rp2350_…`, and the processor is the Hazard3 of `semulith_core`. This is what the chip
//! adds: its address map ([`bus`]), the way from the first volt to the first instruction, the clocks and who runs from which, the lines
//! from the devices to the processors, and what stands behind which pin ([`pins`]). The data sheet gives all of it; what it leaves open is
//! a decision of the board's record.
//!
//! **Time** counts in cycles of the system's clock, which the program chooses. An instruction happens whole at its beginning.
//! Then its cycles pass, those of the processor's own table ([`Pace`]) and those that the bus makes it wait. Every other clock goes on by its
//! own frequency beside this one, to the last cycle and without rounding. While the system's clock stands, time passes in microseconds.
//!
//! What has no model yet: the two Cortex-M33 processors, the power manager with its regulator and its low-power oscillator, the memory
//! that is written once, the blocks that control accesses and the bus, DMA, the programmable blocks, USB, PWM, SPI, I²C, the converter,
//! HSTX, and the generators of random numbers and of hashes. An access to one of them is a fault, and counted.

pub mod bus;
pub mod pins;
pub mod rom;

use crate::ram::Ram;
use crate::rp2040_bus::Block;
use crate::rp2040_io::To;
use crate::rp2040_pads::Outside;
use crate::rp2040_sys::Platform;
use crate::rp2040_uart::Uart;
use crate::rp2350_bootram::BootRam;
use crate::rp2350_clocks::{Clock, Clocks, Sources};
use crate::rp2350_io::{Bank, Signal};
use crate::rp2350_pads::Pads;
use crate::rp2350_pll::Pll;
use crate::rp2350_psm::{self as psm, Psm};
use crate::rp2350_qmi::Qmi;
use crate::rp2350_resets::{Part, Resets};
use crate::rp2350_rosc::Rosc;
use crate::rp2350_sio::{Sio, IRQ_MTIMECMP};
use crate::rp2350_sys::{Identity, Package, Settings};
use crate::rp2350_ticks::{Destination, Ticks};
use crate::rp2350_timer::Timer;
use crate::rp2350_watchdog::Watchdog;
use crate::rp2350_xip::Xip;
use crate::rp2350_xosc::Xosc;
use crate::spi::Wires;
use bus::OnBus;
use pins::Levels;
use semulith_core::exec_rv64gc::{HartEvent, HartObserver};
use semulith_core::inputs::Inputs;
use semulith_core::interrupts;
use semulith_core::outcome::ModelError;
use semulith_core::pace_hazard3::{Executed, Pace};
use semulith_core::privilege::{PrivilegeMode, PrivilegedHart};
use semulith_core::state_hazard3::{ArchitecturalState, CSR_MHARTID};
use semulith_core::timekeeping;

/// Where a RISC-V processor begins after a reset (§5.10.1): near the end of the boot ROM.
pub const ENTRY: u64 = 0x7DFC;

/// Time while the system's clock stands: so many steps in a second.
const STILL: u64 = 1_000_000;
/// So many cycles pass at once at most, so that no pin moves much later than it should.
const SLICE: u64 = 32;

/// The clock gates that a model looks at, as bits of `ENABLED0` and `ENABLED1` (§8.1.7).
const CLK_SYS_SIO: u32 = 1 << 31;
const CLK_REF_TICKS: u32 = 1 << 17;
const CLK_SYS_TIMER: [u32; 2] = [1 << 19, 1 << 20];
const CLK_PERI_UART: [u32; 2] = [1 << 22, 1 << 24];
const CLK_SYS_UART: [u32; 2] = [1 << 23, 1 << 25];
const CLK_SYS_XIP: u32 = 1 << 29;

/// The interrupts (Table 95): the first number of each device. [`Sio::interrupts`] has its own at their places.
const IRQ_TIMER: [u32; 2] = [0, 4];
const IRQ_IO_BANK0: u32 = 21;
const IRQ_IO_QSPI: u32 = 23;
const IRQ_CLOCKS: u32 = 30;
const IRQ_UART: u32 = 33;
const IRQ_PLL: u32 = 42;

/// The parts of the chip that the reset controller holds and that have a model.
const HELD: [Part; 13] = [
    Part::IoBank0,
    Part::IoQspi,
    Part::PadsBank0,
    Part::PadsQspi,
    Part::PllSys,
    Part::PllUsb,
    Part::Syscfg,
    Part::Sysinfo,
    Part::Tbman,
    Part::Timer0,
    Part::Timer1,
    Part::Uart0,
    Part::Uart1,
];

/// What the chip's owner knows and the data sheet leaves open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Made {
    /// What the boot ROM holds: up to 32 KiB from address 0 on. The processors begin at [`ENTRY`]. [`rom::own`] is a boot program for it.
    pub rom: Vec<u8>,
    /// The package, which says how many pins there are.
    pub package: Package,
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
    /// The pins have these levels, and the chip drives those that it says. The answer is what the outside does with them.
    fn pins(&mut self, ours: Levels) -> Levels;
    /// So many cycles pass, `hz` of which make a second.
    fn passes(&mut self, cycles: u64, hz: u64);
}

/// What a program did that no register tells it, by how often.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Notes {
    /// Accesses to a device that has no model.
    pub unmodelled: u64,
    /// Accesses to an address where nothing is.
    pub unmapped: u64,
    /// Accesses of a program in user mode to what is for machine mode alone after a reset.
    pub forbidden: u64,
    /// Writes to the boot ROM.
    pub rom_writes: u64,
    /// Accesses to a device that is held in reset. They read 0 and write nothing.
    pub held: u64,
    /// Accesses to a memory that is powered down. They work, which is more than the data sheet says.
    pub powered_down: u64,
    /// Bytes for the flash memory that did not reach it, because its pins or their pads were not set up.
    pub silent: u64,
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
    hart: ArchitecturalState,
    pace: Pace,
    /// It is out of reset.
    is_out: bool,
    /// The cycles until its next step.
    left: u64,
    /// Its last step left it where it was: it waits, or it jumped to where it is.
    stays: bool,
    /// It waits for an interrupt, and has no turn until one comes.
    sleeps: bool,
}

/// Who watches a step, and whether an exception or an interrupt came in it.
struct Watched<'a> {
    seen: &'a mut dyn HartObserver,
    is_trap: bool,
}

impl HartObserver for Watched<'_> {
    fn event(&mut self, event: HartEvent) {
        self.is_trap |= matches!(event, HartEvent::Trap { .. } | HartEvent::Interrupt { .. });
        self.seen.event(event);
    }
}

/// The chip.
#[derive(Clone, Debug)]
pub struct Rp2350 {
    cores: [Core; 2],
    rest: Rest,
}

/// The chip but for its processors.
#[derive(Clone, Debug)]
struct Rest {
    made: Made,
    /// The ten memories, one behind the other. Only [`bus`] knows which word is in which.
    sram: Ram,
    /// The level of the pin `RUN` lets the chip run.
    is_let_go: bool,
    is_held: bool,
    psm: Psm,
    /// The parts that the power-on state machine had let go when it was looked at last.
    out: u32,
    resets: Resets,
    /// The parts that the reset controller held then, by their place in [`HELD`].
    held: [bool; HELD.len()],
    xosc: Xosc,
    rosc: Rosc,
    /// That of the system, and that of USB.
    plls: [Pll; 2],
    clocks: Clocks,
    ticks: Ticks,
    watchdog: Watchdog,
    timers: [Timer; 2],
    sio: Sio,
    /// The bank for the board, and that for the flash memory.
    banks: [Bank; 2],
    pads: [Pads; 2],
    uarts: [Uart; 2],
    boot_ram: BootRam,
    qmi: Qmi,
    /// Cycles that the interface to the flash memory still needs for what it has been asked.
    busy: u64,
    xip: Xip,
    identity: Identity,
    platform: Platform,
    settings: Settings,
    wiring: pins::Wiring,
    /// The system's clock in Hz, or [`STILL`] if it stands.
    base: u64,
    is_still: bool,
    crystal: Rate,
    ring: Rate,
    reference: Rate,
    peripheral: Rate,
    /// Something may have changed a clock.
    is_retimed: bool,
    cycles: u64,
    notes: Notes,
}

impl Rp2350 {
    /// The chip when power is applied. It begins to run by itself.
    #[must_use]
    pub fn new(made: Made) -> Self {
        let rest = Rest {
            sram: Ram::complemented(bus::SRAM.base, bus::SRAM.size),
            is_let_go: true,
            is_held: true,
            psm: Psm::new(),
            out: 0,
            resets: Resets::new(),
            held: [true; HELD.len()],
            xosc: Xosc::new(),
            rosc: Rosc::new(made.ring),
            plls: [Pll::new(), Pll::new()],
            clocks: Clocks::new(),
            ticks: Ticks::new(),
            watchdog: Watchdog::new(),
            timers: [Timer::new(), Timer::new()],
            sio: Sio::new(),
            banks: [Bank::user(), Bank::flash()],
            pads: [Pads::user(), Pads::flash()],
            uarts: [Uart::new(), Uart::new()],
            boot_ram: BootRam::new(),
            qmi: Qmi::new(),
            busy: 0,
            xip: Xip::new(),
            identity: Identity::new(made.package),
            platform: Platform::default(),
            settings: Settings::new(),
            wiring: pins::Wiring::new(),
            base: STILL,
            is_still: true,
            crystal: Rate {
                hz: made.crystal.unwrap_or_default(),
                ..Rate::default()
            },
            ring: Rate::default(),
            reference: Rate::default(),
            peripheral: Rate::default(),
            is_retimed: true,
            cycles: 0,
            notes: Notes::default(),
            made,
        };
        let core = || Core {
            hart: ArchitecturalState::zeroed_at(ENTRY),
            pace: Pace::new(),
            is_out: false,
            left: 0,
            stays: false,
            sleeps: false,
        };
        Self {
            cores: [core(), core()],
            rest,
        }
    }

    /// The level of the pin `RUN`, which holds the chip in reset while it is low.
    pub fn set_run(&mut self, level: bool) {
        self.rest.is_let_go = level;
    }

    /// A processor, to look at.
    #[must_use]
    pub fn hart(&self, number: usize) -> &ArchitecturalState {
        &self.cores[number].hart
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

    /// The levels at the pins, and which of them the chip drives.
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

    /// Write `image` to the memories from `addr` on, before the run.
    ///
    /// # Errors
    /// [`crate::bus::OutsideRam`], with nothing written.
    pub fn load_image(&mut self, addr: u64, image: &[u8]) -> Result<(), crate::bus::OutsideRam> {
        let at = bus::SRAM.offset(addr, image.len() as u64);
        self.rest
            .sram
            .write(at.ok_or(crate::bus::OutsideRam)? as usize, image);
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

    /// One step: what the processor does whose turn it is, and then the time to the next turn, or 32 cycles of it. The answer says
    /// which processor that was. `None` if none runs yet, if those that do not sleep still wait for what they have begun, or if their clock
    /// stands.
    ///
    /// # Errors
    /// The model broke its contract. Never the program's doing.
    pub fn step<A: Around>(
        &mut self,
        around: &mut A,
        seen: &mut dyn HartObserver,
    ) -> Result<Option<usize>, ModelError> {
        if self.rest.is_still {
            self.pass(1, around);
            return Ok(None);
        }
        let due = self.turn().filter(|which| self.cores[*which].left == 0);
        if let Some(which) = due {
            self.act(which, around, seen)?;
        }
        let cycles = self
            .turn()
            .map_or(1, |which| self.cores[which].left)
            .min(SLICE);
        for core in &mut self.cores {
            let slept = cycles.saturating_sub(core.left);
            core.left = core.left.saturating_sub(cycles);
            if core.sleeps {
                timekeeping::passes(&mut core.hart, slept);
            }
        }
        self.pass(cycles, around);
        for (which, core) in self
            .cores
            .iter_mut()
            .enumerate()
            .filter(|(_, core)| core.sleeps)
        {
            core.hart.drive(self.rest.inputs(which));
            core.sleeps = !interrupts::wake_pending(&core.hart);
        }
        Ok(due)
    }

    /// The processor whose next step comes first. If both come at the same time, processor 0 is the first. One that sleeps has none.
    fn turn(&self) -> Option<usize> {
        let runs = |core: &Core| core.is_out && !core.sleeps;
        let awake = (0..2).filter(|which| runs(&self.cores[*which]));
        awake.min_by_key(|which| self.cores[*which].left)
    }

    /// A step of a processor. Its cycles are still to pass.
    fn act<A: Around>(
        &mut self,
        which: usize,
        around: &mut A,
        seen: &mut dyn HartObserver,
    ) -> Result<(), ModelError> {
        let Core {
            hart,
            pace,
            left,
            stays,
            sleeps,
            ..
        } = &mut self.cores[which];
        hart.drive(self.rest.inputs(which));
        let from = hart.pc();
        let mut bus = OnBus::new(
            &mut self.rest,
            around,
            which,
            hart.mode() == PrivilegeMode::M,
        );
        let mut seen = Watched {
            seen,
            is_trap: false,
        };
        crate::bus::step(&mut bus, hart, &mut seen)?;
        let own = match bus.word() {
            _ if seen.is_trap => pace.traps(),
            Some(word) => pace.takes(Executed {
                word,
                from,
                to: hart.pc(),
            }),
            // it sleeps on: what woke it is over already
            None => 1,
        };
        *left = own + bus.waited();
        *sleeps = hart.hart_state().is_waiting();
        *stays = *sleeps || hart.pc() == from;
        let written = bus.written();
        // `mcycle` counts the first one with the step.
        timekeeping::passes(hart, *left - 1);
        // A write ends a reservation of the other processor (§2.1.6).
        for (addr, len) in written {
            self.cores[1 - which].hart.memory_written(addr, len);
        }
        Ok(())
    }

    /// Nothing but the outside can move a processor any more: each one that is out of reset waits or jumps to where it is, or their clock
    /// stands; and no interrupt to which one of them listens will come by itself. A watchdog that counts may bring something, so it is not rest.
    #[must_use]
    pub fn rests(&self) -> bool {
        let rest = &self.rest;
        let begins = rest.xosc.is_running() && !rest.xosc.is_stable();
        if begins
            || rest.clocks.next_event().is_some()
            || rest.watchdog.is_on()
            || !self.cores.iter().any(|core| core.is_out)
        {
            return false;
        }
        if rest.is_still {
            return true;
        }
        self.cores.iter().all(|core| !core.is_out || core.stays)
            && !rest.uarts.iter().any(Uart::is_sending)
            && !(0..2).any(|which| self.would_go_on(which, rest.awaited(which)))
    }

    /// Whether a processor would go on if the interrupt `line` came.
    #[must_use]
    pub fn listens_to(&self, line: u32) -> bool {
        (0..2).any(|which| self.would_go_on(which, 1 << line))
    }

    /// Whether the processor would go on, from a wait or from a jump to where it is, if these interrupts came beside those that are there.
    fn would_go_on(&self, which: usize, lines: u64) -> bool {
        let core = &self.cores[which];
        let mut inputs = self.rest.inputs(which);
        inputs.external_lines |= lines;
        inputs.machine_timer |= lines >> IRQ_MTIMECMP & 1 != 0;
        let mut hart = core.hart.clone();
        hart.drive(inputs);
        let goes_on = if hart.hart_state().is_waiting() {
            interrupts::wake_pending(&hart)
        } else {
            interrupts::pending(&hart).is_some()
        };
        core.is_out && goes_on
    }

    /// Let `cycles` cycles of the system's clock pass, or microseconds if it stands.
    fn pass<A: Around>(&mut self, cycles: u64, around: &mut A) {
        self.rest.pass(cycles, around);
        for (which, bit) in [psm::PROC0, psm::PROC1].into_iter().enumerate() {
            let is_out = self.rest.out & bit != 0;
            let core = &mut self.cores[which];
            if is_out && !core.is_out {
                core.hart.reset(ENTRY);
                core.hart.write_csr(CSR_MHARTID, which as u64);
                (core.pace, core.left) = (Pace::new(), 0);
                (core.stays, core.sleeps) = (false, false);
            }
            core.is_out = is_out;
        }
    }
}

impl Rest {
    /// What a processor is handed before its next step (§3.8.6): the lines of its interrupt controller, the interrupt of the
    /// timer, and the one that a program calls.
    fn inputs(&self, which: usize) -> Inputs {
        let lines = self.interrupts(which);
        Inputs {
            machine_software: self.sio.software_interrupt(which),
            machine_timer: lines >> IRQ_MTIMECMP & 1 != 0,
            external_lines: lines,
            ..Inputs::default()
        }
    }

    /// The levels of the interrupts as the processor `which` has them (Table 95).
    fn interrupts(&self, which: usize) -> u64 {
        let at = |number: u32, level: bool| u64::from(level) << number;
        let to = [To::First, To::Second][which];
        let mut lines = self.sio.interrupts(which);
        for (timer, first) in self.timers.iter().zip(IRQ_TIMER) {
            for alarm in 0..4 {
                lines |= at(first + alarm, timer.is_requested(alarm as usize));
            }
        }
        lines |= at(IRQ_IO_BANK0, self.banks[0].interrupt(to));
        lines |= at(IRQ_IO_QSPI, self.banks[1].interrupt(to));
        lines |= at(IRQ_CLOCKS, self.clocks.interrupt());
        for (n, (uart, pll)) in (0..).zip(self.uarts.iter().zip(&self.plls)) {
            lines |= at(IRQ_UART + n, uart.is_requested());
            lines |= at(IRQ_PLL + n, pll.interrupt());
        }
        lines
    }

    /// The interrupts that will come for this processor by themselves: those of the alarms and of its own time, and that of a character which
    /// has come and stays where it is.
    fn awaited(&self, which: usize) -> u64 {
        let mut lines = u64::from(self.sio.awaits(which)) << IRQ_MTIMECMP;
        for (timer, first) in self.timers.iter().zip(IRQ_TIMER) {
            lines |= u64::from(timer.awaited()) << first;
        }
        for (n, uart) in (0..).zip(&self.uarts) {
            lines |= u64::from(uart.will_remind()) << (IRQ_UART + n);
        }
        lines
    }

    fn pass<A: Around>(&mut self, cycles: u64, around: &mut A) {
        let base = self.base;
        self.cycles += cycles;
        around.passes(cycles, base);
        self.power_changes();
        if !self.is_held {
            self.xosc.advance(self.crystal.turns(cycles, base));
            self.rosc.advance(self.ring.turns(cycles, base));
            let turns = self.reference.turns(cycles, base);
            self.psm.advance(turns, self.rosc.is_running());
            self.is_retimed |= self.clocks.next_event().is_some();
            self.clocks.advance(turns);
            let ticks = self.reference_passes(turns);
            if !self.is_still {
                self.system_passes(cycles, ticks, around);
            }
            let turns = self.peripheral.turns(cycles, base);
            let gates = self.clocks.enabled()[1];
            for (n, uart) in self.uarts.iter_mut().enumerate() {
                let needs = CLK_PERI_UART[n] | CLK_SYS_UART[n];
                if gates & needs == needs {
                    uart.advance(turns);
                }
            }
        }
        self.settle();
        self.pins_move(around);
    }

    /// Bring everything into agreement that a write may have changed: resets and clocks.
    fn settle(&mut self) {
        self.parts_change();
        self.resets_change();
        self.clocks_change();
    }

    /// Cycles of the reference clock: the ticks and the watchdog. The answer is how many came for each of the two timers, and for that of the
    /// RISC-V processors.
    fn reference_passes(&mut self, turns: u64) -> [u64; 3] {
        let mut ticks = [0; 3];
        if self.clocks.enabled()[1] & CLK_REF_TICKS == 0 {
            return ticks;
        }
        for _ in 0..turns {
            let due = self.ticks.cycle();
            for (count, whose) in
                ticks
                    .iter_mut()
                    .zip([Destination::Timer0, Destination::Timer1, Destination::Riscv])
            {
                *count += u64::from(due.has(whose));
            }
            self.watchdog
                .advance(u64::from(due.has(Destination::Watchdog)));
            if self.watchdog.takes_reset() {
                self.psm.fire();
                self.resets.watchdog_fires();
            }
        }
        ticks
    }

    /// Cycles of the system's clock, for the devices that run from it.
    fn system_passes<A: Around>(
        &mut self,
        cycles: u64,
        [first, second, machine]: [u64; 3],
        around: &mut A,
    ) {
        let gates = self.clocks.enabled();
        if gates[0] & CLK_SYS_SIO != 0 && self.out & psm::SIO != 0 {
            self.sio.advance(cycles, machine);
        }
        for (n, (part, ticks)) in [(Part::Timer0, first), (Part::Timer1, second)]
            .into_iter()
            .enumerate()
        {
            if gates[1] & CLK_SYS_TIMER[n] != 0 && !self.resets.is_held(part) {
                self.timers[n].advance(cycles, ticks);
            }
        }
        // in its reset it has nothing to do, and nobody can tell it anything
        if gates[1] & CLK_SYS_XIP != 0 {
            let (xip, mut behind) = self.flash_lines(around.flash());
            xip.advance(cycles, &mut behind);
            behind.advance(cycles);
        }
    }

    /// The pin `RUN` may hold the chip in reset, or let it go.
    fn power_changes(&mut self) {
        let is_held = !self.is_let_go;
        if is_held && !self.is_held {
            self.psm.reset();
            self.watchdog.reset();
            // and the latches of the pads are shut again (§9.7)
            self.pads.iter_mut().for_each(Pads::power_up);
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
            self.ticks.reset();
        }
        if gone & psm::RESETS != 0 {
            self.resets.reset();
        }
        if gone & psm::BOOTRAM != 0 {
            self.boot_ram.reset();
        }
        if gone & psm::XIP != 0 {
            self.xip.reset();
            self.qmi.reset();
            self.busy = 0;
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
            Part::IoBank0 => self.banks[0].reset(),
            Part::IoQspi => self.banks[1].reset(),
            Part::PadsBank0 => self.pads[0].reset(),
            Part::PadsQspi => self.pads[1].reset(),
            Part::PllSys => self.plls[0].reset(),
            Part::PllUsb => self.plls[1].reset(),
            Part::Syscfg => self.settings.reset(),
            Part::Timer0 => self.timers[0].reset(),
            Part::Timer1 => self.timers[1].reset(),
            Part::Uart0 => self.uarts[0].reset(),
            Part::Uart1 => self.uarts[1].reset(),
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
        let clock_in = |n: u8| {
            let is_given =
                (0..pins::PINS).any(|pin| self.banks[0].signal(pin) == Some(Signal::ClockIn(n)));
            self.made.clocks_in[usize::from(n)].filter(|_| is_given)
        };
        self.clocks.set_sources(Sources {
            pll_sys: self.plls[0].output(),
            pll_usb: self.plls[1].output(),
            rosc: self.rosc.output(),
            rosc_ph: self.rosc.second_output(),
            xosc,
            lposc: None,
            gpin0: clock_in(0),
            gpin1: clock_in(1),
        });
        let system = self.clocks.output(Clock::Sys);
        let base = system.unwrap_or(STILL);
        if base != self.base {
            for rate in [
                &mut self.crystal,
                &mut self.ring,
                &mut self.reference,
                &mut self.peripheral,
            ] {
                rate.rebase(self.base, base);
            }
            self.base = base;
        }
        self.is_still = system.is_none();
        self.ring.hz = self.rosc.output().unwrap_or_default();
        self.reference.hz = self.clocks.output(Clock::Ref).unwrap_or_default();
        self.peripheral.hz = self.clocks.output(Clock::Peri).unwrap_or_default();
    }

    /// The device behind a place of the bus.
    fn block(&mut self, place: bus::Peripheral) -> Option<&mut dyn Block> {
        use bus::Peripheral as P;
        Some(match place {
            P::Sysinfo => &mut self.identity,
            P::Syscfg => &mut self.settings,
            P::Clocks => &mut self.clocks,
            P::Psm => &mut self.psm,
            P::Resets => &mut self.resets,
            P::Bank(n) => &mut self.banks[n],
            P::Pads(n) => &mut self.pads[n],
            P::Xosc => &mut self.xosc,
            P::Pll(n) => &mut self.plls[n],
            P::Uart(n) => &mut self.uarts[n],
            P::Timer(n) => &mut self.timers[n],
            P::Xip => &mut self.xip,
            P::Qmi => &mut self.qmi,
            P::Watchdog => &mut self.watchdog,
            P::BootRam => &mut self.boot_ram,
            P::Rosc => &mut self.rosc,
            P::Ticks => &mut self.ticks,
            P::Tbman => &mut self.platform,
            P::Missing | P::Nothing => return None,
        })
    }
}

#[cfg(test)]
mod tests;
