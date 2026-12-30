//! The special registers that MRS and MSR reach (Armv7-M, table B5-1), and who may do so (§B5.2).

use crate::processor::Processor;

/// Whether `SYSm` names a register. The manual gives no meaning to an instruction with another number.
#[must_use]
pub fn exists(sysm: u32) -> bool {
    matches!(sysm, 0..=3 | 5..=9 | 16..=20)
}

impl Processor {
    /// What MRS reads. A program without privilege reads zero, except for the flags and CONTROL.
    #[must_use]
    pub fn special(&self, sysm: u32) -> u32 {
        match sysm {
            0..=7 => {
                let number = if sysm & 1 != 0 {
                    u32::from(self.ipsr)
                } else {
                    0
                };
                let flags = if sysm & 4 == 0 { self.apsr() } else { 0 };
                number | flags
            }
            20 => {
                u32::from(self.float.active) << 2
                    | u32::from(self.spsel) << 1
                    | u32::from(self.npriv)
            }
            _ if !self.privileged() => 0,
            8 => self.sp[0],
            9 => self.sp[1],
            16 => u32::from(self.primask),
            17 | 18 => u32::from(self.basepri),
            _ => u32::from(self.faultmask),
        }
    }

    /// What MSR writes. `mask` says which flags: bit 1 for N, Z, C, V and Q, bit 0 for GE. The number of the exception, the Thumb bit and
    /// the state of an IT block cannot be written; a program without privilege writes only the flags; which stack is in use is chosen
    /// in Thread mode only (§B1.4.4).
    pub fn set_special(&mut self, sysm: u32, mask: u32, value: u32) {
        if sysm < 4 {
            if mask & 1 != 0 {
                self.ge = (value >> 16 & 0xF) as u8;
            }
            if mask & 2 != 0 {
                self.set_flags(value);
            }
        }
        if !self.privileged() {
            return;
        }
        let level = value as u8 & self.priority_mask();
        match sysm {
            8 => self.sp[0] = value & !3,
            9 => self.sp[1] = value & !3,
            16 => self.primask = value & 1 != 0,
            17 => self.basepri = level,
            // BASEPRI_MAX only ever makes the mask stronger.
            18 if level != 0 && (level < self.basepri || self.basepri == 0) => {
                self.basepri = level;
            }
            // The pseudocode of MSR forbids a zero there too. The text beside it speaks of the one alone (§B1.4.3, and §B5.2.1: "The CPSIE f
            // instruction is equivalent to writing a 0 into FAULTMASK"), and the manual of Armv8-M has the zero in its pseudocode.
            19 if value & 1 == 0 || self.execution_priority() > -1 => {
                self.faultmask = value & 1 != 0;
            }
            20 => {
                self.npriv = value & 1 != 0;
                self.float.active = self.options.float && value & 4 != 0;
                if !self.handler() {
                    self.spsel = value & 2 != 0;
                }
            }
            _ => {}
        }
    }

    /// CPSID (`off` is 1) and CPSIE for PRIMASK and FAULTMASK; without privilege they do nothing (§B5.2.1).
    pub fn mask_interrupts(&mut self, off: u32, primask: u32, faultmask: u32) {
        if !self.privileged() {
            return;
        }
        if faultmask != 0 && (off == 0 || self.execution_priority() > -1) {
            self.faultmask = off != 0;
        }
        if primask != 0 {
            self.primask = off != 0;
        }
    }
}

#[cfg(test)]
mod tests;
