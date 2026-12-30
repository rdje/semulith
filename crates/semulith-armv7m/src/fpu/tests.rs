//! Who may use the floating-point unit, when a program gets a context, and how the registers of an interrupted one are saved.

use crate::exceptions::{BUS_FAULT, HARD_FAULT, MEM_MANAGE, SYS_TICK, USAGE_FAULT};
use crate::processor::{Fault, Stop};
use crate::testing::{handler, Machine, M4, RAM, TOP};
use crate::{Options, Step};

const M4F: Options = Options {
    interrupts: 40,
    priority_bits: 4,
    ..Options::CORTEX_M4F
};

const CPACR: u32 = 0xE000_ED88;
const FPCCR: u32 = 0xE000_EF34;
const FPCAR: u32 = 0xE000_EF38;
const FPDSCR: u32 = 0xE000_EF3C;
const SHCSR: u32 = 0xE000_ED24;
const CFSR: u32 = 0xE000_ED28;
const HFSR: u32 = 0xE000_ED2C;
const SHPR1: u32 = 0xE000_ED18;
const SHPR3: u32 = 0xE000_ED20;
const CCR: u32 = 0xE000_ED14;
const ICSR: u32 = 0xE000_ED04;
const MPU: u32 = 0xE000_ED94;
const ALL_FAULTS: u32 = 7 << 16;

const NOP: u16 = 0xBF00;
const BX_LR: u16 = 0x4770;
const UDF: u16 = 0xDE00;
/// VADD.F32 s0, s1, s2; VMOV s3, r0; VMRS r0, FPSCR; VDIV.F32 s0, s1, s2; VLDR s4, [r1]
const ADD: [u16; 2] = [0xEE30, 0x0A81];
const FROM_R0: [u16; 2] = [0xEE01, 0x0A90];
const READ_STATUS: [u16; 2] = [0xEEF1, 0x0A10];
const DIVIDE: [u16; 2] = [0xEE80, 0x0A81];
const LOAD: [u16; 2] = [0xED91, 0x2A00];
const ONE: u32 = 0x3F80_0000;
const THREE: u32 = 0x4040_0000;

/// A machine whose programs may all use the unit. S0 to S31 hold 100 to 131, but S1 and S2 the numbers 1 and 3.
fn machine(code: &[u16]) -> Machine {
    let mut m = Machine::new(M4F, code);
    m.write(CPACR, 0xF << 20);
    for n in 0..32 {
        m.cpu.set_s(n, 100 + n as u32);
    }
    m.cpu.set_s(1, ONE);
    m.cpu.set_s(2, THREE);
    m.memory.accesses.clear();
    m
}

/// Two instructions, and the program of an exception.
fn with_handler(code: &[u16], number: u8, program: &[u16]) -> Machine {
    let mut m = machine(code);
    m.memory.put(handler(number.into()), program);
    m
}

fn pend(m: &mut Machine) {
    m.write(ICSR, 1 << 26);
}

#[test]
fn without_the_unit_nothing_of_it_is_there() {
    let mut m = Machine::new(M4, &[ADD[0], ADD[1]]);
    for register in [CPACR, FPCCR, FPCAR, FPDSCR, 0xE000_EF40, 0xE000_EF44] {
        m.write(register, u32::MAX);
        assert_eq!(m.read(register), 0, "{register:#x}");
    }
    m.write(SHCSR, ALL_FAULTS);
    assert_eq!(m.step(), Step::Exception(USAGE_FAULT));
    assert_eq!(m.read(CFSR), 1 << 19);
    m.cpu.set_special(20, 0, 4);
    assert_eq!(m.cpu.special(20), 0);
    assert!(!m.cpu.waits_to_save());
}

#[test]
fn the_registers_of_the_unit_have_their_bits() {
    let mut m = machine(&[]);
    // At a reset nobody may use the unit, and both ways to save registers are on.
    let mut fresh = Machine::new(M4F, &[]);
    assert_eq!(
        [CPACR, FPCCR, FPCAR, FPDSCR].map(|r| fresh.read(r)),
        [0, 3 << 30, 0, 0]
    );
    assert_eq!(
        [0xE000_EF40, 0xE000_EF44].map(|r| fresh.read(r)),
        [0x1011_0021, 0x1100_0011]
    );
    assert_eq!([fresh.cpu.fpscr(), fresh.cpu.s(0), fresh.cpu.s(31)], [0; 3]);
    let kept = [
        (CPACR, 0x00F0_0000),
        (FPCCR, 0xC000_017B),
        (FPCAR, 0xFFFF_FFF8),
        (FPDSCR, 0x07C0_0000),
        (0xE000_EF40, 0x1011_0021),
        (0xE000_EF44, 0x1100_0011),
    ];
    for (register, bits) in kept {
        for value in [u32::MAX, 0, 0xA5A5_A5A5, 0x5A5A_5A5A] {
            m.write(register, value);
            let is_fixed = register >= 0xE000_EF40;
            assert_eq!(
                m.read(register),
                if is_fixed { bits } else { value & bits },
                "{register:#x}"
            );
        }
    }
    // Between these and at DEMCR nothing is set.
    assert_eq!(
        [0xE000_ED8C, 0xE000_EF30, 0xE000_EDFC].map(|r| fresh.read(r)),
        [0; 3]
    );
    // DISOOFP and DISFPCA are there only with the unit.
    m.write(0xE000_E008, u32::MAX);
    assert_eq!(m.read(0xE000_E008), 0x307);
    m.cpu.set_fpscr(u32::MAX);
    assert_eq!(m.cpu.fpscr(), 0xF7C0_009F);
}

#[test]
fn nobody_programs_with_privilege_or_all_may_use_it() {
    for (access, with, without) in [
        (0b0000, false, false),
        (0b0101, true, false),
        (0b1111, true, true),
    ] {
        for (privileged, may) in [(true, with), (false, without)] {
            let mut m = machine(&ADD);
            m.write(CPACR, access << 20);
            assert_eq!(m.cpu.float_access(), access & 3);
            m.cpu.set_special(20, 0, u32::from(!privileged));
            let step = m.step();
            assert_eq!(step == Step::Instruction, may, "{access:b} {privileged}");
            assert_eq!(m.cpu.uses_float(), may);
            assert_eq!(m.read(CFSR), u32::from(!may) << 19);
        }
    }
    // The fields must be the same, and one value is reserved.
    for access in [0b1010, 0b0001, 0b1100, 0b0111] {
        let mut m = machine(&ADD);
        m.write(CPACR, access << 20);
        m.step();
        assert_eq!([m.cpu.unpredictable(), m.read(CFSR).into()], [1, 1 << 16]);
    }
    // An encoding that the unit does not know is undefined only for one who may use it, and other coprocessors are never there.
    for (code, access, status) in [
        ([0xEE30, 0x0B81], 0xF, 1 << 16),
        ([0xEE30, 0x0B81], 0, 1 << 19),
        ([0xFE30, 0x0A81], 0xF, 1 << 16),
        ([0xEE30, 0x0981], 0xF, 1 << 19),
        ([0xEE30, 0x0C81], 0xF, 1 << 19),
        // These ask for no coprocessor (table A5-30).
        ([0xEFC4, 0x0A81], 0, 1 << 16),
        ([0xEC01, 0x0A81], 0, 1 << 16),
    ] {
        let mut m = machine(&code);
        m.write(CPACR, access << 20);
        m.step();
        assert_eq!(m.read(CFSR), status, "{code:x?}");
    }
}

#[test]
fn a_program_gets_a_context_with_its_first_instruction() {
    let mut m = machine(&[
        READ_STATUS[0],
        READ_STATUS[1],
        READ_STATUS[0],
        READ_STATUS[1],
    ]);
    m.write(FPDSCR, 0x0340_0000);
    m.cpu.set_fpscr(0xF4C0_009F);
    assert_eq!(m.cpu.special(20), 0);
    m.step();
    assert_eq!([m.cpu.r(0), m.cpu.special(20)], [0xF340_009F, 4]);
    // The second one does not, and none does if FPCCR.ASPEN is off.
    m.cpu.set_fpscr(0x0400_0000);
    m.step();
    assert_eq!(m.cpu.r(0), 0x0400_0000);
    let mut m = machine(&READ_STATUS);
    m.write(FPCCR, 1 << 30);
    m.write(FPDSCR, 0x0340_0000);
    m.step();
    assert_eq!([m.cpu.r(0), m.cpu.special(20)], [0, 0]);
    // MSR writes the mark, also in an exception's program, but not without privilege.
    let mut other = machine(&[]);
    other.cpu.set_special(20, 0, 3);
    assert_eq!(
        [other.cpu.special(20), u32::from(other.cpu.uses_float())],
        [3, 0]
    );
    m.cpu.set_special(20, 0, 5);
    assert_eq!(m.cpu.special(20), 5);
    m.cpu.set_special(20, 0, 0);
    assert_eq!(m.cpu.special(20), 5);
}

#[test]
fn an_exception_leaves_room_and_the_registers_wait() {
    let mut m = with_handler(
        &[ADD[0], ADD[1], NOP],
        SYS_TICK,
        &[NOP, FROM_R0[0], FROM_R0[1], BX_LR],
    );
    m.run(1);
    let status = m.cpu.fpscr() | 0x0040_0000;
    m.cpu.set_fpscr(status);
    pend(&mut m);
    m.memory.accesses.clear();
    assert_eq!(m.step(), Step::Exception(SYS_TICK));
    // The frame has 0x68 bytes, eight words are written, and FPCAR says where the others belong.
    let frame = TOP - 0x68;
    assert_eq!([m.cpu.r(13), m.cpu.r(14)], [frame, 0xFFFF_FFE9]);
    assert_eq!([m.cpu.cost(), m.cpu.special(20)], [12, 0]);
    assert_eq!(m.memory.accesses.len(), 9);
    assert_eq!([m.read(FPCAR), m.read(FPCCR)], [frame + 0x20, 0xC000_0019]);
    assert!(m.cpu.waits_to_save());
    // The NOP does nothing about them, and the first instruction for the unit writes them.
    m.step();
    assert!(m.cpu.waits_to_save());
    m.memory.accesses.clear();
    assert_eq!(m.step(), Step::Instruction);
    assert_eq!([m.cpu.cost(), m.memory.accesses.len() as u32], [18, 17]);
    let sum = m.memory.word(frame + 0x20);
    assert_eq!(sum, 0x4080_0000);
    assert_eq!(m.memory.word(frame + 0x20 + 12), 103);
    assert_eq!(
        [m.memory.word(frame + 0x5C), m.memory.word(frame + 0x60)],
        [115, status]
    );
    assert_eq!([m.cpu.s(3), m.cpu.special(20)], [m.cpu.r(0), 4]);
    assert_eq!([m.read(FPCCR) & 1, m.cpu.fpscr() & 0x0040_0000], [0, 0]);
    // The return brings them back.
    m.cpu.set_s(0, 7);
    m.cpu.set_s(16, 9);
    m.memory.accesses.clear();
    m.step();
    assert_eq!(
        [m.cpu.s(0), m.cpu.s(3), m.cpu.s(15), m.cpu.s(16)],
        [sum, 103, 115, 9]
    );
    assert_eq!(
        [m.cpu.r(13), m.cpu.special(20), m.cpu.fpscr()],
        [TOP, 4, status]
    );
    assert_eq!(
        [m.cpu.cost(), m.memory.accesses.len() as u32],
        [2 + 10 + 17, 25]
    );
}

#[test]
fn registers_that_nobody_needed_stay_where_they_are() {
    let mut m = with_handler(&[ADD[0], ADD[1], NOP], SYS_TICK, &[BX_LR]);
    m.step();
    pend(&mut m);
    m.step();
    m.memory.accesses.clear();
    m.step();
    assert_eq!([m.memory.accesses.len() as u32, m.cpu.cost()], [8, 12]);
    assert_eq!(
        [m.cpu.r(13), m.cpu.special(20), m.cpu.s(0)],
        [TOP, 4, 0x4080_0000]
    );
    assert!(!m.cpu.waits_to_save());
}

#[test]
fn without_the_lazy_way_they_are_saved_at_once() {
    let mut m = with_handler(&[ADD[0], ADD[1], NOP], SYS_TICK, &[BX_LR]);
    m.write(FPCCR, 1 << 31);
    m.step();
    pend(&mut m);
    m.memory.accesses.clear();
    m.step();
    assert_eq!(
        [m.cpu.r(13), m.cpu.r(14), m.cpu.cost()],
        [TOP - 0x68, 0xFFFF_FFE9, 29]
    );
    assert_eq!(m.memory.accesses.len(), 26);
    assert_eq!([m.read(FPCCR), m.read(FPCAR)], [1 << 31, 0]);
    assert_eq!(
        [m.memory.word(TOP - 0x48), m.memory.word(TOP - 0x0C)],
        [0x4080_0000, 115]
    );
    m.cpu.set_s(15, 1);
    m.step();
    assert_eq!([m.cpu.s(15), m.cpu.cost()], [115, 29]);
    // If the program has not used the unit, nothing of this happens.
    let mut m = with_handler(&[NOP, NOP], SYS_TICK, &[BX_LR]);
    m.write(FPCCR, 1 << 31);
    m.step();
    pend(&mut m);
    m.step();
    assert_eq!(
        [m.cpu.r(13), m.cpu.r(14), m.cpu.cost()],
        [TOP - 0x20, 0xFFFF_FFF9, 12]
    );
}

#[test]
fn a_frame_with_these_registers_always_begins_at_a_multiple_of_8() {
    for (ccr, float, before, frame) in [
        (0x200, true, TOP - 4, TOP - 0x70),
        (0, true, TOP - 4, TOP - 0x70),
        (0, false, TOP - 4, TOP - 0x24),
        (0x200, false, TOP - 4, TOP - 0x28),
        (0, true, TOP, TOP - 0x68),
    ] {
        let mut m = with_handler(&[NOP, NOP], SYS_TICK, &[BX_LR]);
        m.write(CCR, ccr);
        m.cpu.set_special(20, 0, u32::from(float) << 2);
        m.cpu.set_r(13, before);
        pend(&mut m);
        m.step();
        assert_eq!(m.cpu.r(13), frame, "{ccr:x} {float}");
        m.step();
        assert_eq!(
            [m.cpu.r(13), m.cpu.special(20)],
            [before, u32::from(float) << 2]
        );
    }
}

/// The first instruction for the unit in the program of SysTick, whose interrupted program has used it. `ready` prepares the machine before,
/// `later` after the frame was made.
fn first_use(ready: impl Fn(&mut Machine), later: impl Fn(&mut Machine)) -> (Machine, Step) {
    let mut m = with_handler(
        &[ADD[0], ADD[1], NOP],
        SYS_TICK,
        &[FROM_R0[0], FROM_R0[1], BX_LR],
    );
    m.write(SHPR3, 0x40 << 24);
    ready(&mut m);
    m.step();
    pend(&mut m);
    assert_eq!(m.step(), Step::Exception(SYS_TICK));
    later(&mut m);
    m.memory.accesses.clear();
    let step = m.step();
    (m, step)
}

/// The middle of the place for the registers does not answer.
fn break_a_word(m: &mut Machine) {
    m.memory.broken = Some(TOP - 0x30);
}

/// Region 0 is all data, which only programs with privilege may read, and nobody may write; region 7 is the code.
fn forbid_writes(m: &mut Machine) {
    for (region, base, attributes) in [
        (0, RAM, 5 << 24 | 27 << 1 | 1),
        (7, 0, 6 << 24 | 27 << 1 | 1),
    ] {
        m.write(MPU + 4, region);
        m.write(MPU + 8, base);
        m.write(MPU + 12, attributes);
    }
    m.write(MPU, 1);
}

#[test]
fn a_fault_while_they_are_saved_begins_at_once_if_it_may() {
    // The fault's own program runs, the instruction has not, and the registers go on waiting.
    let (mut m, step) = first_use(|m| m.write(SHCSR, ALL_FAULTS), break_a_word);
    assert_eq!(step, Step::Exception(BUS_FAULT));
    assert_eq!(
        [m.read(CFSR), m.read(HFSR), m.read(FPCCR) & 1],
        [1 << 13, 0, 1]
    );
    assert_eq!(
        m.memory.accesses[..6],
        [0x48, 0x44, 0x40, 0x3C, 0x38, 0x34].map(|at| (true, 4, TOP - at))
    );
    let frame = m.cpu.r(13);
    assert_eq!(
        [m.frame(frame)[6], m.cpu.r(14)],
        [handler(SYS_TICK.into()), 0xFFFF_FFF1]
    );
    // When the memory answers again, the instruction runs as if nothing had been.
    m.memory.broken = None;
    m.memory.put(handler(BUS_FAULT.into()), &[BX_LR]);
    m.run(2);
    assert_eq!([m.cpu.s(3), m.read(FPCCR) & 1], [m.cpu.r(0), 0]);
    m.run(1);
    assert_eq!([m.cpu.s(3), m.cpu.r(13)], [103, TOP]);

    // The same for the protection unit.
    let (mut m, step) = first_use(|m| m.write(SHCSR, ALL_FAULTS), forbid_writes);
    assert_eq!(step, Step::Exception(MEM_MANAGE));
    assert_eq!(m.read(CFSR) & 0xFF, 1 << 5 | 1 << 4); // the frame of this fault could not be written either
}

#[test]
fn it_is_a_hardfault_if_its_program_could_not_have_begun_before() {
    for (broken, status) in [(true, 1 << 13), (false, 1 << 5)] {
        // Switched on only after the frame was made: what FPCCR says decides.
        let later = |m: &mut Machine| {
            m.write(SHCSR, ALL_FAULTS);
            if broken {
                break_a_word(m);
            } else {
                forbid_writes(m);
            }
        };
        let (mut m, step) = first_use(|_| {}, later);
        assert_eq!(step, Step::Exception(HARD_FAULT));
        assert_eq!(
            [m.read(CFSR) & 0x2020, m.read(HFSR), m.read(FPCCR) & 1],
            [status, 1 << 30, 1]
        );
    }
    // Each fault goes by its own mark.
    type Break = fn(&mut Machine);
    let rows: [(u32, Break, u8); 4] = [
        (1 << 16, forbid_writes, MEM_MANAGE),
        (1 << 16, break_a_word, HARD_FAULT),
        (1 << 17, forbid_writes, HARD_FAULT),
        (1 << 17, break_a_word, BUS_FAULT),
    ];
    for (on, later, number) in rows {
        let (_, step) = first_use(|m| m.write(SHCSR, on), later);
        assert_eq!(step, Step::Exception(number), "{on:x}");
    }
    // Only below priority 0 it is the end, whatever a program has written to FPCCR.
    let (_, step) = first_use(
        |_| {},
        |m| {
            m.write(FPCCR, 3 << 30 | 1);
            m.cpu.set_special(16, 0, 1);
            break_a_word(m);
        },
    );
    assert_eq!(step, Step::Exception(HARD_FAULT));
}

#[test]
fn a_fault_that_may_not_begin_waits_and_the_registers_are_lost() {
    // BusFault has the priority of SysTick.
    let ready = |m: &mut Machine| {
        m.write(SHCSR, ALL_FAULTS);
        m.write(SHPR1, 0x40 << 8);
    };
    let (mut m, step) = first_use(ready, break_a_word);
    assert_eq!(step, Step::Instruction);
    assert_eq!(
        [m.cpu.s(3), m.read(CFSR), m.read(FPCCR) & 1],
        [m.cpu.r(0), 1 << 13, 0]
    );
    assert!(m.cpu.pending().has(BUS_FAULT));
    assert!(m.cpu.uses_float());
    // It begins at the end of SysTick, without another frame, and has the value for the same return.
    m.memory.accesses.clear();
    assert_eq!(m.step(), Step::Exception(BUS_FAULT));
    assert_eq!([m.cpu.r(13), m.cpu.r(14)], [TOP - 0x68, 0xFFFF_FFE9]);
    assert_eq!(m.memory.accesses.len(), 1);
}

#[test]
fn a_hardfault_that_may_not_begin_waits_too() {
    // The registers are those of the program with the undefined instruction, and the HardFault's own program is the first that wants the unit.
    let mut m = with_handler(&[ADD[0], ADD[1], UDF], HARD_FAULT, &[ADD[0], ADD[1], BX_LR]);
    m.run(1);
    assert_eq!(m.step(), Step::Exception(HARD_FAULT));
    break_a_word(&mut m);
    m.run(1);
    assert_eq!(
        [m.read(CFSR), m.read(HFSR), m.read(FPCCR) & 1],
        [1 << 16 | 1 << 13, 1 << 30, 0]
    );
    assert!(m.cpu.pending().has(HARD_FAULT));
    assert_eq!(m.step(), Step::Exception(HARD_FAULT));
    assert!(!m.cpu.pending().has(HARD_FAULT));
}

#[test]
fn in_an_nmi_that_interrupts_a_hardfault_it_is_the_end() {
    let mut m = machine(&[UDF]);
    m.memory
        .put(handler(HARD_FAULT.into()), &[ADD[0], ADD[1], NOP]);
    m.memory.put(handler(2), &[ADD[0], ADD[1], NOP]);
    assert_eq!(m.step(), Step::Exception(HARD_FAULT));
    m.run(1);
    m.write(ICSR, 1 << 31);
    assert_eq!(m.step(), Step::Exception(2));
    let place = m.read(FPCAR);
    // Neither a HardFault nor any other fault could have begun, and the program has privilege.
    assert_eq!(m.read(FPCCR), 0xC000_0001);
    // The protection unit does not ask such a program.
    let mut other = machine(&[UDF]);
    other
        .memory
        .put(handler(HARD_FAULT.into()), &[ADD[0], ADD[1], NOP]);
    other.memory.put(handler(2), &[ADD[0], ADD[1], NOP]);
    other.step();
    other.run(1);
    other.write(ICSR, 1 << 31);
    other.step();
    forbid_writes(&mut other);
    assert_eq!(other.step(), Step::Instruction);
    m.memory.broken = Some(place + 0x40);
    assert_eq!(m.step(), Step::LockedUp);
    assert_eq!([m.cpu.pc(), m.read(HFSR)], [0xFFFF_FFFE, 1 << 30]);
}

#[test]
fn a_mark_that_contradicts_itself_has_no_meaning() {
    // A program has written FPCCR: other faults could have begun, but not a HardFault.
    for (bits, is_wrong) in [
        (0x101, true),
        (0x41, true),
        (0x21, true),
        (0x01, false),
        (0x71, false),
    ] {
        for later in [break_a_word, forbid_writes] {
            let (m, _) = first_use(
                |_| {},
                |m| {
                    m.write(FPCCR, 3 << 30 | bits);
                    later(m);
                },
            );
            // Without HFRDY the protection unit does not ask, so nothing fails there.
            let fails = m.memory.broken.is_some();
            assert_eq!(m.cpu.unpredictable() == 1, is_wrong && fails, "{bits:x}");
        }
    }
}

#[test]
fn fpccr_says_what_could_have_begun() {
    const USER: u32 = 1 << 1;
    const THREAD: u32 = 1 << 3;
    const HARD: u32 = 1 << 4;
    const PROTECTED: u32 = 1 << 5;
    const BUS: u32 = 1 << 6;
    const MONITOR: u32 = 1 << 8;
    // SHCSR, DEMCR, the priorities of MemManage, BusFault and the monitor, BASEPRI, CONTROL.nPRIV; the marks
    let rows: [(u32, u32, [u32; 3], u32, u32, u32); 8] = [
        (0, 0, [0; 3], 0, 0, THREAD | HARD),
        (
            ALL_FAULTS,
            1 << 16,
            [0; 3],
            0,
            0,
            THREAD | HARD | PROTECTED | BUS | MONITOR,
        ),
        (1 << 16, 0, [0; 3], 0, 1, THREAD | HARD | PROTECTED | USER),
        (1 << 17, 0, [0; 3], 0, 0, THREAD | HARD | BUS),
        (0, 1 << 16, [0; 3], 0, 0, THREAD | HARD | MONITOR),
        (
            ALL_FAULTS,
            1 << 16,
            [0x40, 0x20, 0x20],
            0x30,
            0,
            THREAD | HARD | BUS | MONITOR,
        ),
        (
            ALL_FAULTS,
            1 << 16,
            [0x20, 0x30, 0x20],
            0x30,
            0,
            THREAD | HARD | PROTECTED | MONITOR,
        ),
        (
            ALL_FAULTS,
            1 << 16,
            [0x20, 0x20, 0x30],
            0x30,
            0,
            THREAD | HARD | PROTECTED | BUS,
        ),
    ];
    for (faults, monitor, [protected, bus, debug], mask, user, marks) in rows {
        let mut m = with_handler(&[NOP, NOP], SYS_TICK, &[BX_LR]);
        // What an earlier frame left there goes away.
        m.write(FPCCR, 0xC000_017A);
        m.write(SHCSR, faults);
        m.write(0xE000_EDFC, monitor);
        m.write(SHPR1, protected | bus << 8);
        m.write(SHPR3, debug | 0x10 << 24);
        m.cpu.set_special(17, 0, mask);
        m.cpu.set_special(20, 0, 4 | user);
        pend(&mut m);
        assert_eq!(m.step(), Step::Exception(SYS_TICK));
        assert_eq!(m.read(FPCCR), 3 << 30 | marks | 1, "{faults:x} {monitor:x}");
    }
    // A HardFault can still interrupt a program with priority 0.
    let mut m = with_handler(&[NOP], 2, &[NOP]);
    m.cpu.set_special(16, 0, 1);
    m.cpu.set_special(20, 0, 4);
    m.write(ICSR, 1 << 31);
    assert_eq!(m.step(), Step::Exception(2));
    assert_eq!(m.read(FPCCR), 3 << 30 | THREAD | HARD | 1);
    // An exception in an exception's program.
    let mut m = with_handler(&[NOP], SYS_TICK, &[ADD[0], ADD[1], NOP]);
    m.write(0xE000_E100, 1);
    m.write(SHPR3, 0x40 << 24);
    pend(&mut m);
    m.step();
    m.run(1);
    m.write(0xE000_E200, 1);
    assert_eq!(m.step(), Step::Exception(16));
    assert_eq!(
        [m.read(FPCCR), m.cpu.r(14)],
        [3 << 30 | HARD | 1, 0xFFFF_FFE1]
    );
}

#[test]
fn they_are_saved_with_the_rights_of_the_program_that_was_interrupted() {
    // The first 32 KiB of data are for all, then the frame's place becomes one for programs with privilege.
    let restrict = |m: &mut Machine| {
        for (region, base, attributes) in [
            (0, RAM, 1 << 24 | 27 << 1 | 1),
            (7, 0, 6 << 24 | 27 << 1 | 1),
        ] {
            m.write(MPU + 4, region);
            m.write(MPU + 8, base);
            m.write(MPU + 12, attributes);
        }
        m.write(MPU, 1);
    };
    let as_user = |m: &mut Machine| m.cpu.set_special(20, 0, 1);
    let (mut m, step) = first_use(as_user, restrict);
    assert_eq!(
        [step, Step::Exception(HARD_FAULT)],
        [Step::Exception(HARD_FAULT); 2]
    );
    assert_eq!(m.read(CFSR), 1 << 5);
    let (_, step) = first_use(|_| {}, restrict);
    assert_eq!(step, Step::Instruction);
}

#[test]
fn a_return_that_cannot_bring_them_back_is_a_fault() {
    // The registers were saved; R0 to R3 and R12 have come back when the unit is asked.
    let run = |later: &dyn Fn(&mut Machine), user: u32| {
        let ready = move |m: &mut Machine| {
            m.write(SHCSR, ALL_FAULTS);
            m.cpu.set_special(20, 0, user);
        };
        let (mut m, _) = first_use(ready, |_| {});
        m.cpu.set_r(0, 77);
        later(&mut m);
        let step = m.step();
        (m, step)
    };
    let (mut m, step) = run(&break_a_word, 0);
    assert_eq!(step, Step::Exception(BUS_FAULT));
    assert_eq!(
        [m.read(CFSR), m.cpu.r(14), m.cpu.r(0)],
        [1 << 11, 0xFFFF_FFE9, 0]
    );
    assert_eq!(m.cpu.r(13), TOP - 0x68);
    let (mut m, step) = run(&|m| m.write(CPACR, 0), 0);
    assert_eq!(step, Step::Exception(USAGE_FAULT));
    assert_eq!([m.read(CFSR), m.cpu.r(14)], [1 << 19, 0xFFFF_FFE9]);
    // The rights are those of the program that goes on.
    let (mut m, step) = run(&|m| m.write(CPACR, 5 << 20), 1);
    assert_eq!(
        [step, Step::Exception(USAGE_FAULT)],
        [Step::Exception(USAGE_FAULT); 2]
    );
    assert_eq!(m.read(CFSR), 1 << 19);
    let (_, step) = run(&|m| m.write(CPACR, 5 << 20), 0);
    assert_eq!(step, Step::Instruction);
}

#[test]
fn an_entry_that_cannot_save_them_is_a_fault() {
    for lazy in [true, false] {
        // Nobody may use the unit, but the program has: only a frame that is written at once needs the unit.
        let mut m = with_handler(&[ADD[0], ADD[1], NOP], SYS_TICK, &[BX_LR]);
        m.write(FPCCR, 1 << 31 | u32::from(lazy) << 30);
        m.write(SHCSR, ALL_FAULTS);
        m.write(SHPR3, 0x40 << 24);
        m.run(1);
        m.write(CPACR, 0);
        pend(&mut m);
        let number = if lazy { SYS_TICK } else { USAGE_FAULT };
        assert_eq!(m.step(), Step::Exception(number));
        assert_eq!(m.read(CFSR), u32::from(!lazy) << 19);
        assert_eq!([m.cpu.r(13), m.cpu.r(14)], [TOP - 0x68, 0xFFFF_FFE9]);
        // A word of the registers' part does not answer.
        let mut m = with_handler(&[ADD[0], ADD[1], NOP], SYS_TICK, &[BX_LR]);
        m.write(FPCCR, 1 << 31 | u32::from(lazy) << 30);
        m.write(SHCSR, ALL_FAULTS);
        m.write(SHPR3, 0x40 << 24);
        m.run(1);
        m.memory.broken = Some(TOP - 0x30);
        pend(&mut m);
        let number = if lazy { SYS_TICK } else { BUS_FAULT };
        assert_eq!(m.step(), Step::Exception(number));
        assert_eq!(m.read(CFSR), u32::from(!lazy) << 12);
        // The first part of the frame does not answer: the place is noted all the same, and nothing more is written.
        let mut m = with_handler(&[ADD[0], ADD[1], NOP], SYS_TICK, &[BX_LR]);
        m.write(FPCCR, 1 << 31 | u32::from(lazy) << 30);
        m.write(SHCSR, ALL_FAULTS);
        m.write(SHPR3, 0x40 << 24);
        m.run(1);
        m.memory.broken = Some(TOP - 0x60);
        pend(&mut m);
        m.memory.accesses.clear();
        assert_eq!(m.step(), Step::Exception(BUS_FAULT));
        assert_eq!([m.read(CFSR), m.read(FPCCR) & 1], [1 << 12, lazy.into()]);
        assert_eq!(
            m.memory.accesses.len(),
            4,
            "three words of the frame and the vector"
        );
    }
}

#[test]
fn the_protection_unit_judges_each_part_of_a_frame() {
    // An NMI interrupts a program with priority 0, for which the unit is asked too. The frame begins at a multiple of 32, and region 1 gives
    // free its first eight words.
    for (first_is_free, stores) in [(false, 0), (true, 8)] {
        let mut m = with_handler(&[NOP], 2, &[NOP]);
        m.write(FPCCR, 1 << 31);
        m.cpu.set_special(16, 0, 1);
        m.cpu.set_special(20, 0, 4);
        m.cpu.set_r(13, TOP - 0x18);
        forbid_writes(&mut m);
        if first_is_free {
            m.write(MPU + 4, 1);
            m.write(MPU + 8, TOP - 0x80);
            m.write(MPU + 12, 3 << 24 | 4 << 1 | 1);
        }
        m.write(ICSR, 1 << 31);
        m.memory.accesses.clear();
        assert_eq!(m.step(), Step::Exception(2));
        assert_eq!([m.read(CFSR), m.cpu.r(13)], [1 << 4, TOP - 0x80]);
        assert_eq!(
            m.memory
                .accesses
                .iter()
                .filter(|(is_store, ..)| *is_store)
                .count(),
            stores
        );
    }
    // Data from which no instruction may run can hold a frame.
    for lazy in [0, 1 << 30] {
        let mut m = with_handler(&[NOP], SYS_TICK, &[ADD[0], ADD[1]]);
        m.write(FPCCR, 1 << 31 | lazy);
        m.cpu.set_special(20, 0, 4);
        for (region, base, attributes) in [
            (0, RAM, 1 << 28 | 3 << 24 | 27 << 1 | 1),
            (7, 0, 6 << 24 | 27 << 1 | 1),
        ] {
            m.write(MPU + 4, region);
            m.write(MPU + 8, base);
            m.write(MPU + 12, attributes);
        }
        m.write(MPU, 1);
        pend(&mut m);
        assert_eq!(
            [m.step(), m.step()],
            [Step::Exception(SYS_TICK), Step::Instruction]
        );
        assert_eq!(m.read(CFSR), 0);
    }
}

#[test]
fn a_comparison_with_a_quiet_nan_is_invalid_only_with_an_e() {
    // VCMP{E}.F32 s0, s1 and VCMP{E}.F32 s0, #0.0
    for (code, invalid) in [
        ([0xEEB4, 0x0A60], 0),
        ([0xEEB4, 0x0AE0], 1),
        ([0xEEB5, 0x0A40], 0),
        ([0xEEB5, 0x0AC0], 1),
    ] {
        let mut m = machine(&code);
        m.cpu.set_s(0, 0x7FC0_0000);
        m.step();
        assert_eq!(m.cpu.fpscr(), 3 << 28 | invalid, "{code:x?}");
    }
}

#[test]
fn a_list_of_double_registers_with_an_odd_number_of_words_leaves_the_last_one() {
    // The forms that the manual calls FLDMX: one register, but three words from the address.
    for (code, base, low) in [
        ([0xECBDu16, 0x0B03u16], 13, TOP - 0x20), // VPOP
        ([0xEC91, 0x0B03], 1, RAM + 0x100),       // VLDMIA r1
        ([0xED31, 0x0B03], 1, RAM + 0x100 - 12),  // VLDMDB r1!
    ] {
        let mut m = machine(&code);
        m.cpu.set_r(1, RAM + 0x100);
        m.cpu.set_r(13, TOP - 0x20);
        m.memory.set_word(low, 7);
        m.memory.set_word(low + 4, 8);
        m.memory.accesses.clear();
        m.step();
        assert_eq!(
            m.memory.accesses,
            [(false, 4, low), (false, 4, low + 4)],
            "{code:x?}"
        );
        let after = match base {
            13 => low + 12,
            _ => low,
        };
        assert_eq!(
            [m.cpu.s(0), m.cpu.s(1), m.cpu.s(2), m.cpu.r(base)],
            [7, 8, THREE, after]
        );
        assert_eq!(m.cpu.cost(), 3);
    }
}

#[test]
fn a_store_or_load_has_its_time_besides_that_of_the_saving() {
    let mut m = machine(&[DIVIDE[0], DIVIDE[1], LOAD[0], LOAD[1]]);
    m.cpu.set_r(1, RAM + 0x100);
    m.memory.set_word(RAM + 0x100, 0x1234_5678);
    m.run(1);
    assert_eq!([m.cpu.cost(), m.cpu.s(0)], [14, 0x3EAA_AAAB]);
    m.run(1);
    assert_eq!([m.cpu.cost(), m.cpu.s(4)], [2, 0x1234_5678]);
}

#[test]
fn a_list_goes_on_after_an_exception_from_its_first_register() {
    // The state of an IT block in a frame can be a register number, where VLDM or VSTM was interrupted.
    for (code, runs) in [
        ([0xEC91u16, 0x0A02u16], true), // VLDM r1, {s0, s1}
        ([0xED21, 0x0A02], true),       // VSTMDB r1!, {s0, s1}
        ([0xED61, 0x0A02], true),       // VSTMDB r1!, {s1, s2}
        ([0xECB1, 0x0A02], true),       // VLDMIA r1!, {s0, s1}
        (LOAD, false),
        (ADD, false),
        ([0xED81, 0x0A00], false), // VSTR s0, [r1]
        ([0xEC41, 0x0B10], false), // VMOV d0, r0, r1
    ] {
        let mut m = machine(&code);
        m.cpu.set_r(1, RAM + 0x100);
        m.cpu.it = 0x30;
        m.step();
        assert_eq!(
            [m.read(CFSR) == 0, m.cpu.it == 0],
            [runs, true],
            "{code:x?}"
        );
    }
}

#[test]
fn a_register_can_be_seen_and_set_from_outside() {
    let mut m = machine(&[]);
    m.cpu.set_s(31, 5);
    assert_eq!([m.cpu.s(31), m.cpu.s(30)], [5, 130]);
    assert_eq!(m.cpu.coprocessor(10), Stop::Undefined);
    assert_eq!(m.cpu.coprocessor(12), Stop::Fault(Fault::NoCoprocessor));
}
