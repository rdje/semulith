//! What the machine around the hart drives: its interrupt lines and its time.
//!
//! RVP-MACHINE §2.1.1.9 gives three pending bits to the platform. MSIP and MTIP follow memory-mapped
//! registers, and MEIP an interrupt controller; no CSR write reaches them. SEIP joins two sources:
//! a bit that software writes, and the controller's signal. `time` is a shadow of the memory-mapped
//! `mtime` (§2.1.1.10).
//!
//! A machine drives these between two steps, never within one. A hart that nobody drives sees every
//! line low, and its `time` is its own cycle count: the laboratory's virtual time.

/// The lines and the time a machine drives.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Inputs {
    /// The machine software interrupt's level: `mip.MSIP`.
    pub machine_software: bool,
    /// The machine timer interrupt's level: `mip.MTIP`.
    pub machine_timer: bool,
    /// The machine external interrupt's level: `mip.MEIP`.
    pub machine_external: bool,
    /// The levels of the lines of an interrupt controller that is a part of the hart, line 0 in the lowest bit
    /// ([`crate::xh3irq`]). Such a hart makes `mip.MEIP` from them, and `machine_external` is not read.
    pub external_lines: u64,
    /// The interrupt controller's signal to supervisor mode, one of the two sources of `mip.SEIP`.
    pub supervisor_external: bool,
    /// `mtime`. Without one, `time` is the hart's own cycle count.
    pub time: Option<u64>,
}

#[cfg(test)]
mod tests;
