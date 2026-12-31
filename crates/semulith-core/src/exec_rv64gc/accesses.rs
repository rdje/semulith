//! What becomes of a load or a store that the memory refuses, or answers wrongly, or that protection forbids for one byte; and
//! that a definition cannot read a register whose value a list has replaced.

use super::*;
use crate::definition_rv64gc::INSNS;
use crate::env::{ContractViolation, Failure};
use crate::state_e31;
use crate::state_rv64gc::ArchitecturalState;

const ENTRY: u64 = 0x1000;
const DATA: u64 = 0x8000_0000;
/// The instructions with x5 for the data and x6 for the address, and no distance.
const LB: u32 = 0x0003_0283;
const LW: u32 = 0x0003_2283;
const LD: u32 = 0x0003_3283;
const SB: u32 = 0x0053_0023;
const SW: u32 = 0x0053_2023;
const SD: u32 = 0x0053_3023;

/// Gives the one instruction, and to every other request the one answer.
struct Answers {
    word: u32,
    answer: Result<Response, BoundaryError>,
    asked: Vec<Request>,
}

impl Environment for Answers {
    fn request(&mut self, request: Request) -> Result<Response, BoundaryError> {
        match request {
            Request::Fetch { .. } => Ok(Response::Fetch(self.word)),
            Request::FetchParcel { addr: ENTRY } => Ok(Response::FetchParcel(self.word as u16)),
            Request::FetchParcel { .. } => Ok(Response::FetchParcel((self.word >> 16) as u16)),
            other => {
                self.asked.push(other);
                self.answer
            }
        }
    }
}

/// A hart in machine mode with an address in x6.
fn hart(address: u64) -> ArchitecturalState {
    let mut hart = ArchitecturalState::zeroed_at(ENTRY);
    privilege::csr_write(&mut hart, 0x305, 0x4000).expect("machine mode");
    hart.write_x(5, 0x77);
    hart.write_x(6, address);
    hart
}

/// One step: how it ends, the hart after it, and what it asked for beside the instruction.
fn stepped<H: Hart>(
    mut hart: H,
    word: u32,
    answer: Result<Response, BoundaryError>,
) -> (StepRv64gc, H, Vec<Request>) {
    let asked = Vec::new();
    let mut memory = Answers {
        word,
        answer,
        asked,
    };
    let outcome = step(&mut hart, &mut memory);
    (outcome, hart, memory.asked)
}

/// (mcause, mtval) of a step that has to end in the handler, with x5 as it was.
fn trapped<H: Hart>(outcome: &StepRv64gc, hart: &H) -> (u64, u64) {
    assert_eq!((outcome, hart.pc()), (&StepRv64gc::Executed, 0x4000));
    assert_eq!(hart.read_x(5), 0x77);
    let register = |at| privilege::csr_read(hart, at).expect("machine mode");
    (register(0x342), register(0x343))
}

#[test]
fn a_refused_access_is_the_trap_of_its_kind() {
    for (word, failure, cause) in [
        (LW, Failure::AccessFault, 5),
        (LW, Failure::Misaligned, 4),
        (SW, Failure::AccessFault, 7),
        (SW, Failure::Misaligned, 6),
    ] {
        let (outcome, hart, asked) = stepped(hart(DATA), word, Err(failure.into()));
        assert_eq!(trapped(&outcome, &hart), (cause, DATA), "{failure:?}");
        assert_eq!(asked.len(), 1);
    }
}

#[test]
fn an_answer_of_another_kind_ends_the_run() {
    for (word, answer) in [(LD, Response::StoreDone), (SD, Response::Load(0))] {
        let (outcome, hart, asked) = stepped(hart(DATA), word, Ok(answer));
        let violation = ContractViolation::WrongResponseKind {
            request: asked[0],
            response: answer,
        };
        assert_eq!(
            outcome,
            StepRv64gc::Failed(ModelError::ContractViolation(violation))
        );
        assert_eq!(hart.read_x(5), 0x77);
    }
}

#[test]
fn a_wrong_answer_while_the_address_is_translated_ends_the_run_too() {
    for word in [LD, SD] {
        let mut hart = hart(DATA);
        // Machine mode reads and writes as supervisor mode does, whose addresses Sv39 translates.
        privilege::csr_write(&mut hart, 0x180, 8 << 60).expect("machine mode");
        privilege::csr_write(&mut hart, 0x300, 1 << 17 | 1 << 11).expect("machine mode");
        // The first entry of the table for this address: one of eight bytes for each GiB.
        let request = Request::WalkAccess {
            addr: (DATA >> 30) * 8,
        };
        let (outcome, _, asked) = stepped(hart, word, Ok(Response::StoreDone));
        assert_eq!(asked, [request]);
        let violation = ContractViolation::WrongResponseKind {
            request,
            response: Response::StoreDone,
        };
        assert_eq!(
            outcome,
            StepRv64gc::Failed(ModelError::ContractViolation(violation))
        );
    }
}

#[test]
fn protection_judges_a_single_byte() {
    for (word, cause, answer) in [(LB, 5, Response::Load(0x11)), (SB, 7, Response::StoreDone)] {
        for byte in 0..6 {
            // The four bytes at DATA are locked, and give no right at all.
            let mut hart = state_e31::ArchitecturalState::zeroed_at(ENTRY);
            privilege::csr_write(&mut hart, 0x305, 0x4000).expect("machine mode");
            hart.write_x(5, 0x77);
            hart.write_x(6, DATA + byte);
            privilege::csr_write(&mut hart, 0x3B0, DATA >> 2).expect("machine mode");
            privilege::csr_write(&mut hart, 0x3A0, 1 << 7 | 2 << 3).expect("machine mode");
            let (outcome, hart, asked) = stepped(hart, word, Ok(answer));
            if byte < 4 {
                assert_eq!(trapped(&outcome, &hart), (cause, DATA + byte));
            } else {
                assert_eq!((outcome, hart.pc()), (StepRv64gc::Executed, ENTRY + 4));
            }
            assert_eq!(asked.len(), usize::from(byte >= 4));
        }
    }
}

/// x5 comes from a list of one register.
const LIST: Sem = Sem::LoadRegisters(&Sem::Lit(32), &Sem::Lit(1 << 5), &Sem::Lit(DATA + 4));
/// Then x6 is a copy of the register for the address, or of the one for the data.
static COPIES_THE_ADDRESS: Sem = Sem::Seq(&[&LIST, &Sem::Set(&Sem::Reg("rs1"), &Sem::Reg("rs1"))]);
static COPIES_THE_DATA: Sem = Sem::Seq(&[&LIST, &Sem::Set(&Sem::Reg("rs1"), &Sem::Reg("rd"))]);

/// `LW` with another effect.
fn load_word_as(effect: &'static Sem) -> InsnDef {
    let row = INSNS
        .iter()
        .find(|insn| insn.name == "lw")
        .expect("a row for lw");
    InsnDef { effect, ..*row }
}

fn copied(effect: &'static Sem) -> ArchitecturalState {
    let mut hart = hart(DATA);
    let mut memory = Answers {
        word: LW,
        answer: Ok(Response::Load(0x1234)),
        asked: Vec::new(),
    };
    let table = [load_word_as(effect)];
    assert_eq!(
        step_over(&mut hart, &mut memory, &table),
        StepRv64gc::Executed
    );
    hart
}

#[test]
fn a_register_that_no_list_has_loaded_can_be_read_behind_the_list() {
    let hart = copied(&COPIES_THE_ADDRESS);
    assert_eq!((hart.read_x(5), hart.read_x(6)), (0x1234, DATA));
}

#[test]
#[should_panic(expected = "(reg rd) reads a register that a list has loaded")]
fn a_register_that_a_list_has_loaded_cannot() {
    copied(&COPIES_THE_DATA);
}
