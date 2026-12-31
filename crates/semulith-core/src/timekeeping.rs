//! The declared virtual-time domain — `P4-SYSTEM.5` decision 1 (authority laboratory;
//! the `.3` TLB-parameter precedent: the rate is DATA, stated in the state document).
//!
//! The laboratory's time advances **one tick per step boundary, retired or halted** —
//! the Zicntr latitude ("the rate at which the cycle counter increments will depend on
//! the implementation and operating environment", §6.1) answered deterministically
//! from initial state and instruction/boundary history. Explicit counter writes
//! replace their own instruction's implicit increment (Zicsr 5.1.1); writing
//! mcycle re-bases the domain. Cold-reset re-execution remains deterministic.
//! The domain is the time
//! supply of a hart whose machine drives none (`OB-GC-ENV-VIRTUAL-TIME-V6`); the domain's
//! storage is `mcycle` ("cycle count might represent a valid implementation of
//! RDTIME", §6.1), and `time` views it read-only. A machine with an `mtime` drives `time`
//! instead ([`crate::inputs`]), and `mcycle` goes on by itself.
//!
//! `minstret` counts GENUINELY: +1 per retired instruction — a step that delivers a
//! trap, decodes reserved (no instruction exists), or halts does not increment (the
//! `.8`-candidate unit discipline). In `rv64gc-lab-v0`, `mcountinhibit` is present and every bit of it reads
//! zero (`D-CSR-SET`; §2.1.1.12, a WARL register), so the counters always count
//! (decision 7). A hart whose bits there can be set says so ([`PrivilegedHart::COUNTERS_STOP`]).

use crate::privilege::PrivilegedHart;

/// `mcycle`'s architectural address (the pinned csrs.csv's) — the domain's storage.
pub const MCYCLE_ADDRESS: u16 = 0xB00;
/// `minstret`'s architectural address — the genuine retirement count.
pub const MINSTRET_ADDRESS: u16 = 0xB02;
/// The upper halves of the two on a 32-bit hart. A write of a half is a write of the counter: it replaces the count of
/// the instruction that writes, whole.
const MCYCLEH_ADDRESS: u16 = 0xB80;
const MINSTRETH_ADDRESS: u16 = 0xB82;
/// `mcountinhibit`: bit 0 stops `mcycle`, bit 2 stops `minstret` (RVP-MACHINE §2.1.1.12).
const MCOUNTINHIBIT_ADDRESS: u16 = 0x320;
/// `mcounteren`'s architectural address (the counter-ACCESS gates).
pub const MCOUNTEREN_ADDRESS: u16 = 0x306;
/// `scounteren`'s architectural address (the U-mode counter-ACCESS gates).
pub const SCOUNTEREN_ADDRESS: u16 = 0x106;

/// Successful explicit counter writes made by the current instruction.
/// This is transient bookkeeping, not an additional architectural state owner.
#[derive(Default)]
pub(crate) struct CounterWrites {
    cycle: bool,
    instret: bool,
}

impl CounterWrites {
    /// Before an instruction: a counter that `mcountinhibit` has stopped keeps its value, as one does that the instruction
    /// writes. The instruction that stops or starts a counter still finds the state from before it.
    #[inline]
    pub(crate) fn before<H: PrivilegedHart>(hart: &H) -> Self {
        let stopped = if H::COUNTERS_STOP {
            crate::privilege::stored(hart, MCOUNTINHIBIT_ADDRESS)
        } else {
            0
        };
        Self {
            cycle: stopped & 1 != 0,
            instret: stopped >> 2 & 1 != 0,
        }
    }

    pub(crate) fn record(&mut self, address: u16) {
        match address {
            MCYCLE_ADDRESS | MCYCLEH_ADDRESS => self.cycle = true,
            MINSTRET_ADDRESS | MINSTRETH_ADDRESS => self.instret = true,
            _ => {}
        }
    }
}

/// Advance the time domain one tick at a step boundary. `retired` is exactly "an
/// instruction completed this step without a delivered trap" — the evaluator's
/// `!frame.trapped` — so a trap-delivering, reserved-decoding or halted step moves
/// time and nothing else. The domain storage wraps naturally (the counter is 64-bit).
pub fn advance<H: PrivilegedHart>(hart: &mut H, retired: bool) {
    let stopped = CounterWrites::before(hart);
    advance_after_instruction(hart, retired, stopped);
}

/// RVI-ZICSR 5.1.1 and RVP-MACHINE 2.1.1.10: an explicit counter write
/// takes precedence over this instruction's implicit update, even if unchanged.
pub(crate) fn advance_after_instruction<H: PrivilegedHart>(
    hart: &mut H,
    retired: bool,
    writes: CounterWrites,
) {
    if !writes.cycle {
        count(hart, 1);
    }
    if retired && !writes.instret {
        let instret = hart
            .csr_index(MINSTRET_ADDRESS)
            .expect("minstret is declared in the state document");
        let n = hart.csr_raw(instret);
        hart.csr_write_raw(instret, n.wrapping_add(1));
    }
}

fn count<H: PrivilegedHart>(hart: &mut H, cycles: u64) {
    let mcycle = hart
        .csr_index(MCYCLE_ADDRESS)
        .expect("the time domain's storage (mcycle) is declared in the state document");
    let now = hart.csr_raw(mcycle);
    hart.csr_write_raw(mcycle, now.wrapping_add(cycles));
}

/// The step before took so many cycles more than the one that it has counted. This is for a machine that knows the times
/// of its processor. A counter that `mcountinhibit` has stopped keeps its value.
pub fn passes<H: PrivilegedHart>(hart: &mut H, cycles: u64) {
    if !CounterWrites::before(hart).cycle {
        count(hart, cycles);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::privilege::{self, PrivilegeMode};
    use crate::state_rv64gc::{ArchitecturalState, CSR_MENVCFG, CSR_STIMECMP};

    fn hart() -> ArchitecturalState {
        ArchitecturalState::zeroed_at(0x8000_0000)
    }

    fn mcycle(h: &ArchitecturalState) -> u64 {
        privilege::csr_state(h, "mcycle")
    }
    fn minstret(h: &ArchitecturalState) -> u64 {
        privilege::csr_state(h, "minstret")
    }

    #[test]
    fn the_domain_advances_one_tick_per_step_boundary() {
        let mut h = hart();
        assert_eq!(mcycle(&h), 0, "cold at reset");
        advance(&mut h, true);
        advance(&mut h, true);
        advance(&mut h, true);
        assert_eq!(mcycle(&h), 3, "one tick per boundary, retired or halted");
    }

    #[test]
    fn a_step_may_take_more_cycles_than_one() {
        let mut h = hart();
        advance(&mut h, true);
        passes(&mut h, 17);
        assert_eq!((mcycle(&h), minstret(&h)), (18, 1));
        // on a hart that can stop its counters, and does after a reset
        use crate::state_hazard3::ArchitecturalState as Hazard3;
        let mut h = Hazard3::zeroed_at(0);
        passes(&mut h, 17);
        assert_eq!(privilege::stored(&h, MCYCLE_ADDRESS), 0);
        h.write_csr(crate::state_hazard3::CSR_MCOUNTINHIBIT, 4);
        passes(&mut h, u64::MAX);
        passes(&mut h, 17);
        assert_eq!(privilege::stored(&h, MCYCLE_ADDRESS), 16);
    }

    #[test]
    fn instret_counts_only_retired_steps() {
        let mut h = hart();
        advance(&mut h, true);
        advance(&mut h, false); // a trap-delivered / reserved / halted step
        advance(&mut h, false);
        assert_eq!(minstret(&h), 1, "a faulting or halted step retires nothing");
        assert_eq!(mcycle(&h), 3, "time moved on every boundary anyway");
    }

    #[test]
    fn cycle_and_time_read_the_one_domain() {
        let mut h = hart();
        advance(&mut h, true);
        advance(&mut h, true);
        assert_eq!(privilege::csr_state(&h, "cycle"), 2, "the read-only shadow");
        assert_eq!(
            privilege::csr_state(&h, "time"),
            2,
            "a valid RDTIME (Zicntr §6.1)"
        );
        // and through the ARCHITECTURAL read path (the permission model, M-mode open)
        assert_eq!(
            privilege::csr_read(&h, 0xC00).unwrap(),
            2,
            "rdcycle's address"
        );
        assert_eq!(
            privilege::csr_read(&h, 0xC01).unwrap(),
            2,
            "rdtime's address"
        );
    }

    #[test]
    fn the_ticking_stip_reflects_time_against_stimecmp() {
        let mut h = hart();
        assert_eq!(privilege::csr_state(&h, "mip") & (1 << 5), 0);
        h.write_csr(CSR_MENVCFG, 1 << 63);
        // Enabling STCE selects the comparator: time 0 >= stimecmp 0.
        assert_eq!(
            privilege::csr_state(&h, "mip") & (1 << 5),
            1 << 5,
            "STIP after explicit comparator enable"
        );
        h.write_csr(CSR_STIMECMP, 3);
        assert_eq!(
            privilege::csr_state(&h, "mip") & (1 << 5),
            0,
            "cleared above time"
        );
        advance(&mut h, true);
        advance(&mut h, true);
        assert_eq!(
            privilege::csr_state(&h, "mip") & (1 << 5),
            0,
            "2 < 3 still clear"
        );
        advance(&mut h, false);
        assert_eq!(
            privilege::csr_state(&h, "mip") & (1 << 5),
            1 << 5,
            "the third tick reaches stimecmp — the timer's arrival is time's, no MMIO"
        );
    }

    #[test]
    fn cold_reset_determinism() {
        let drive = || {
            let mut h = hart();
            for retired in [true, false, true, true, false, true] {
                advance(&mut h, retired);
            }
            (mcycle(&h), minstret(&h), privilege::csr_state(&h, "time"))
        };
        assert_eq!(
            drive(),
            drive(),
            "the domain is a pure function of the step index"
        );
    }

    #[test]
    fn out_of_band_counter_initialization_precedes_the_next_tick() {
        let mut h = hart();
        // Fixture initialization precedes the next boundary. Actual CSR instructions
        // use advance_after_instruction so their writes replace their own tick.
        let idx = h.csr_index(MCYCLE_ADDRESS).unwrap();
        h.write_csr(idx, 41);
        advance(&mut h, true);
        assert_eq!(mcycle(&h), 42);
    }

    #[test]
    fn counter_gating_is_untouched_by_the_tick() {
        // the mcounteren/scounteren gates are on ACCESS, never on counting (§2.1.1.11):
        // gated-off still counts, and a U-mode read under open gates sees the tick
        let mut h = hart();
        h.set_mode(PrivilegeMode::U);
        advance(&mut h, true);
        assert!(
            privilege::csr_read(&h, 0xC00).is_err(),
            "gated off by mcounteren below M"
        );
        assert_eq!(
            mcycle(&h),
            1,
            "the gate is on access — the counter counted anyway"
        );
        let idx = h.csr_index(MCOUNTEREN_ADDRESS).unwrap();
        h.write_csr(idx, 0x7);
        let idx = h.csr_index(SCOUNTEREN_ADDRESS).unwrap();
        h.write_csr(idx, 0x7);
        assert_eq!(
            privilege::csr_read(&h, 0xC00).unwrap(),
            1,
            "gated-open U sees the tick"
        );
    }
}
