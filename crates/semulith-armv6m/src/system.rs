//! The registers from `0xE000_E000`: system control, the timer SysTick, the interrupt controller, the protection unit (§B3.2 to §B3.5).

use crate::exceptions::{EXTERNAL, NMI, PEND_SV, SV_CALL, SYS_TICK};
use crate::processor::{Processor, Stop};

/// The timer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SysTick {
    /// `SYST_CSR` without its flag: bit 0 on, bit 1 interrupt, bit 2 counts the processor's cycles.
    pub(crate) control: u32,
    /// `COUNTFLAG`: it has reached 0 since the last look.
    pub(crate) reached: bool,
    /// `SYST_RVR`.
    pub(crate) reload: u32,
    /// `SYST_CVR`.
    pub(crate) current: u32,
}

impl SysTick {
    /// Whether it counts the processor's cycles.
    #[inline]
    #[must_use]
    pub fn counts_cycles(&self) -> bool {
        self.control & 5 == 5
    }

    /// Whether it counts the ticks of the reference clock.
    #[inline]
    #[must_use]
    pub fn counts_references(&self) -> bool {
        self.control & 5 == 1
    }

    /// The register at `offset` in the page `0xE000_E000`, from 0x10 to 0x1C. Reading the first one clears its flag. Without a reference
    /// clock, its bit 2 is always 1.
    pub fn register(&mut self, offset: u32, calibration: u32) -> u32 {
        match offset {
            0x010 => {
                let reached = std::mem::take(&mut self.reached);
                self.control | u32::from(reached) << 16 | calibration >> 29 & 4
            }
            0x014 => self.reload,
            0x018 => self.current,
            _ => calibration,
        }
    }

    /// A write there. Without a reference clock, it always counts the processor's cycles.
    pub fn set_register(&mut self, offset: u32, value: u32, calibration: u32) {
        match offset {
            0x010 => self.control = value & 7 | calibration >> 29 & 4,
            0x014 => self.reload = value & 0xFF_FFFF,
            0x018 => (self.current, self.reached) = (0, false),
            _ => {}
        }
    }

    /// Count `ticks` ticks of the clock that it uses; whether it reached 0 (§B3.3.1) and that is to interrupt.
    pub fn count(&mut self, mut ticks: u64) -> bool {
        let mut reached = false;
        while ticks > 0 {
            if self.current == 0 {
                if self.reload == 0 {
                    break;
                }
                self.current = self.reload;
                ticks -= 1;
                // Whole rounds end where they began.
                let round = u64::from(self.reload) + 1;
                reached |= ticks >= round;
                ticks %= round;
            } else {
                let now = ticks.min(u64::from(self.current));
                self.current -= now as u32;
                ticks -= now;
                reached |= self.current == 0;
            }
        }
        self.reached |= reached;
        reached && self.control & 2 != 0
    }

    /// Whether it counts and will interrupt.
    #[must_use]
    pub fn will_interrupt(&self) -> bool {
        self.control & 2 != 0 && self.until_zero().is_some()
    }

    /// The ticks until it reaches 0 the next time, if it ever does.
    #[must_use]
    pub fn until_zero(&self) -> Option<u64> {
        match (self.control & 1, self.current, self.reload) {
            (0, ..) | (_, 0, 0) => None,
            (_, 0, reload) => Some(u64::from(reload) + 1),
            (_, current, _) => Some(u64::from(current)),
        }
    }
}

/// The key without which a write to AIRCR does nothing, and what stands there when it is read.
const KEY: u32 = 0x05FA;
const KEY_READ: u32 = 0xFA05;
/// CCR: the stack is aligned at an exception, and an access that is not aligned is a fault. Both are always so.
const CONFIGURATION: u32 = 1 << 9 | 1 << 3;

impl Processor {
    /// `cycles` cycles of the processor's clock have passed.
    #[inline]
    pub fn pass(&mut self, cycles: u64) {
        self.cycles += cycles;
        if self.timer.counts_cycles() {
            self.count(cycles);
        }
    }

    /// The reference clock of the timer has ticked (§B3.3.1).
    pub fn reference_ticks(&mut self, ticks: u64) {
        if self.timer.counts_references() {
            self.count(ticks);
        }
    }

    fn count(&mut self, ticks: u64) {
        if self.timer.count(ticks) {
            self.pend(1 << SYS_TICK);
        }
    }

    /// The timer.
    #[must_use]
    pub fn timer(&self) -> &SysTick {
        &self.timer
    }

    /// A read in the private peripheral bus: words only, and only with privilege (§B3.1.1).
    pub(crate) fn private_load(&mut self, bytes: u32, addr: u32) -> Result<u32, Stop> {
        if !self.privileged() {
            return Err(Stop::Fault);
        }
        if bytes != 4 {
            return Err(Stop::Unpredictable);
        }
        Ok(if addr >> 12 == 0xE_000E {
            self.register(addr & 0xFFF)
        } else {
            0
        })
    }

    /// A write there.
    pub(crate) fn private_store(&mut self, bytes: u32, addr: u32, value: u32) -> Result<(), Stop> {
        if !self.privileged() {
            return Err(Stop::Fault);
        }
        if bytes != 4 {
            return Err(Stop::Unpredictable);
        }
        if addr >> 12 == 0xE_000E {
            self.set_register(addr & 0xFFF, value);
        }
        Ok(())
    }

    fn there(&self) -> u32 {
        if self.options.interrupts == 32 {
            u32::MAX
        } else {
            (1 << self.options.interrupts) - 1
        }
    }

    fn external_pending(&self) -> u32 {
        (self.pending >> EXTERNAL) as u32
    }

    fn pending_bit(&self, number: u8) -> u32 {
        (self.pending >> number & 1) as u32
    }

    /// The register at `offset`; a place without one reads as zero.
    fn register(&mut self, offset: u32) -> u32 {
        let timer = self.options.timer;
        let regions = self.options.regions;
        match offset {
            0x010..=0x01C if timer => self.timer.register(offset, self.options.calibration),
            0x100 | 0x180 => self.enabled,
            0x200 | 0x280 => self.external_pending(),
            0x400..=0x41C => {
                let first = usize::from(EXTERNAL) + (offset & 0x1C) as usize;
                (0..4)
                    .map(|i| u32::from(self.priority[first + i]) << (8 * i + 6))
                    .sum()
            }
            0xD00 => self.options.cpuid,
            0xD04 => self.interrupt_state(),
            0xD08 => self.vectors,
            0xD0C => KEY_READ << 16,
            0xD10 => self.scr,
            0xD14 => CONFIGURATION,
            0xD1C => u32::from(self.priority[usize::from(SV_CALL)]) << 30,
            0xD20 => {
                u32::from(self.priority[usize::from(SYS_TICK)]) << 30
                    | u32::from(self.priority[usize::from(PEND_SV)]) << 22
            }
            0xD24 if self.options.debug => self.pending_bit(SV_CALL) << 15,
            0xD90 => regions << 8,
            0xD94 => self.protection.control,
            0xD98 => self.protection.number,
            0xD9C => {
                self.protection.regions[self.protection.number as usize].0 | self.protection.number
            }
            0xDA0 => self.protection.regions[self.protection.number as usize].1,
            _ => 0,
        }
    }

    fn set_register(&mut self, offset: u32, value: u32) {
        let regions = self.options.regions;
        match offset {
            0x010..=0x01C if self.options.timer => {
                self.timer
                    .set_register(offset, value, self.options.calibration);
            }
            0x100 => self.enabled |= value & self.there(),
            0x180 => self.enabled &= !value,
            0x200 => self.pend(u64::from(value & self.there()) << EXTERNAL),
            // A line that is still up keeps its interrupt pending (§B3.4.1).
            0x280 => self.pending &= !(u64::from(value & !self.lines) << EXTERNAL),
            0x400..=0x41C => {
                let first = offset & 0x1C;
                for i in (0..4).filter(|i| first + i < self.options.interrupts) {
                    self.priority[(u32::from(EXTERNAL) + first + i) as usize] =
                        (value >> (8 * i + 6) & 3) as u8;
                }
            }
            0xD04 => self.set_interrupt_state(value),
            0xD08 => self.vectors = value & self.options.vector_mask,
            0xD0C if value >> 16 == KEY => self.reset_requested |= value & 4 != 0,
            0xD10 => self.scr = value & 0b1_0110,
            0xD1C => self.priority[usize::from(SV_CALL)] = (value >> 30) as u8,
            0xD20 => {
                self.priority[usize::from(PEND_SV)] = (value >> 22 & 3) as u8;
                if self.options.timer {
                    self.priority[usize::from(SYS_TICK)] = (value >> 30) as u8;
                }
            }
            0xD94 if regions > 0 => self.protection.control = value & 7,
            0xD98 if regions > 0 => self.protection.number = (value & 0xFF) % regions,
            0xD9C if regions > 0 => {
                if value & 1 << 4 != 0 {
                    self.protection.number = (value & 0xF) % regions;
                }
                self.protection.regions[self.protection.number as usize].0 = value & !0xFF;
            }
            0xDA0 if regions > 0 => {
                self.protection.regions[self.protection.number as usize].1 = value & 0x173F_FF3F
            }
            _ => {}
        }
    }

    /// ICSR (§B3.2.4).
    fn interrupt_state(&self) -> u32 {
        let next = self.most_urgent().map_or(0, u32::from);
        let mut value = self.pending_bit(NMI) << 31 | self.pending_bit(PEND_SV) << 28 | next << 12;
        if self.options.timer {
            value |= self.pending_bit(SYS_TICK) << 26;
        }
        if self.options.debug {
            value |= u32::from(self.next_exception().is_some()) << 23
                | u32::from(self.external_pending() != 0) << 22
                | u32::from(self.ipsr);
        }
        value
    }

    fn set_interrupt_state(&mut self, value: u32) {
        if value >> 27 & 1 != 0 {
            self.pending &= !(1 << PEND_SV);
        }
        if value >> 25 & 1 != 0 {
            self.pending &= !(1 << SYS_TICK);
        }
        let timer = value >> 26 & u32::from(self.options.timer);
        self.pend(
            u64::from(value >> 31) << NMI
                | u64::from(value >> 28 & 1) << PEND_SV
                | u64::from(timer) << SYS_TICK,
        );
    }
}

#[cfg(test)]
mod tests;
