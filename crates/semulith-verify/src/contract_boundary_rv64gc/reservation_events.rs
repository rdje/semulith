//! What a device's write to memory means for the hart, over real LR and SC instructions.
//!
//! The device writes between two steps and the machine reports the address and the length. What
//! has to follow is worked out here byte by byte; the reservation's own rule is never asked.

use semulith_core::env::{
    AccessWidth, BoundaryError, ContractViolation, Environment, Request, Response,
};
use semulith_core::exec_rv64gc::{self, StepRv64gc};
use semulith_core::outcome::ModelError;
use semulith_core::privilege::PrivilegedHart;
use semulith_core::state_rv64gc::{ArchitecturalState, CSR_MCAUSE};

use crate::fixtures::FlatMemory;

const ENTRY: u64 = 0x1000;
const DATA: u64 = 0x1800;
const OLD: u64 = 0x1122_3344_5566_7788;
const NEW: u64 = 0x0102_0304_0506_0708;

/// A write of the device: where it begins, and how many bytes.
type Write = (u64, u64);

/// Main memory that notes which of its two answers the SC asked for.
struct Memory {
    ram: FlatMemory,
    asked: Option<Request>,
    due: Option<Request>,
}

impl Environment for Memory {
    fn request(&mut self, request: Request) -> Result<Response, BoundaryError> {
        if matches!(
            request,
            Request::Store { .. } | Request::StorePermission { .. }
        ) {
            self.asked = Some(request);
            if let Some(due) = self.due.filter(|due| *due != request) {
                return Err(ContractViolation::ResponseMismatch {
                    scripted: due,
                    arrived: request,
                }
                .into());
            }
        }
        self.ram.request(request)
    }
}

/// LR x6,(x5) has completed and SC x10,x11,(x5) comes next; both of `n` bytes.
fn after_lr(n: u64) -> Result<(ArchitecturalState, Memory), String> {
    let doubleword = u32::from(n == 8) << 12;
    let mut ram = FlatMemory::with_fetch_align(ENTRY, 0x1000, 2);
    ram.load_image(0, &(0x1002_a32f | doubleword).to_le_bytes());
    ram.load_image(4, &(0x18b2_a52f | doubleword).to_le_bytes());
    ram.load_image((DATA - ENTRY) as usize, &OLD.to_le_bytes());
    let mut memory = Memory {
        ram,
        asked: None,
        due: None,
    };
    let mut hart = ArchitecturalState::zeroed_at(ENTRY);
    hart.write_x(5, DATA);
    hart.write_x(10, 0x55);
    hart.write_x(11, NEW);
    if exec_rv64gc::step(&mut hart, &mut memory) != StepRv64gc::Executed
        || hart.reservation().snapshot() != (DATA, n as u8, true)
    {
        return Err(format!("LR of {n} bytes makes no reservation"));
    }
    Ok((hart, memory))
}

/// The device puts 0xEE into every byte of its write that main memory holds.
fn device_writes(memory: &mut Memory, (from, length): Write) {
    for address in from.max(DATA)..from.saturating_add(length).min(0x2000) {
        memory.ram.load_image((address - ENTRY) as usize, &[0xEE]);
    }
}

fn touches(n: u64, writes: &[Write]) -> bool {
    (DATA..DATA + n).any(|byte| {
        writes
            .iter()
            .any(|&(from, length)| byte >= from && byte - from < length)
    })
}

/// The SC after these writes, each of them made and reported.
fn pair(n: u64, writes: &[Write]) -> Result<(), String> {
    let (mut hart, mut memory) = after_lr(n)?;
    let before = hart.clone();
    let mut wanted = before.clone();
    if touches(n, writes) {
        wanted.reservation().clear();
    }
    for &write in writes {
        device_writes(&mut memory, write);
        hart.memory_written(write.0, write.1);
    }
    if hart != wanted {
        return Err(format!(
            "{writes:x?} over {n} bytes: the report changes more, or less, than it may"
        ));
    }
    let mut bytes = memory.ram.bytes().to_vec();
    let width = if n == 8 {
        AccessWidth::D
    } else {
        AccessWidth::W
    };
    let fails = touches(n, writes);
    let asked = if fails {
        Request::StorePermission { width, addr: DATA }
    } else {
        let at = (DATA - ENTRY) as usize;
        bytes[at..at + n as usize].copy_from_slice(&NEW.to_le_bytes()[..n as usize]);
        Request::Store {
            width,
            addr: DATA,
            data: if n == 8 { NEW } else { NEW & 0xFFFF_FFFF },
        }
    };
    if exec_rv64gc::step(&mut hart, &mut memory) != StepRv64gc::Executed
        || hart.read_x(10) != u64::from(fails)
        || memory.asked != Some(asked)
        || memory.ram.bytes() != bytes
        || hart.reservation().snapshot() != (DATA, n as u8, false)
        || hart.read_csr(CSR_MCAUSE) != 0
    {
        return Err(format!(
            "{writes:x?} over {n} bytes: SC gives {}, wanted {}",
            hart.read_x(10),
            u64::from(fails)
        ));
    }
    Ok(())
}

pub(super) fn positive() -> Result<(), String> {
    for n in [4, 8] {
        for length in [0, 1, 2, 3, 4, 7, 8, 9, 16, 512] {
            for from in DATA - length - 2..DATA + n + 2 {
                pair(n, &[(from, length)])?;
            }
        }
        pair(n, &[])?;
        // The two ends of the address space, and all of it at once.
        pair(
            n,
            &[(0, DATA), (u64::MAX, 1), (DATA + n, u64::MAX - DATA - n)],
        )?;
        pair(n, &[(0, u64::MAX)])?;
        // A write that hits is not undone by one that misses.
        pair(n, &[(DATA + 1, 1), (DATA + 16, 4)])?;
        pair(n, &[(DATA + 16, 4), (DATA + 1, 1)])?;
    }
    // A hart that holds no reservation is not touched by a report.
    let mut hart = ArchitecturalState::zeroed_at(ENTRY);
    hart.memory_written(0, u64::MAX);
    if hart != ArchitecturalState::zeroed_at(ENTRY) {
        return Err("a report changes a hart that holds no reservation".into());
    }
    Ok(())
}

/// A machine whose report is not what its device wrote. The hart cannot know; the auditor, which
/// saw the device, finds the SC with the wrong answer.
fn misreported(written: Write, reported: Option<Write>, audit: bool) -> Result<(), String> {
    let (mut hart, mut memory) = after_lr(8)?;
    let store = Request::Store {
        width: AccessWidth::D,
        addr: DATA,
        data: NEW,
    };
    let permission = Request::StorePermission {
        width: AccessWidth::D,
        addr: DATA,
    };
    let (due, arrived) = if touches(8, &[written]) {
        (permission, store)
    } else {
        (store, permission)
    };
    device_writes(&mut memory, written);
    if let Some((from, length)) = reported {
        hart.memory_written(from, length);
    }
    memory.due = audit.then_some(due);
    let outcome = exec_rv64gc::step(&mut hart, &mut memory);
    let violation = ContractViolation::ResponseMismatch {
        scripted: due,
        arrived,
    };
    if outcome != StepRv64gc::Failed(ModelError::ContractViolation(violation))
        || hart.pc() != ENTRY + 4
        || hart.read_x(10) != 0x55
        || hart.read_csr(CSR_MCAUSE) != 0
    {
        return Err(format!(
            "{written:x?} reported as {reported:x?} escaped: {outcome:?}"
        ));
    }
    Ok(())
}

/// Nothing is said; the report names the first byte of a sector only; a write is reported that
/// was never made; and one is reported beside the place where it was made.
const MISREPORTS: [(Write, Option<Write>); 4] = [
    ((DATA, 8), None),
    ((DATA - 256, 512), Some((DATA - 256, 1))),
    ((DATA, 0), Some((DATA, 8))),
    ((DATA + 8, 8), Some((DATA, 8))),
];

pub(super) fn negative() -> Result<(), String> {
    for (written, reported) in MISREPORTS {
        misreported(written, reported, true)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn without_the_auditor_a_wrong_report_goes_unseen() {
        for (written, reported) in super::MISREPORTS {
            let error = super::misreported(written, reported, false)
                .expect_err("only the auditor saw the device");
            assert!(error.contains("Executed"), "{error}");
        }
    }

    #[test]
    fn a_right_report_leaves_the_auditor_nothing_to_find() {
        for (written, _) in super::MISREPORTS {
            let error = super::misreported(written, Some(written), true)
                .expect_err("nothing is wrong, so nothing is refused");
            assert!(error.contains("Executed"), "{error}");
        }
    }
}
