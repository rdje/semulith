//! Who may read, write or execute where: the default map (§B3.1) and the memory protection unit (§B3.5).

use crate::processor::Processor;

/// The unit's registers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Protection {
    /// `MPU_CTRL`: bit 0 on, bit 1 also for priorities under 0, bit 2 the default map behind the regions.
    pub(crate) control: u32,
    /// `MPU_RNR`: the region that the next two registers show.
    pub(crate) number: u32,
    /// `MPU_RBAR` and `MPU_RASR` of each region.
    pub(crate) regions: [(u32, u32); 16],
}

/// The bits of the two registers of a region that can be written.
const BASE: u32 = !0x1F;
const ATTRIBUTES: u32 = 0x173F_FF3F;

/// The half gigabytes of the default map in which no program may stand: bit n is the one at n × 512 MiB (table B3-1).
const NEVER_EXECUTED: u32 = 1 << 2 | 1 << 5 | 1 << 6 | 1 << 7;

fn may_stand(addr: u32) -> bool {
    NEVER_EXECUTED >> (addr >> 29) & 1 == 0
}

impl Protection {
    fn shown(&mut self) -> &mut (u32, u32) {
        &mut self.regions[self.number as usize]
    }

    /// The register at `offset` from MPU_TYPE. The pair for a region can be seen at three more places (§B3.5.10).
    pub(crate) fn register(&mut self, offset: u32, regions: u32) -> u32 {
        match offset {
            0x00 => regions << 8,
            0x04 => self.control,
            0x08 => self.number,
            0x0C | 0x14 | 0x1C | 0x24 => self.shown().0 | self.number,
            _ => self.shown().1,
        }
    }

    /// A write there. A region that the unit does not have is the one with this number less the number of regions.
    pub(crate) fn set_register(&mut self, offset: u32, value: u32, regions: u32) {
        if regions == 0 {
            return;
        }
        match offset {
            0x04 => self.control = value & 7,
            0x08 => self.number = (value & 0xFF) % regions,
            0x0C | 0x14 | 0x1C | 0x24 => {
                if value & 1 << 4 != 0 {
                    self.number = (value & 0xF) % regions;
                }
                self.shown().0 = value & BASE;
            }
            0x10 | 0x18 | 0x20 | 0x28 => self.shown().1 = value & ATTRIBUTES,
            _ => {}
        }
    }

    /// The attributes of the highest region that holds the address (`ValidateAddress`).
    fn attributes(&self, addr: u32) -> Option<u32> {
        let holds = |&&(base, attributes): &&(u32, u32)| {
            let bits = (attributes >> 1 & 0x1F) + 1;
            let is_inside = bits == 32 || bits >= 5 && (addr ^ base) >> bits == 0;
            // A region of 256 bytes or more has eight parts that can be left out.
            let is_left_out = bits >= 8 && attributes >> (8 + (addr >> (bits - 3) & 7)) & 1 != 0;
            attributes & 1 != 0 && is_inside && !is_left_out
        };
        self.regions.iter().rev().find(holds).map(|region| region.1)
    }
}

impl Processor {
    /// Whether a program with or without privilege may access `addr`, which is not one of the processor's own registers.
    #[inline]
    pub(crate) fn allowed(&self, addr: u32, write: bool, fetch: bool, privileged: bool) -> bool {
        if self.protection.control & 1 == 0 {
            return !fetch || may_stand(addr);
        }
        self.permitted(
            addr,
            write,
            fetch,
            privileged,
            self.execution_priority() < 0,
        )
    }

    /// Whether the floating-point registers of an interrupted program may be written to `addr`. It decides whether that program was so urgent
    /// that the unit does not ask.
    pub(crate) fn allowed_to(&self, addr: u32, privileged: bool, is_urgent: bool) -> bool {
        self.protection.control & 1 == 0 || self.permitted(addr, true, false, privileged, is_urgent)
    }

    fn permitted(
        &self,
        addr: u32,
        write: bool,
        fetch: bool,
        privileged: bool,
        is_urgent: bool,
    ) -> bool {
        let default = !fetch || may_stand(addr);
        if self.protection.control & 2 == 0 && is_urgent {
            return default;
        }
        let Some(attributes) = self.protection.attributes(addr) else {
            return self.protection.control & 4 != 0 && privileged && default;
        };
        let is_reachable = match attributes >> 24 & 7 {
            1 => privileged,
            2 => privileged || !write,
            3 => true,
            5 => privileged && !write,
            6 | 7 => !write,
            _ => false,
        };
        is_reachable && (!fetch || attributes >> 28 & 1 == 0 && addr >> 29 != 7)
    }
}

#[cfg(test)]
mod tests;
