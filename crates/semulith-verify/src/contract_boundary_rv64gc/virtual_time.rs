//! Where `time` comes from: the machine's `mtime`, or the hart's own cycle count.
//! Literal words: `csrr x5, time` (0xc010_22f3), `csrr x6, cycle` (0xc000_2373), `csrr x7, mip` (0x3440_23f3).

use semulith_core::exec_rv64gc::{self, StepRv64gc};
use semulith_core::inputs::Inputs;
use semulith_core::privilege::PrivilegedHart;
use semulith_core::state_rv64gc::{
    ArchitecturalState, CSR_MCYCLE, CSR_MENVCFG, CSR_MINSTRET, CSR_STIMECMP,
};

use crate::fixtures::FlatMemory;

const ENTRY: u64 = 0x1000;
const READS: [u32; 3] = [0xc010_22f3, 0xc000_2373, 0x3440_23f3];

/// What the hart reads of time, cycle and the comparator, over three steps with `time` driven before each. The
/// comparator stands at `threshold`.
fn reads(time: Option<u64>, threshold: u64) -> Result<[u64; 3], String> {
    let mut memory = FlatMemory::with_fetch_align(ENTRY, 64, 2);
    for (i, word) in READS.iter().enumerate() {
        memory.load_image(4 * i, &word.to_le_bytes());
    }
    let mut hart = ArchitecturalState::zeroed_at(ENTRY);
    hart.write_csr(CSR_MENVCFG, 1 << 63);
    hart.write_csr(CSR_STIMECMP, threshold);
    for _ in READS {
        hart.drive(Inputs {
            time,
            ..Inputs::default()
        });
        if exec_rv64gc::step(&mut hart, &mut memory) != StepRv64gc::Executed {
            return Err("a counter read did not execute".into());
        }
    }
    if hart.read_csr(CSR_MCYCLE) != 3 || hart.read_csr(CSR_MINSTRET) != 3 {
        return Err("the hart's own counters did not advance once a step".into());
    }
    Ok([hart.read_x(5), hart.read_x(6), hart.read_x(7)])
}

fn agree(time: Option<u64>, threshold: u64, expected: [u64; 3]) -> Result<(), String> {
    let seen = reads(time, threshold)?;
    if seen == expected {
        Ok(())
    } else {
        Err(format!(
            "time {time:?}, threshold {threshold}: time, cycle and mip read {seen:x?}, not {expected:x?}"
        ))
    }
}

pub(super) fn positive() -> Result<(), String> {
    // Nobody drives time: it is the cycle count, 0 at the first read, and 2 when mip is read.
    agree(None, 2, [0, 1, 0x20])?;
    agree(None, 3, [0, 1, 0])?;
    // A machine drives it: time and the comparator follow, and cycle does not.
    agree(
        Some(0x0123_4567_89ab_cdef),
        u64::MAX,
        [0x0123_4567_89ab_cdef, 1, 0],
    )?;
    agree(Some(100), 100, [100, 1, 0x20])?;
    agree(Some(99), 100, [99, 1, 0])?;
    agree(Some(0), 2, [0, 1, 0])
}

pub(super) fn negative() -> Result<(), String> {
    // A waiting hart's clocks go on, and nothing retires: wfi, then three idle boundaries.
    for time in [None, Some(7)] {
        let mut memory = FlatMemory::with_fetch_align(ENTRY, 64, 2);
        memory.load_image(0, &0x1050_0073_u32.to_le_bytes());
        let mut hart = ArchitecturalState::zeroed_at(ENTRY);
        for step in 1..=4 {
            hart.drive(Inputs {
                time,
                ..Inputs::default()
            });
            if exec_rv64gc::step(&mut hart, &mut memory) != StepRv64gc::Executed
                || !hart.hart_state().is_waiting()
                || hart.read_csr(CSR_MCYCLE) != step
                || hart.read_csr(CSR_MINSTRET) != 1
            {
                return Err(format!(
                    "idle boundary {step} with time {time:?} moved the wrong clock"
                ));
            }
        }
    }
    // An instruction's own write of mcycle replaces that step's tick, and never reaches a driven time:
    // csrw mcycle, x31; then the two reads.
    for (time, expected) in [(None, [500, 501]), (Some(7), [7, 501])] {
        let mut memory = FlatMemory::with_fetch_align(ENTRY, 64, 2);
        for (i, word) in [0xb00f_9073, READS[0], READS[1]].iter().enumerate() {
            memory.load_image(4 * i, &u32::to_le_bytes(*word));
        }
        let mut hart = ArchitecturalState::zeroed_at(ENTRY);
        hart.write_x(31, 500);
        for _ in 0..3 {
            hart.drive(Inputs {
                time,
                ..Inputs::default()
            });
            if exec_rv64gc::step(&mut hart, &mut memory) != StepRv64gc::Executed {
                return Err("a counter write did not execute".into());
            }
        }
        if [hart.read_x(5), hart.read_x(6)] != expected {
            return Err(format!(
                "after a write of mcycle, time {time:?}: read {} and {}",
                hart.read_x(5),
                hart.read_x(6)
            ));
        }
    }
    Ok(())
}
