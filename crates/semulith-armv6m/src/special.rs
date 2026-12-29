//! The special registers that MRS and MSR reach (Armv6-M, table B4-1), and who may do so (§B4.2.2, §B4.2.3).

use crate::processor::Processor;

/// Whether `SYSm` names a register. The manual gives no meaning to an instruction with another number.
#[must_use]
pub fn exists(sysm: u32) -> bool {
    matches!(sysm, 0..=3 | 5..=9 | 16 | 20)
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
            8 if self.privileged() => self.sp[0],
            9 if self.privileged() => self.sp[1],
            16 if self.privileged() => u32::from(self.primask),
            20 => u32::from(self.spsel) << 1 | u32::from(self.npriv),
            _ => 0,
        }
    }

    /// What MSR writes. The number of the exception and the Thumb bit cannot be written; a program without privilege writes only the
    /// flags; which stack is in use is chosen in Thread mode only (§B1.4.4).
    pub fn set_special(&mut self, sysm: u32, value: u32) {
        match sysm {
            0..=3 => self.set_apsr(value),
            8 if self.privileged() => self.sp[0] = value & !3,
            9 if self.privileged() => self.sp[1] = value & !3,
            16 if self.privileged() => self.primask = value & 1 != 0,
            20 if self.privileged() => {
                self.npriv = self.options.unprivileged && value & 1 != 0;
                if !self.handler() {
                    self.spsel = value & 2 != 0;
                }
            }
            _ => {}
        }
    }

    /// CPSID (`true`) and CPSIE; without privilege they do nothing (§B4.2.1).
    pub fn mask_interrupts(&mut self, im: u32) {
        if self.privileged() {
            self.primask = im != 0;
        }
    }
}

#[cfg(test)]
mod tests;
