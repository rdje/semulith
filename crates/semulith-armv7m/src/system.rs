//! The registers from `0xE000_E000`: system control, the faults, the timer SysTick, the interrupt controller, the protection unit (§B3.2 to
//! §B3.5).

use crate::exceptions::{
    BUS_FAULT, DEBUG_MONITOR, EXTERNAL, MEM_MANAGE, NMI, PEND_SV, SV_CALL, SYS_TICK, USAGE_FAULT,
};
use crate::numbers::interrupts;
use crate::processor::{Fault, Processor, Stop};

/// The key without which a write to AIRCR does nothing, and what stands there when it is read.
const KEY: u32 = 0x05FA;
const KEY_READ: u32 = 0xFA05;
/// The bits of the Configuration and Control Register.
const CONFIGURATION: u32 = 0x31B;
/// CCR.USERSETMPEND: a program without privilege may write STIR.
const OPEN_TRIGGER: u32 = 1 << 1;
/// The Software Triggered Interrupt Register.
const TRIGGER: u32 = 0xF00;
/// The bits of DEMCR that mean something without a debugger: TRCENA, MON_PEND and MON_EN.
const MONITOR: u32 = 1 << 24 | 1 << 16;
const MONITOR_PENDING: u32 = 1 << 17;
/// The bits of the Auxiliary Control Register: DISFOLD, DISDEFWBUF and DISMCYCINT, and with a floating-point unit DISOOFP and DISFPCA.
const AUXILIARY: u32 = 7;
const AUXILIARY_FLOAT: u32 = 1 << 9 | 1 << 8;

/// The fields of the System Handler Control and State Register (§B3.2.13): bits that say of an exception that it is active, that it is
/// pending, and that it is switched on.
const ACTIVE: [(u32, u8); 7] = [
    (0, MEM_MANAGE),
    (1, BUS_FAULT),
    (3, USAGE_FAULT),
    (7, SV_CALL),
    (8, DEBUG_MONITOR),
    (10, PEND_SV),
    (11, SYS_TICK),
];
const PENDING: [(u32, u8); 4] = [
    (12, USAGE_FAULT),
    (13, MEM_MANAGE),
    (14, BUS_FAULT),
    (15, SV_CALL),
];
const ENABLED: [(u32, u8); 3] = [(16, MEM_MANAGE), (17, BUS_FAULT), (18, USAGE_FAULT)];

impl Processor {
    /// `cycles` cycles of the processor's clock have passed.
    #[inline]
    pub fn pass(&mut self, cycles: u64) {
        self.cycles += cycles;
        if self.timer.counts_cycles() && self.timer.count(cycles) {
            self.pend(SYS_TICK);
        }
    }

    /// The reference clock of the timer has ticked (§B3.3.1).
    pub fn reference_ticks(&mut self, ticks: u64) {
        if self.timer.counts_references() && self.timer.count(ticks) {
            self.pend(SYS_TICK);
        }
    }

    /// The timer.
    #[must_use]
    pub fn timer(&self) -> &semulith_armv6m::system::SysTick {
        &self.timer
    }

    /// A read in the private peripheral bus (§B3.1.1). A program without privilege gets a bus fault. The registers have 32 bits; bytes and
    /// halfwords can be read where the manual says so.
    pub(crate) fn private_load(
        &mut self,
        bytes: u32,
        addr: u32,
        privileged: bool,
    ) -> Result<u32, Stop> {
        if !privileged {
            return Err(Stop::Fault(Fault::DataBus(addr)));
        }
        if addr >> 12 != 0xE_000E {
            return Ok(0);
        }
        let offset = addr & 0xFFF;
        if bytes == 4 {
            return Ok(self.register(offset));
        }
        if !has_bytes(offset) {
            return Err(Stop::Unpredictable);
        }
        let word = self.register(offset & !3);
        Ok(word >> (8 * (offset & 3)) & (u32::MAX >> (32 - 8 * bytes)))
    }

    /// A write there.
    pub(crate) fn private_store(
        &mut self,
        bytes: u32,
        addr: u32,
        value: u32,
        privileged: bool,
    ) -> Result<(), Stop> {
        let (is_system, offset) = (addr >> 12 == 0xE_000E, addr & 0xFFF);
        let is_open = is_system && offset == TRIGGER && self.ccr & OPEN_TRIGGER != 0;
        if !privileged && !is_open {
            return Err(Stop::Fault(Fault::DataBus(addr)));
        }
        if !is_system {
            return Ok(());
        }
        if has_bytes(offset) {
            for i in 0..bytes {
                self.set_byte(offset + i, (value >> (8 * i)) as u8);
            }
            return Ok(());
        }
        if bytes != 4 {
            return Err(Stop::Unpredictable);
        }
        self.set_register(offset, value);
        Ok(())
    }

    /// The exception whose priority stands at an offset, if it can be changed.
    fn with_priority_at(&self, offset: u32) -> Option<u8> {
        let number = match offset {
            0xD18..=0xD23 => offset - 0xD18 + u32::from(MEM_MANAGE),
            _ => offset - 0x400 + u32::from(EXTERNAL),
        } as u8;
        let is_there = match number {
            MEM_MANAGE | BUS_FAULT | USAGE_FAULT | SV_CALL | DEBUG_MONITOR | PEND_SV | SYS_TICK => {
                true
            }
            _ => number >= EXTERNAL && self.has_interrupt(number),
        };
        is_there.then_some(number)
    }

    /// The registers that can be written byte by byte: priorities, and the marks of the faults, of which a 1 clears one.
    fn set_byte(&mut self, offset: u32, value: u8) {
        if offset & !3 == 0xD28 {
            self.faults &= !(u32::from(value) << (8 * (offset & 3)));
        } else if let Some(number) = self.with_priority_at(offset) {
            self.priority[usize::from(number)] = value & self.priority_mask();
        }
    }

    /// The register at `offset`; a place without one reads as zero.
    fn register(&mut self, offset: u32) -> u32 {
        let word = offset >> 2 & 7;
        match offset {
            0x004 => (self.options.interrupts - 1) / 32,
            0x008 => self.auxiliary,
            0x010..=0x01C => self.timer.register(offset, self.options.calibration),
            0x100..=0x11C | 0x180..=0x19C => self.enabled.external(word),
            0x200..=0x21C | 0x280..=0x29C => self.pending.external(word),
            0x300..=0x31C => self.active.external(word),
            0x400..=0x4EC | 0xD18..=0xD20 => (0..4)
                .filter_map(|i| Some((i, self.with_priority_at(offset + i)?)))
                .fold(0, |all, (i, number)| {
                    all | u32::from(self.priority[usize::from(number)]) << (8 * i)
                }),
            0xD00 => self.options.cpuid,
            0xD04 => self.interrupt_state(),
            0xD08 => self.vectors,
            0xD0C => KEY_READ << 16 | self.grouping << 8,
            0xD10 => self.scr,
            0xD14 => self.ccr,
            0xD24 => self.handler_state(),
            0xD28 => self.faults,
            0xD2C => self.hard,
            0xD30 => self.debug,
            0xD34 | 0xD38 => self.fault_address,
            0xD40..=0xD70 => self.options.features[(offset - 0xD40) as usize / 4],
            0xD90..=0xDB8 => self
                .protection
                .register(offset - 0xD90, self.options.regions),
            0xDFC => {
                self.monitor
                    | if self.pending.has(DEBUG_MONITOR) {
                        MONITOR_PENDING
                    } else {
                        0
                    }
            }
            _ => self.float_register(offset),
        }
    }

    fn set_register(&mut self, offset: u32, value: u32) {
        let word = offset >> 2 & 7;
        match offset {
            0x008 => {
                let float = if self.options.float {
                    AUXILIARY_FLOAT
                } else {
                    0
                };
                self.auxiliary = value & (AUXILIARY | float);
            }
            0x010..=0x01C => self
                .timer
                .set_register(offset, value, self.options.calibration),
            0x100..=0x11C => self.for_each(word, value, |cpu, n| cpu.enabled.set(n, true)),
            0x180..=0x19C => self.for_each(word, value, |cpu, n| cpu.enabled.set(n, false)),
            0x200..=0x21C => self.for_each(word, value, Self::pend),
            // A line that is still up keeps its interrupt pending (§B3.4.1).
            0x280..=0x29C => self.for_each(word, value, |cpu, n| {
                cpu.pending.set(n, cpu.lines.has(n));
            }),
            0xD04 => self.set_interrupt_state(value),
            0xD08 => self.vectors = value & self.options.vector_mask,
            0xD0C if value >> 16 == KEY => {
                self.grouping = value >> 8 & 7;
                self.reset_requested |= value & 4 != 0;
            }
            0xD10 => self.scr = value & 0b1_0110,
            0xD14 => self.ccr = value & CONFIGURATION,
            0xD24 => self.set_handler_state(value),
            0xD2C => self.hard &= !value,
            0xD30 => self.debug &= !value,
            0xD34 | 0xD38 => self.fault_address = value,
            0xD94..=0xDB8 => {
                self.protection
                    .set_register(offset - 0xD90, value, self.options.regions);
            }
            0xDFC => {
                self.monitor = value & MONITOR;
                self.enabled.set(DEBUG_MONITOR, value & 1 << 16 != 0);
                self.pending
                    .set(DEBUG_MONITOR, value & MONITOR_PENDING != 0);
            }
            TRIGGER => {
                let interrupt = value & 0x1FF;
                self.for_each(interrupt / 32, 1 << (interrupt % 32), Self::pend);
            }
            _ => self.set_float_register(offset, value),
        }
    }

    /// Do something with each external interrupt that has a 1 in `bits`, which stand for the interrupts from 32 × `word` on.
    fn for_each(&mut self, word: u32, bits: u32, act: impl Fn(&mut Self, u8)) {
        for (bit, number) in interrupts(word) {
            if bits >> bit & 1 != 0 && self.has_interrupt(number) {
                act(self, number);
            }
        }
    }

    /// ICSR (§B3.2.4).
    fn interrupt_state(&self) -> u32 {
        let bit = |number| u32::from(self.pending.has(number));
        let next = self.most_urgent().map_or(0, u32::from);
        let is_external = self.pending.iter().any(|n| n >= EXTERNAL);
        bit(NMI) << 31
            | bit(PEND_SV) << 28
            | bit(SYS_TICK) << 26
            | u32::from(self.next_exception().is_some()) << 23
            | u32::from(is_external) << 22
            | next << 12
            | u32::from(self.active.count() <= 1) << 11
            | u32::from(self.ipsr)
    }

    fn set_interrupt_state(&mut self, value: u32) {
        if value >> 27 & 1 != 0 {
            self.pending.set(PEND_SV, false);
        }
        if value >> 25 & 1 != 0 {
            self.pending.set(SYS_TICK, false);
        }
        for (bit, number) in [(31, NMI), (28, PEND_SV), (26, SYS_TICK)] {
            if value >> bit & 1 != 0 {
                self.pend(number);
            }
        }
    }

    /// SHCSR.
    fn handler_state(&self) -> u32 {
        [
            (&ACTIVE[..], &self.active),
            (&PENDING, &self.pending),
            (&ENABLED, &self.enabled),
        ]
        .iter()
        .flat_map(|(fields, set)| fields.iter().filter(|field| set.has(field.1)))
        .fold(0, |all, field| all | 1 << field.0)
    }

    fn set_handler_state(&mut self, value: u32) {
        for (fields, set) in [
            (&ACTIVE[..], &mut self.active),
            (&PENDING, &mut self.pending),
            (&ENABLED, &mut self.enabled),
        ] {
            for &(bit, number) in fields {
                set.set(number, value >> bit & 1 != 0);
            }
        }
    }
}

/// Whether a register can also be read and written by bytes and halfwords: the priorities and the marks of the faults (§B3.2.2, §B3.4.3).
fn has_bytes(offset: u32) -> bool {
    matches!(offset, 0x400..=0x4EF | 0xD18..=0xD23 | 0xD28..=0xD2B)
}

#[cfg(test)]
mod tests;
