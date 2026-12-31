//! What a step remembers of a word changes nothing that the step does.
//!
//! [`Table::new`] uses its index, and with it the memory, for the generated table alone. Over a copy of
//! that table a step goes by the plain rules: the first row that matches, operands by their names, and an
//! expansion evaluated each time.

use super::*;
use crate::definition_rv64gc::INSNS;
use crate::state_rv64gc::ArchitecturalState;

/// Answers with the program's word, and every read with a number made of its address.
struct Around {
    word: u32,
    asked: Vec<Request>,
}

const ENTRY: u64 = 0x1000;

impl Environment for Around {
    fn request(&mut self, request: Request) -> Result<Response, BoundaryError> {
        self.asked.push(request);
        Ok(match request {
            Request::Fetch { .. } => Response::Fetch(self.word),
            Request::FetchParcel { addr } if addr == ENTRY => {
                Response::FetchParcel(self.word as u16)
            }
            Request::FetchParcel { .. } => Response::FetchParcel((self.word >> 16) as u16),
            Request::Load { width, addr } | Request::AtomicLoad { width, addr } => {
                let value = addr.wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(17);
                Response::Load(value & mask64(width.bits()))
            }
            Request::Store { .. } => Response::StoreDone,
            Request::StorePermission { .. } => Response::StorePermitted,
            other => panic!("a hart in machine mode asks for {other:?}"),
        })
    }
}

/// A hart whose registers all differ and are whole addresses, with the floating-point state on or off.
fn hart(fp: bool) -> ArchitecturalState {
    let mut hart = ArchitecturalState::zeroed_at(ENTRY);
    for r in 0..32 {
        hart.write_x(r, 0x8000_0000 + u64::from(r) * 0x1_0008);
        hart.write_f(r, 0xFFFF_FFFF_3F80_0000 + u64::from(r) * 0x1_0001);
    }
    let status = privilege::csr_state(&hart, "mstatus");
    privilege::csr_write(&mut hart, 0x300, status | u64::from(fp) << 13).expect("machine mode");
    privilege::csr_write(&mut hart, 0x305, 0x4000).expect("machine mode");
    hart
}

/// One step: what it says, the hart after it, what it asked for and what it reported.
fn stepped(
    start: &ArchitecturalState,
    word: u32,
    insns: &[InsnDef],
) -> impl PartialEq + std::fmt::Debug {
    let (mut hart, mut events) = (start.clone(), Vec::new());
    let mut around = Around {
        word,
        asked: Vec::new(),
    };
    let outcome = step_observed_over(&mut hart, &mut around, insns, &mut events);
    (outcome, hart, around.asked, events)
}

fn copy() -> Vec<InsnDef> {
    INSNS.iter().map(|insn| InsnDef { ..*insn }).collect()
}

/// The first step with a word fills the memory and the second one uses it.
fn same(word: u32, starts: &[ArchitecturalState], plain: &[InsnDef]) {
    for start in starts {
        let expected = stepped(start, word, plain);
        for time in ["first", "second"] {
            assert!(
                stepped(start, word, INSNS) == expected,
                "{word:#010x}, the {time} time"
            );
        }
    }
}

/// One word in so many. Every word on a normal run; Miri is about a thousand times slower and looks for faults that do not
/// hang on the word, so it takes a sample from all over the range (GitHub ends a job after six hours; `CI-RECOVERY.7`).
pub(super) const ONE_IN: usize = if cfg!(miri) { 97 } else { 1 };

#[test]
fn every_16_bit_word_steps_as_by_the_plain_rules() {
    let (starts, plain) = ([true, false].map(hart), copy());
    for word in (0..=0xFFFF).filter(|word| word & 3 != 3).step_by(ONE_IN) {
        same(word, &starts, &plain);
    }
}

#[test]
fn words_of_every_row_step_as_by_the_plain_rules() {
    let (starts, plain) = ([true, false].map(hart), copy());
    let mut seed = 0x9E37_79B9_7F4A_7C15u64;
    for insn in INSNS.iter().filter(|insn| insn.length == 4) {
        for _ in (0..200).step_by(2 * ONE_IN) {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            // Few registers, so that one is often both read and written.
            let free = seed as u32 & !(0x18 << 7 | 0x18 << 15 | 0x18 << 20);
            for free in [free, seed as u32] {
                same(insn.value | free & !insn.mask, &starts, &plain);
            }
        }
    }
}

/// `Before` has room for four registers.
#[test]
fn no_instruction_writes_more_than_two_registers() {
    let most = INSNS
        .iter()
        .map(|insn| format!("{:?}", insn.effect).matches("Set(").count());
    assert_eq!(most.max(), Some(2));
}

/// The rules' language promises it, and no rule of the generated table depends on it today: whatever an
/// instruction has written, it reads its registers as they were before it.
#[test]
fn an_instruction_reads_what_its_registers_held_before_it() {
    const RD: &Sem = &Sem::Reg("rd");
    const RS1: &Sem = &Sem::Reg("rs1");
    const FRD: &Sem = &Sem::FReg("rd");
    const FRS1: &Sem = &Sem::FReg("rs1");
    let swap = InsnDef {
        name: "swap",
        mask: 0x7F,
        value: 0x0B,
        operands: &["rd", "rs1"],
        effect: &Sem::Seq(&[
            &Sem::Set(RD, RS1),
            &Sem::Set(RS1, RD),
            &Sem::Set(FRD, FRS1),
            &Sem::Set(FRS1, FRD),
            &Sem::Set(RD, &Sem::Add(RD, RS1)),
        ]),
        expansion: None,
        length: 4,
        ..INSNS[0]
    };
    let (word, start) = (swap.value | 5 << 7 | 6 << 15, hart(true));
    let mut hart = start.clone();
    let mut around = Around {
        word,
        asked: Vec::new(),
    };
    assert_eq!(
        step_over(&mut hart, &mut around, &[swap]),
        StepRv64gc::Executed
    );
    let (x, f) = (|r| start.read_x(r), |r| start.read_f(r));
    assert_eq!([hart.read_x(5), hart.read_x(6)], [x(5) + x(6), x(5)]);
    assert_eq!([hart.read_f(5), hart.read_f(6)], [f(6), f(5)]);
}
