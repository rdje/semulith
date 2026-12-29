//! Who may read, write or execute where: the default map (§B3.1) and the memory protection unit (§B3.5).

use crate::processor::Processor;

/// The unit's registers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Protection {
    /// `MPU_CTRL`: bit 0 on, bit 1 also for HardFault and NMI, bit 2 the default map behind the regions.
    pub(crate) control: u32,
    /// `MPU_RNR`: the region that the next two registers show.
    pub(crate) number: u32,
    /// `MPU_RBAR` and `MPU_RASR` of each region.
    pub(crate) regions: [(u32, u32); 16],
}

/// The half gigabytes of the default map in which no program may stand: bit n is the one at n × 512 MiB (table B3-1).
const NEVER_EXECUTED: u32 = 1 << 2 | 1 << 5 | 1 << 6 | 1 << 7;

impl Processor {
    /// Whether the program that runs may access `addr`, which is not in the private peripheral bus.
    #[inline]
    pub(crate) fn allowed(&self, addr: u32, write: bool, fetch: bool) -> bool {
        if self.protection.control & 1 == 0 {
            return !fetch || NEVER_EXECUTED >> (addr >> 29) & 1 == 0;
        }
        self.permitted(addr, write, fetch)
    }

    fn permitted(&self, addr: u32, write: bool, fetch: bool) -> bool {
        let privileged = self.privileged();
        let default = !fetch || NEVER_EXECUTED >> (addr >> 29) & 1 == 0;
        if self.protection.control & 2 == 0 && self.execution_priority() < 0 {
            return default;
        }
        // The highest region that holds the address decides.
        for &(base, attributes) in self.protection.regions[..self.options.regions as usize]
            .iter()
            .rev()
        {
            let bits = (attributes >> 1 & 0x1F) + 1;
            if attributes & 1 == 0 || bits < 8 || bits < 32 && (addr ^ base) >> bits != 0 {
                continue;
            }
            let part = addr >> (bits - 3) & 7;
            if attributes >> (8 + part) & 1 != 0 {
                continue;
            }
            let reachable = match attributes >> 24 & 7 {
                1 => privileged,
                2 => privileged || !write,
                3 => true,
                5 => privileged && !write,
                6 | 7 => !write,
                _ => false,
            };
            let executable = attributes >> 28 & 1 == 0 && addr >> 29 != 7;
            return reachable && (!fetch || executable);
        }
        self.protection.control & 4 != 0 && privileged && default
    }
}

#[cfg(test)]
mod tests;
