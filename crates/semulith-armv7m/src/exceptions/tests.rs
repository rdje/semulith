//! The beginning and the end of exceptions, their order, and what happens when one of them fails.

use super::*;
use crate::testing::{handler, Machine, M4, RAM, START, TOP};
use crate::Options;

const NOP: u16 = 0xBF00;
const BX_LR: u16 = 0x4770;
const BX_R3: u16 = 0x4718;
const SVC: u16 = 0xDF07;
const BKPT: u16 = 0xBE05;
const WFE: u16 = 0xBF20;
const WFI: u16 = 0xBF30;
const SEV: u16 = 0xBF40;
const UDF: u16 = 0xDE00;
const CPSID_I: u16 = 0xB672;
const CPSIE_I: u16 = 0xB662;
const CPSID_F: u16 = 0xB671;
const LOAD: u16 = 0x6808; // LDR r0, [r1]
const STORE: u16 = 0x6008; // STR r0, [r1]
const LOAD_MANY: u16 = 0xC90C; // LDM r1!, {r2, r3}
const DIVIDE: [u16; 2] = [0xFBB1, 0xF0F2]; // UDIV r0, r1, r2
const CDP: [u16; 2] = [0xEE00, 0x0000];

const ENABLE: u32 = 0xE000_E100;
const PEND: u32 = 0xE000_E200;
const PRIORITY: u32 = 0xE000_E400;
const ICSR: u32 = 0xE000_ED04;
const VTOR: u32 = 0xE000_ED08;
const AIRCR: u32 = 0xE000_ED0C;
const SCR: u32 = 0xE000_ED10;
const CCR: u32 = 0xE000_ED14;
const SHPR1: u32 = 0xE000_ED18;
const SHPR2: u32 = 0xE000_ED1C;
const SHPR3: u32 = 0xE000_ED20;
const SHCSR: u32 = 0xE000_ED24;
const CFSR: u32 = 0xE000_ED28;
const HFSR: u32 = 0xE000_ED2C;
const DFSR: u32 = 0xE000_ED30;
const BFAR: u32 = 0xE000_ED38;
const MPU: u32 = 0xE000_ED94;
const DEMCR: u32 = 0xE000_EDFC;

/// SHCSR: MemManage, BusFault and UsageFault are switched on.
const ALL_FAULTS: u32 = 7 << 16;
/// The vector of an exception that is pending, in ICSR.
fn next(m: &mut Machine) -> u32 {
    m.read(ICSR) >> 12 & 0x1FF
}

/// A machine whose external interrupts are all switched on.
fn machine(code: &[u16]) -> Machine {
    let mut m = Machine::new(M4, code);
    m.write(ENABLE, u32::MAX);
    m.write(ENABLE + 4, u32::MAX);
    m.memory.accesses.clear();
    m
}

/// Interrupts 0 to 31 from outside.
fn drive(m: &mut Machine, lines: u32, nmi: bool) {
    m.cpu.drive(&[lines, 0, 0, 0, 0, 0, 0, 0], nmi);
}

/// Region 0 of the protection unit is all memory, open to everybody; the word at `closed` and 28 bytes behind it are region 1, open to
/// nobody.
fn protect(m: &mut Machine, closed: u32) {
    m.write(MPU + 8, 1 << 4);
    m.write(MPU + 12, 3 << 24 | 31 << 1 | 1);
    m.write(MPU + 8, closed & !31 | 1 << 4 | 1);
    m.write(MPU + 12, 4 << 1 | 1);
    m.write(MPU, 1);
}

fn active(m: &Machine) -> Vec<u8> {
    m.cpu.active.iter().collect()
}

#[test]
fn a_reset_takes_the_stack_and_the_start_from_the_table() {
    let mut m = machine(&[NOP]);
    m.cpu.set_r(3, 7);
    m.cpu.set_flags(u32::MAX);
    m.write(PEND, 1);
    m.write(PRIORITY, 0x40);
    m.write(ICSR, 1 << 28);
    m.step();
    assert!(m.cpu.handler());
    m.memory.set_word(0, TOP - 0x101);
    m.cpu.reset(&mut m.memory).unwrap();
    let mut expected = [0; 17];
    (expected[13], expected[14]) = (TOP - 0x104, u32::MAX);
    (expected[15], expected[16]) = (START, 1 << 24);
    assert_eq!(m.state(), expected);
    let registers = [ENABLE, PRIORITY, PEND].map(|addr| m.read(addr));
    assert_eq!((m.cpu.cycles(), registers), (0, [0; 3]));
    assert_eq!(m.cpu.stacks(), [TOP - 0x104, 0]);
    // A line that is up at the reset interrupts as soon as it may; the NMI does at once.
    drive(&mut m, 0b1010, true);
    m.cpu.reset(&mut m.memory).unwrap();
    assert_eq!((m.read(PEND), m.step()), (0b1010, Step::Exception(NMI)));
    drive(&mut m, 0b1010, true);
    assert_eq!(m.read(ICSR) >> 31, 0);
    // Without a table there is no program.
    for broken in [0, 4] {
        m.memory.broken = Some(broken);
        m.cpu.reset(&mut m.memory).unwrap();
        let seen = (m.cpu.locked_up(), m.cpu.pc(), m.step());
        assert_eq!(seen, (true, 0xFFFF_FFFE, Step::LockedUp));
    }
}

#[test]
fn an_exception_leaves_a_frame_and_its_return_takes_it_back() {
    // From the main stack and from the process stack, at both alignments of 8 bytes, and with the alignment switched off.
    for process in [false, true] {
        for (aligns, shift, below) in [(1, 0, 0), (1, 4, 0), (1, 0, 8), (1, 4, 8), (0, 4, 0)] {
            let mut m = machine(&[NOP, 0xBF03, NOP, NOP, NOP, NOP]); // ITTTE EQ
            m.write(CCR, aligns << 9);
            let top = if process { RAM + 0x5000 } else { TOP } - shift - below;
            m.cpu.sp[usize::from(process)] = top;
            m.cpu.spsel = process;
            for n in 0..13 {
                m.cpu.set_r(n, 0x100 + n);
            }
            m.cpu.set_r(14, 0x1234);
            (m.cpu.n, m.cpu.c, m.cpu.q, m.cpu.ge) = (true, true, true, 0b1010);
            m.run(3);
            let before = m.state();
            drive(&mut m, 1 << 3, false);
            assert_eq!(m.step(), Step::Exception(19));
            let gap = shift * aligns;
            let sp = top - 0x20 - gap;
            // The status: N, C, Q, the flags GE, the Thumb bit; the block has a condition 0 and the mask 0b0110 left.
            let status = 0xA80A_0000 | 1 << 24 | 0b10 << 25 | 0b01 << 10 | gap << 7;
            let frame = [0x100, 0x101, 0x102, 0x103, 0x10C, 0x1234, START + 6, status];
            assert_eq!(m.frame(sp), frame, "{process} {aligns} {shift} {below}");
            let back = if process { 0xFFFF_FFFD } else { 0xFFFF_FFF9 };
            assert_eq!((m.cpu.pc(), m.cpu.r(14)), (handler(19), back));
            assert_eq!((m.cpu.xpsr() & 0x1FF, m.cpu.it), (19, 0));
            assert_eq!(m.cpu.r(13), if process { TOP } else { sp });
            assert_eq!(m.cpu.cost(), 12);
            // Its program changes what it likes, and the frame brings it back.
            for n in [0, 1, 2, 3, 12] {
                m.cpu.set_r(n, 0);
            }
            m.cpu.set_flags(0);
            m.cpu.ge = 0;
            drive(&mut m, 0, false);
            m.memory.put(handler(19), &[BX_LR]);
            m.run(1);
            assert_eq!(m.state(), before);
            assert_eq!(m.cpu.stacks()[usize::from(process)], top);
            assert_eq!(m.cpu.cost(), 1 + M4.refill + 10);
        }
    }
}

#[test]
fn the_more_urgent_exception_begins_first_and_interrupts_the_others() {
    let mut m = machine(&[NOP; 4]);
    // Interrupts 0 to 3 have the priorities 0xC0, 0x40, 0x40, 0x80; PendSV has 0x40.
    m.write(PRIORITY, 0x8040_40C0);
    m.write(SHPR3, 0x40 << 16);
    m.write(PEND, 0b1111);
    assert_eq!(next(&mut m), 17);
    assert_eq!(m.step(), Step::Exception(17)); // the lowest number among equals
    assert_eq!(m.cpu.execution_priority(), 0x40);
    m.run(1);
    m.write(ICSR, 1 << 28);
    m.run(1); // PendSV is no more urgent than what runs
    m.write(SHPR3, 0x30 << 16);
    assert_eq!(m.step(), Step::Exception(PEND_SV));
    assert_eq!(m.cpu.r(14), 0xFFFF_FFF1);
    m.write(ICSR, 1 << 31);
    assert_eq!(m.step(), Step::Exception(NMI));
    assert_eq!((m.cpu.execution_priority(), next(&mut m)), (-2, 18));
    assert_eq!(active(&m), [2, 14, 17]);
    // Back through all of them: the next one that waits begins where another ends, without a new frame.
    for n in 2..56 {
        m.memory.put(handler(n), &[BX_LR; 4]);
    }
    let order: Vec<Step> = (0..7)
        .map(|_| m.step())
        .filter(|s| *s != Step::Instruction)
        .collect();
    assert_eq!(order, [18, 19, 16].map(Step::Exception));
    assert_eq!((m.cpu.handler(), m.cpu.r(13)), (false, TOP));
}

/// AIRCR.PRIGROUP says how many of the lower bits only choose between exceptions that wait (table B1-5).
#[test]
fn a_part_of_the_priority_only_decides_who_goes_first() {
    for (grouping, runs) in [(3, true), (4, true), (5, false), (7, false)] {
        let mut m = machine(&[NOP; 4]);
        m.write(AIRCR, 0x05FA_0000 | grouping << 8);
        m.write(PRIORITY, 0x0010_1020);
        m.write(PEND, 0b001);
        assert_eq!(m.step(), Step::Exception(16));
        m.write(PEND, 0b110);
        // Priority 0x10 is more urgent than 0x20, but in one group with it if six bits or more do not count.
        assert_eq!(m.step() == Step::Exception(17), runs, "{grouping}");
        assert_eq!(m.read(ICSR) >> 23 & 1, 0, "{grouping}");
        assert_eq!(next(&mut m), if runs { 18 } else { 17 });
    }
    // Two of one group go by their whole priority.
    let mut m = machine(&[NOP; 4]);
    m.write(AIRCR, 0x05FA_0700);
    m.write(PRIORITY, 0x0010_5020);
    m.write(PEND, 0b111);
    assert_eq!(m.step(), Step::Exception(18));
    // BASEPRI is a group too: with six bits that do not count, 0x50 holds back what is 0x40.
    for (base, runs) in [(0, true), (0x40, false), (0x50, false), (0x80, true)] {
        let mut m = machine(&[NOP]);
        m.write(AIRCR, 0x05FA_0500);
        m.write(PRIORITY, 0x40);
        m.cpu.basepri = base;
        m.write(PEND, 1);
        assert_eq!(m.step() == Step::Exception(16), runs, "{base:#x}");
        assert_eq!(m.cpu.r(13) == TOP, !runs);
    }
}

#[test]
fn one_exception_after_another_needs_no_new_frame() {
    let mut m = machine(&[NOP, NOP]);
    m.write(PEND, 0b11);
    assert_eq!(m.step(), Step::Exception(16));
    let sp = m.cpu.r(13);
    m.memory.put(handler(16), &[0x2063, BX_R3]); // MOVS r0, #99
    m.run(1);
    (m.cpu.low[3], m.cpu.lr) = (0xFFFF_FFF9, 0);
    m.memory.accesses.clear();
    assert_eq!(m.step(), Step::Exception(17));
    // Only the table was read; the registers are those that the first program left.
    assert_eq!(m.memory.accesses, [(false, 4, 4 * 17)]);
    let seen = [m.cpu.r(13), m.cpu.r(14), m.cpu.r(0), m.cpu.pc()];
    assert_eq!(seen, [sp, 0xFFFF_FFF9, 99, handler(17)]);
    assert_eq!(m.cpu.cost(), 1 + M4.refill + 6);
    m.memory.put(handler(17), &[BX_LR]);
    m.run(1);
    assert_eq!([m.cpu.r(13), m.cpu.r(0), m.cpu.pc()], [TOP, 0, START]);
}

#[test]
fn the_masks_hold_exceptions_back() {
    // PRIMASK holds back what can have a priority, FAULTMASK a HardFault too, and nothing the NMI.
    let mut m = machine(&[CPSID_I, NOP, UDF, NOP]);
    drive(&mut m, 1, false);
    drive(&mut m, 0, false);
    m.write(ENABLE + 0x80, 1);
    m.run(1); // it is switched off
    m.write(ENABLE, 1);
    m.run(1); // and masked
    assert_eq!(m.cpu.execution_priority(), 0);
    assert_eq!(m.step(), Step::Exception(HARD_FAULT));
    m.memory.put(handler(3), &[CPSIE_I, NOP]);
    m.run(2); // a HardFault is more urgent than any interrupt
    let sp = m.cpu.r(13);
    m.memory.set_word(sp + 0x18, START + 6);
    m.memory.put(handler(3) + 4, &[BX_LR]);
    assert_eq!(m.step(), Step::Exception(16));

    let mut m = machine(&[CPSID_F, NOP, UDF]);
    m.run(1);
    drive(&mut m, 1, false);
    m.run(1);
    assert_eq!(m.cpu.execution_priority(), -1);
    assert_eq!((m.step(), m.cpu.pc()), (Step::LockedUp, START + 4));
    drive(&mut m, 1, true);
    assert_eq!(m.step(), Step::Exception(NMI));
    // The end of the NMI leaves FAULTMASK as it is, and that of any other exception clears it.
    m.memory.put(handler(2), &[BX_LR]);
    m.run(1);
    assert!(m.cpu.faultmask);
    let mut m = machine(&[NOP; 2]);
    m.write(PEND, 1);
    m.memory.put(handler(16), &[CPSID_F, BX_LR]);
    m.step();
    m.run(1);
    assert!(m.cpu.faultmask);
    m.run(1);
    assert!(!m.cpu.faultmask);
}

/// Each fault has a bit in CFSR and an exception; if that is not switched on, or no more urgent than what runs, a HardFault begins.
#[test]
fn every_fault_leaves_its_mark_and_finds_its_program() {
    const NOWHERE: u32 = 0x4000_0008;
    const CLOSED: u32 = RAM + 0x104;
    // What runs, R1, CCR, the bit in CFSR, the exception
    type Row<'a> = (&'a [u16], u32, u32, u32, u8);
    let rows: [Row; 12] = [
        (&[UDF], 0, 0, 16, USAGE_FAULT),
        (&[BX_LR], 0, 0, 17, USAGE_FAULT), // to an address without the Thumb bit
        (&CDP, 0, 0, 19, USAGE_FAULT),
        (&[LOAD_MANY], RAM + 2, 0, 24, USAGE_FAULT),
        (&[LOAD], RAM + 1, 1 << 3, 24, USAGE_FAULT),
        (&DIVIDE, 7, 1 << 4, 25, USAGE_FAULT),
        (&[LOAD], NOWHERE, 0, 9, BUS_FAULT),
        (&[STORE], NOWHERE, 0, 9, BUS_FAULT),
        (&[LOAD], CLOSED, 0, 1, MEM_MANAGE),
        (&[STORE], CLOSED, 0, 1, MEM_MANAGE),
        (&[0x4708], CLOSED | 1, 0, 0, MEM_MANAGE), // BX r1
        (&[0x4708], 0x1001_0001, 0, 8, BUS_FAULT),
    ];
    for (code, r1, ccr, bit, number) in rows {
        for own in [true, false] {
            let what = format!("{code:x?} {own}");
            let mut m = machine(code);
            m.write(CCR, ccr | 1 << 9);
            protect(&mut m, CLOSED);
            m.write(SHCSR, if own { ALL_FAULTS } else { 0 });
            m.cpu.low[1] = r1;
            m.cpu.lr = START + 8;
            let is_branch = code[0] & 0xFF00 == 0x4700;
            m.run(is_branch.into());
            let at = m.cpu.pc();
            let begun = if own { number } else { HARD_FAULT };
            assert_eq!(m.step(), Step::Exception(begun), "{what}");
            let has_address = matches!(bit, 1 | 9);
            let valid = if has_address {
                1 << (bit / 8 * 8 + 7)
            } else {
                0
            };
            assert_eq!(m.read(CFSR), 1 << bit | valid, "{what}");
            let forced = if own { 0 } else { 1 << 30 };
            assert_eq!(m.read(HFSR), forced, "{what}");
            assert_eq!(m.memory.word(TOP - 8), at, "{what}");
            assert!(m.cpu.cost() > 12, "{what}");
            if has_address {
                assert_eq!([m.read(BFAR - 4), m.read(BFAR)], [r1; 2], "{what}");
            }
            // The marks stay until a program writes a one to them.
            m.write(CFSR, 1 << bit);
            assert_eq!(m.read(CFSR), valid, "{what}");
            m.write(HFSR, forced);
            assert_eq!(m.read(HFSR), 0);
            // In the program of a HardFault, the same instruction ends everything, but for what the protection unit refused: it does
            // not judge such a program (MPU_CTRL.HFNMIENA is 0).
            if !own && !is_branch {
                m.memory.put(handler(3), code);
                m.cpu.low[1] = r1;
                let seen = (m.step(), m.cpu.locked_up());
                if bit == 1 {
                    assert_eq!(seen, (Step::Instruction, false), "{what}");
                } else {
                    assert_eq!(seen, (Step::LockedUp, true), "{what}");
                    assert_eq!(m.cpu.pc(), handler(3), "{what}");
                }
            }
        }
    }
}

/// Only the last address is held, and one mark says of which kind it is (Cortex-M4 manual, table 4-1, note b).
#[test]
fn there_is_one_register_for_the_address_of_a_fault() {
    let mut m = machine(&[LOAD]);
    m.write(SHCSR, ALL_FAULTS);
    protect(&mut m, RAM + 0x100);
    m.cpu.low[1] = RAM + 0x100;
    assert_eq!(m.step(), Step::Exception(MEM_MANAGE));
    m.write(SHPR1, 0x80);
    m.memory.put(handler(4), &[LOAD]);
    m.cpu.low[1] = 0x4000_0000;
    assert_eq!(m.step(), Step::Exception(BUS_FAULT));
    assert_eq!(
        [m.read(CFSR), m.cpu.faults()],
        [1 << 1 | 1 << 9 | 1 << 15; 2]
    );
    assert_eq!([m.read(BFAR - 4), m.read(BFAR)], [0x4000_0000; 2]);
}

/// CCR.BFHFNMIGN: a program of priority −1 or −2 may try whether something answers.
#[test]
fn a_program_of_a_hard_fault_may_look_for_devices() {
    for (looks, urgent) in [(true, true), (true, false), (false, true)] {
        let mut m = machine(&[CPSID_F, LOAD, STORE, NOP]);
        m.write(CCR, u32::from(looks) << 8 | 1 << 9);
        m.run(1);
        m.cpu.faultmask = urgent;
        (m.cpu.low[0], m.cpu.low[1]) = (55, 0x4000_0000);
        if looks && urgent {
            m.run(3);
            assert_eq!((m.cpu.low[0], m.read(CFSR)), (0, 1 << 9 | 1 << 15));
            // The protection unit still says no.
            m.write(MPU, 0b10 | 1);
            m.cpu.pc = START + 2;
            assert_eq!(m.step(), Step::LockedUp);
        } else {
            let step = m.step();
            assert_ne!(step, Step::Instruction);
            assert_eq!(step == Step::LockedUp, urgent);
        }
    }
}

#[test]
fn a_supervisor_call_goes_on_behind_itself() {
    let mut m = machine(&[0xBF04, SVC, NOP]); // ITT EQ
    m.cpu.z = true;
    m.run(1);
    assert_eq!(m.step(), Step::Exception(SV_CALL));
    assert_eq!(m.memory.word(TOP - 8), START + 4);
    // The NOP is still in the block: condition 0, and one bit of the mask.
    assert_eq!(m.memory.word(TOP - 4) >> 10 & 0x3F, 0b10);
    // From a program that is as urgent as the call: a HardFault, which goes on behind it too.
    m.memory.put(handler(11), &[SVC]);
    assert_eq!(m.step(), Step::Exception(HARD_FAULT));
    let frame = m.frame(TOP - 0x40);
    assert_eq!([frame[6], frame[7] & 0x1FF], [handler(11) + 2, 11]);
    assert_eq!((m.cpu.r(14), m.read(HFSR)), (0xFFFF_FFF1, 1 << 30));
    // From the HardFault's own program nothing helps.
    m.memory.put(handler(3), &[SVC]);
    let seen = (m.step(), m.step(), m.cpu.pc());
    assert_eq!(seen, (Step::LockedUp, Step::LockedUp, handler(3)));
    assert_eq!(m.read(CFSR), 1 << 16);
    // While interrupts are masked, the call cannot begin either.
    let mut m = machine(&[CPSID_I, SVC]);
    m.run(1);
    assert_eq!(m.step(), Step::Exception(HARD_FAULT));
}

#[test]
fn a_breakpoint_goes_to_the_debugger_the_monitor_or_a_hard_fault() {
    let options = Options {
        debugger: true,
        ..M4
    };
    let mut m = Machine::new(options, &[BKPT, NOP]);
    assert_eq!((m.step(), m.cpu.pc()), (Step::Halted(5), START + 2));
    m.run(1);
    assert_eq!(m.read(DFSR), 0);
    // It does not ask for the condition of its block, and the instruction behind it does.
    let mut m = Machine::new(options, &[0xBF04, BKPT, 0x2001]); // ITT EQ; MOVS r0, #1
    m.run(1);
    assert_eq!(m.step(), Step::Halted(5));
    m.run(1);
    assert_eq!((m.cpu.low[0], m.cpu.it), (0, 0));

    // The monitor, if DEMCR.MON_EN is set and it is more urgent than what runs
    for (monitor, urgent) in [(true, true), (true, false), (false, true)] {
        let mut m = machine(&[BKPT]);
        m.write(DEMCR, u32::from(monitor) << 16);
        m.cpu.basepri = if urgent { 0 } else { 0x10 };
        m.write(SHPR3, 0x20);
        let own = monitor && urgent;
        let begun = if own { DEBUG_MONITOR } else { HARD_FAULT };
        assert_eq!(m.step(), Step::Exception(begun), "{monitor} {urgent}");
        assert_eq!(m.read(DFSR), 1 << 1);
        assert_eq!(m.read(HFSR), if own { 0 } else { 1 << 31 });
        assert_eq!(m.memory.word(TOP - 8), START);
        m.write(DFSR, 1 << 1);
        assert_eq!(m.read(DFSR), 0);
        if !own {
            m.memory.put(handler(3), &[BKPT]);
            assert_eq!((m.step(), m.cpu.pc()), (Step::LockedUp, handler(3)));
        }
    }
}

#[test]
fn a_processor_that_is_locked_up_hears_the_nmi_alone() {
    let mut m = machine(&[UDF]);
    m.memory.put(handler(3), &[UDF]);
    assert_eq!((m.step(), m.step()), (Step::Exception(3), Step::LockedUp));
    drive(&mut m, u32::MAX, false);
    assert_eq!(m.step(), Step::LockedUp);
    drive(&mut m, u32::MAX, true);
    assert_eq!(m.step(), Step::Exception(NMI));
    let frame = m.frame(m.cpu.r(13));
    assert_eq!([frame[6], frame[7] & 0x1FF], [handler(3), 3]);
    // It goes back to the same place, and there is still nothing to run.
    m.memory.put(handler(2), &[BX_LR]);
    m.run(1);
    assert_eq!((m.cpu.pc(), m.step()), (handler(3), Step::LockedUp));
    // Locked up in the NMI's own program: only a reset helps.
    let mut m = machine(&[NOP]);
    drive(&mut m, 0, true);
    m.memory.put(handler(2), &[UDF]);
    assert_eq!((m.step(), m.step()), (Step::Exception(2), Step::LockedUp));
    drive(&mut m, 0, false);
    drive(&mut m, 0, true);
    assert_eq!((m.step(), m.step()), (Step::LockedUp, Step::LockedUp));
    m.cpu.reset(&mut m.memory).unwrap();
    assert!(!m.cpu.locked_up());
}

/// A machine that runs on the process stack, whose end nothing answers.
fn without_a_stack(code: &[u16], faults: u32) -> Machine {
    let mut m = machine(code);
    m.write(SHCSR, faults);
    (m.cpu.sp[1], m.cpu.spsel) = (0x3000_0000, true);
    m
}

#[test]
fn a_frame_that_cannot_be_written_is_a_fault_of_its_own() {
    // The BusFault is as urgent as the interrupt, or more, or less.
    for (fault, interrupt, order) in [
        (0x40, 0x40, [16, BUS_FAULT]),
        (0x40, 0x80, [BUS_FAULT, 16]),
        (0x80, 0x40, [16, BUS_FAULT]),
    ] {
        let mut m = without_a_stack(&[NOP], ALL_FAULTS);
        m.write(SHPR1, fault << 8);
        m.write(PRIORITY, interrupt);
        drive(&mut m, 1, false);
        assert_eq!(m.step(), Step::Exception(order[0]));
        assert_eq!(next(&mut m), order[1].into());
        assert_eq!((m.read(CFSR), m.read(HFSR)), (1 << 12, 0));
        assert_eq!((m.cpu.r(14), m.cpu.r(13)), (0xFFFF_FFFD, TOP));
        assert_eq!(m.cpu.stacks()[1], 0x2FFF_FFE0);
    }
    // Switched off, it is a HardFault, and the interrupt waits for its turn.
    let mut m = without_a_stack(&[NOP], 0);
    drive(&mut m, 1, false);
    assert_eq!(m.step(), Step::Exception(HARD_FAULT));
    assert_eq!((next(&mut m), m.read(HFSR)), (16, 1 << 30));
    // Switched on but masked too: what runs has the priority 0x10, and the fault 0x40.
    let mut m = without_a_stack(&[SVC], ALL_FAULTS);
    m.write(SHPR1, 0x4040_4040);
    m.cpu.basepri = 0x10;
    assert_eq!(m.step(), Step::Exception(HARD_FAULT));
    assert_eq!(m.read(SHCSR), ALL_FAULTS | 1 << 15);
    // The NMI goes before the HardFault that it causes, which begins at its end.
    let mut m = without_a_stack(&[NOP], 0);
    drive(&mut m, 0, true);
    m.memory.put(handler(2), &[BX_LR]);
    assert_eq!(m.step(), Step::Exception(NMI));
    assert_eq!((active(&m), next(&mut m)), (vec![NMI], HARD_FAULT.into()));
    assert_eq!((m.read(CFSR), m.read(HFSR)), (1 << 12, 1 << 30));
    assert_eq!(m.step(), Step::Exception(HARD_FAULT));
    assert_eq!((active(&m), next(&mut m)), (vec![HARD_FAULT], 0));
    assert_eq!(m.cpu.r(14), 0xFFFF_FFFD);
    // A HardFault that causes one more is only one.
    let mut m = without_a_stack(&[UDF], 0);
    assert_eq!(m.step(), Step::Exception(HARD_FAULT));
    assert_eq!((active(&m), next(&mut m)), (vec![HARD_FAULT], 0));
    // Out of a HardFault's program there is no way on.
    let mut m = machine(&[UDF]);
    m.step();
    m.cpu.sp[0] = 0x3000_0000;
    drive(&mut m, 0, true);
    let seen = (m.step(), m.cpu.locked_up(), m.cpu.pc());
    assert_eq!(seen, (Step::LockedUp, true, 0xFFFF_FFFE));

    // The protection unit can refuse it too: without privilege, a program may have less than its exceptions.
    for privileged in [false, true] {
        let mut m = machine(&[NOP]);
        m.write(SHCSR, ALL_FAULTS);
        m.write(MPU, 0b101); // the default map, for programs with privilege
        m.write(MPU + 8, 1 << 4);
        m.write(MPU + 12, 6 << 24 | 15 << 1 | 1); // 64 KiB from 0 that everybody may read
        (m.cpu.sp[1], m.cpu.spsel) = (RAM + 0x1000, true);
        m.cpu.npriv = !privileged;
        m.write(PRIORITY, 0x80); // less urgent than the MemManage
        drive(&mut m, 1, false);
        let step = m.step();
        if privileged {
            assert_eq!((step, m.read(CFSR)), (Step::Exception(16), 0));
        } else {
            assert_eq!((step, m.read(CFSR)), (Step::Exception(MEM_MANAGE), 1 << 4));
        }
    }
}

#[test]
fn a_table_that_cannot_be_read_makes_a_hard_fault_or_the_end() {
    let mut m = machine(&[NOP]);
    m.memory.broken = Some(4 * 16);
    drive(&mut m, 1, false);
    assert_eq!(m.step(), Step::Exception(HARD_FAULT));
    assert_eq!((m.cpu.r(14), next(&mut m)), (0xFFFF_FFF9, 16));
    assert_eq!((active(&m), m.read(HFSR)), (vec![3], 1 << 1));
    for (broken, code, nmi, running) in [(12, UDF, false, -1), (8, NOP, true, -2)] {
        let mut m = machine(&[code]);
        m.memory.broken = Some(broken);
        drive(&mut m, 0, nmi);
        assert_eq!((m.step(), m.cpu.pc()), (Step::LockedUp, 0xFFFF_FFFE));
        assert_eq!(m.cpu.lockup, Some(running));
    }
    // The table can be somewhere else.
    let mut m = machine(&[NOP]);
    m.write(VTOR, RAM + 0x3FF);
    assert_eq!(m.read(VTOR), RAM + 0x380);
    m.memory.set_word(RAM + 0x380 + 4 * 16, handler(20) | 1);
    drive(&mut m, 1, false);
    assert_eq!((m.step(), m.cpu.pc()), (Step::Exception(16), handler(20)));
}

/// In the program of interrupt 0, which came out of a program on the main or on the process stack.
fn inside(process: bool, code: &[u16], faults: u32) -> Machine {
    let mut m = machine(&[NOP]);
    m.write(SHCSR, faults);
    (m.cpu.sp[1], m.cpu.spsel) = (RAM + 0x5000, process);
    m.write(PRIORITY, 0x80);
    m.write(PEND, 1);
    m.memory.put(handler(16), code);
    assert_eq!(m.step(), Step::Exception(16));
    m
}

#[test]
fn a_return_that_does_not_fit_is_a_usage_fault() {
    // No such value; back into another exception, though none is there; a frame with floating-point registers
    for value in [
        0xFFFF_FFF0,
        0xFFFF_FFFB,
        0xFFFF_FFF1,
        0xF000_0009,
        0xFFFF_FFE9,
    ] {
        for faults in [ALL_FAULTS, 0] {
            let mut m = inside(false, &[BX_R3], faults);
            let sp = m.cpu.r(13);
            m.cpu.set_r(3, value);
            let begun = if faults == 0 { HARD_FAULT } else { USAGE_FAULT };
            assert_eq!(m.step(), Step::Exception(begun), "{value:#x}");
            // The interrupt has ended, and its frame is still there.
            assert_eq!((active(&m), m.cpu.r(13)), (vec![begun], sp), "{value:#x}");
            assert_eq!((m.cpu.r(14), m.read(CFSR)), (value, 1 << 18), "{value:#x}");
            assert_eq!(m.read(HFSR) >> 30, u32::from(faults == 0));
            // The third of them is known to be wrong only when the frame has been read.
            let read = if value == 0xFFFF_FFF1 { 10 } else { 0 };
            assert_eq!(m.cpu.cost(), 1 + M4.refill + read + 6);
        }
    }
    // To Thread mode while another exception is active, unless CCR.NONBASETHRDENA allows it
    for allowed in [0, 1] {
        let mut m = inside(false, &[SVC], ALL_FAULTS);
        m.write(CCR, 1 << 9 | allowed);
        m.memory.put(handler(11), &[BX_LR]);
        assert_eq!(m.step(), Step::Exception(SV_CALL));
        m.cpu.set_r(14, 0xFFFF_FFF9);
        let frame = m.cpu.r(13);
        m.memory.set_word(frame + 0x1C, 1 << 24);
        let step = m.step();
        if allowed == 1 {
            assert_eq!((step, active(&m)), (Step::Instruction, vec![16]));
            assert!(!m.cpu.handler());
        } else {
            assert_eq!(
                (step, active(&m)),
                (Step::Exception(USAGE_FAULT), vec![6, 16])
            );
        }
    }
    // An exception that is not active cannot end.
    let mut m = inside(false, &[BX_LR], ALL_FAULTS);
    m.write(SHCSR, ALL_FAULTS);
    m.cpu.active.set(16, false);
    assert_eq!(m.step(), Step::Exception(USAGE_FAULT));
    // Outside of every exception, such a value is an address, at which nothing can run.
    let mut m = machine(&[BX_LR]);
    m.cpu.set_r(14, 0xFFFF_FFF9);
    m.run(1);
    assert_eq!((m.cpu.pc(), m.step()), (0xFFFF_FFF8, Step::Exception(3)));
}

#[test]
fn a_frame_whose_number_does_not_fit_goes_back_and_makes_a_fault() {
    for (number, faults) in [(0x112, ALL_FAULTS), (0x192, 0), (1, ALL_FAULTS)] {
        let mut m = inside(false, &[BX_R3], faults);
        let sp = m.cpu.r(13);
        m.cpu.set_r(3, 0xFFFF_FFF9);
        m.cpu.set_r(14, 0);
        m.memory.set_word(sp, 0x55);
        m.memory.set_word(sp + 0x1C, 0x4100_0000 | number);
        let begun = if faults == 0 { HARD_FAULT } else { USAGE_FAULT };
        assert_eq!(m.step(), Step::Exception(begun));
        // It was restored, with its flags and its nine bits of a number, and written again.
        let frame = m.frame(sp);
        assert_eq!(
            [frame[0], frame[6], frame[7]],
            [0x55, START, 0x4100_0000 | number]
        );
        assert_eq!((m.cpu.r(13), m.cpu.r(14)), (sp, 0xFFFF_FFF9));
        assert_eq!((m.cpu.low[0], m.cpu.z), (0x55, true));
        assert_eq!((active(&m), m.read(CFSR)), (vec![begun], 1 << 18));
    }
    // The place may be one that cannot be written. That fault begins first only if it is more urgent; switched off, it is a HardFault.
    for (bus, usage, faults, order) in [
        (0x40, 0x40, ALL_FAULTS, [USAGE_FAULT, BUS_FAULT]),
        (0x40, 0x80, ALL_FAULTS, [BUS_FAULT, USAGE_FAULT]),
        (0x40, 0x80, 4 << 16, [HARD_FAULT, USAGE_FAULT]),
        (0x40, 0x40, 0, [HARD_FAULT, 0]),
    ] {
        let mut m = inside(false, &[BX_R3], faults);
        m.write(SHPR1, bus << 8 | usage << 16);
        let sp = m.cpu.r(13);
        m.cpu.set_r(3, 0xFFFF_FFF9);
        m.memory.set_word(sp + 0x1C, 0x4100_0112);
        m.memory.read_only = Some(sp + 0x1C);
        assert_eq!(
            m.step(),
            Step::Exception(order[0]),
            "{bus:#x} {usage:#x} {faults:#x}"
        );
        assert_eq!(
            (active(&m), next(&mut m)),
            (vec![order[0]], order[1].into())
        );
        assert_eq!(m.read(CFSR), 1 << 18 | 1 << 12);
        assert_eq!((m.cpu.r(13), m.cpu.r(14)), (sp, 0xFFFF_FFF9));
    }
    // Out of the NMI into a HardFault: there is no program left for a second fault. The registers show it, and the one of the frame too.
    for (closed, status) in [(None, 1 << 18), (Some(0x1C), 1 << 18 | 1 << 12)] {
        let mut m = machine(&[UDF]);
        m.step();
        let before = m.read(CFSR);
        drive(&mut m, 0, true);
        m.memory.put(handler(2), &[BX_LR]);
        assert_eq!(m.step(), Step::Exception(NMI));
        let sp = m.cpu.r(13);
        m.memory.set_word(sp + 0x1C, 1 << 24);
        m.memory.read_only = closed.map(|at| sp + at);
        assert_eq!((m.step(), m.cpu.pc()), (Step::LockedUp, 0xFFFF_FFFE));
        assert_eq!((m.cpu.lockup, m.read(CFSR)), (Some(-2), before | status));
    }
}

#[test]
fn a_frame_that_cannot_be_read_makes_a_fault_with_nothing_restored() {
    for process in [false, true] {
        for (protected, faults, begun, bit) in [
            (false, ALL_FAULTS, BUS_FAULT, 11),
            (true, ALL_FAULTS, MEM_MANAGE, 3),
            (false, 0, HARD_FAULT, 11),
            (true, 0, HARD_FAULT, 3),
        ] {
            let mut m = inside(process, &[BX_LR], faults);
            let sp = m.cpu.stacks()[usize::from(process)];
            m.memory.set_word(sp, 0x55);
            if protected {
                protect(&mut m, (sp + 0x10) & !31);
            } else {
                m.memory.broken = Some(sp + 0x1C);
            }
            let lr = m.cpu.r(14);
            assert_eq!(m.step(), Step::Exception(begun));
            assert_eq!(m.read(CFSR), 1 << bit);
            assert_eq!((active(&m), m.cpu.r(14)), (vec![begun], lr));
            assert_eq!(
                (m.cpu.low[0], m.cpu.stacks()[usize::from(process)]),
                (0, sp)
            );
        }
    }
    // The NMI that cannot go back into a HardFault
    let mut m = machine(&[UDF]);
    m.step();
    drive(&mut m, 0, true);
    m.memory.put(handler(2), &[BX_LR]);
    m.step();
    m.memory.broken = Some(m.cpu.r(13));
    assert_eq!((m.step(), m.cpu.lockup), (Step::LockedUp, Some(-1)));
}

#[test]
fn a_line_that_is_still_up_interrupts_again() {
    let mut m = machine(&[NOP; 4]);
    m.memory.put(handler(16), &[BX_LR; 2]);
    drive(&mut m, 1, false);
    assert_eq!((m.step(), m.read(PEND)), (Step::Exception(16), 0));
    // Its program ends, and begins again at once.
    assert_eq!((m.step(), m.cpu.pc()), (Step::Exception(16), handler(16)));
    drive(&mut m, 0, false);
    m.run(2);
    assert!(!m.cpu.handler());
    // A line that goes down again before that has been noticed.
    drive(&mut m, 1, false);
    drive(&mut m, 0, false);
    assert_eq!(m.step(), Step::Exception(16));
    // This processor has 40 interrupts, and no other line is looked at.
    let mut m = machine(&[NOP; 4]);
    m.cpu.drive(&[0, 1 << 8, 1, 0, 0, 0, 0, 1 << 15], false);
    m.run(1);
    m.cpu.drive(&[0, 1 << 7, 0, 0, 0, 0, 0, 0], false);
    assert_eq!(m.step(), Step::Exception(16 + 39));
}

#[test]
fn a_processor_sleeps_until_something_comes() {
    // WFI: an interrupt that would begin wakes it, also if PRIMASK holds it back; then the program goes on.
    let mut m = machine(&[WFI, NOP, CPSID_I, WFI, NOP]);
    m.run(1);
    assert_eq!((m.step(), m.cpu.sleep()), (Step::Asleep, Sleep::Interrupt));
    m.cpu.send_in_event();
    assert_eq!(m.step(), Step::Asleep);
    m.write(ENABLE + 0x80, 1);
    drive(&mut m, 1, false);
    assert_eq!(m.step(), Step::Asleep); // it is switched off
    m.write(ENABLE, 1);
    m.memory.put(handler(16), &[BX_LR]);
    assert_eq!(m.step(), Step::Exception(16));
    drive(&mut m, 0, false);
    m.run(4);
    assert_eq!(m.step(), Step::Asleep);
    m.write(PEND, 1);
    m.run(1);
    assert_eq!((m.cpu.sleep(), m.cpu.pc()), (Sleep::Awake, START + 10));
    // BASEPRI does hold it back, and FAULTMASK too.
    for faultmask in [false, true] {
        let mut m = machine(&[WFI, NOP]);
        m.write(PRIORITY, 0x4080);
        (m.cpu.basepri, m.cpu.faultmask) = (if faultmask { 0 } else { 0x60 }, faultmask);
        m.run(1);
        m.write(PEND, 1);
        assert_eq!(m.step(), Step::Asleep);
        m.write(PEND, 2);
        assert_eq!(m.step() == Step::Asleep, faultmask);
    }

    // WFE: an event that was there is used up; SEV, another processor, and an exception's begin and end are events.
    let mut m = machine(&[SEV, WFE, NOP, WFE, NOP, WFE, NOP]);
    m.run(3);
    assert!(m.cpu.take_event_sent() && !m.cpu.take_event_sent());
    m.run(1);
    assert_eq!((m.step(), m.cpu.sleep()), (Step::Asleep, Sleep::Event));
    m.cpu.send_in_event();
    m.run(2);
    assert_eq!(m.step(), Step::Asleep);
    m.memory.put(handler(16), &[BX_LR]);
    drive(&mut m, 1, false);
    drive(&mut m, 0, false);
    assert_eq!(m.step(), Step::Exception(16));
    m.run(1);
    assert!(m.cpu.event);
    m.run(1);

    // SCR.SEVONPEND: an interrupt that is switched off is an event when it becomes pending, and only then.
    for (scr, wakes) in [(0, false), (1 << 4, true)] {
        let mut m = machine(&[WFE, NOP, WFE]);
        m.write(ENABLE + 0x80, 1);
        m.write(SCR, scr);
        m.run(1);
        m.write(PEND, 1);
        assert_eq!(m.step() == Step::Instruction, wakes);
        m.write(PEND, 1);
        assert!(!m.cpu.event);
    }

    // SCR.SLEEPDEEP is for the chip, and SCR.SLEEPONEXIT sends the processor to sleep where the last exception ends.
    let mut m = machine(&[NOP, WFI]);
    m.write(SCR, 0b110);
    m.memory.put(handler(16), &[BX_LR]);
    m.write(PEND, 1);
    m.step();
    assert!(!m.cpu.sleeps_deeply());
    m.run(1);
    assert_eq!((m.step(), m.cpu.pc()), (Step::Asleep, START));
    assert!(m.cpu.sleeps_deeply());
    m.write(SCR, 0b010);
    assert!(!m.cpu.sleeps_deeply());
    // Where another one goes on, nobody sleeps.
    let mut m = inside(false, &[SVC, NOP], 0);
    m.write(SCR, 0b010);
    m.memory.put(handler(11), &[BX_LR]);
    m.step();
    m.run(2);
    assert_eq!(m.cpu.sleep(), Sleep::Awake);
}

/// The mark of a load-exclusive goes with an exception, at its begin and at its end (§A3.4.4).
#[test]
fn an_exception_clears_the_exclusive_monitor() {
    let mut m = machine(&[0xE851, 0x0F00, NOP]); // LDREX r0, [r1]
    m.cpu.low[1] = RAM;
    m.run(1);
    assert!(m.cpu.exclusive);
    m.write(PEND, 1);
    m.step();
    assert!(!m.cpu.exclusive);
    m.memory.put(handler(16), &[0xE851, 0x0F00, BX_LR]);
    m.cpu.low[1] = RAM;
    m.run(1);
    assert!(m.cpu.exclusive);
    m.run(1);
    assert!(!m.cpu.exclusive);
}

/// A program can put 256 and more into a frame, where no exception is: nine bits come back, and it is Handler mode.
#[test]
fn the_number_in_a_frame_has_nine_bits() {
    let mut m = inside(false, &[SVC], ALL_FAULTS);
    m.memory.put(handler(11), &[BX_LR]);
    m.memory.put(handler(16) + 2, &[BX_R3]);
    m.step();
    let sp = m.cpu.r(13);
    m.memory.set_word(sp + 0x1C, 1 << 24 | 0x1FF);
    m.run(1);
    assert_eq!((m.cpu.xpsr() & 0x1FF, m.cpu.handler()), (0x1FF, true));
    // Such an exception is not active, so it cannot end.
    m.cpu.set_r(3, 0xFFFF_FFF9);
    assert_eq!(
        (m.step(), m.read(CFSR)),
        (Step::Exception(USAGE_FAULT), 1 << 18)
    );
}

/// Without the DSP extension, a frame has no flags GE.
#[test]
fn a_processor_without_the_dsp_extension_has_no_greater_flags() {
    for dsp in [false, true] {
        let mut m = Machine::new(Options { dsp, ..M4 }, &[SVC, NOP]);
        m.memory.put(handler(11), &[BX_LR]);
        m.step();
        m.memory.set_word(TOP - 4, 0x010F_0000);
        m.run(1);
        assert_eq!(m.cpu.xpsr(), if dsp { 0x010F_0000 } else { 1 << 24 });
    }
}

#[test]
fn the_priorities_of_the_calls_and_the_timer_stand_in_three_words() {
    let mut m = machine(&[NOP]);
    m.write(SHPR1, 0x0030_2010);
    m.write(SHPR2, 0x4000_0000);
    m.write(SHPR3, 0x7060_0050);
    let numbers = [4, 5, 6, 11, 12, 14, 15];
    let expected = [0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70];
    assert_eq!(numbers.map(|n| m.cpu.priority_of(n)), expected);
    assert_eq!([0, 2, 3].map(|n| m.cpu.priority_of(n)), [256, -2, -1]);
}

/// PRIMASK gives a program the priority 0. That is more urgent than every fault with a register for its priority, but a HardFault still begins.
#[test]
fn a_program_of_priority_0_still_has_a_hard_fault() {
    // The frame of the NMI cannot be written.
    let mut m = without_a_stack(&[NOP], ALL_FAULTS);
    m.cpu.primask = true;
    drive(&mut m, 0, true);
    assert_eq!(m.step(), Step::Exception(NMI));
    assert_eq!((next(&mut m), m.read(HFSR)), (HARD_FAULT.into(), 1 << 30));
    // A breakpoint without a debugger
    let mut m = machine(&[BKPT]);
    m.cpu.primask = true;
    assert_eq!(m.step(), Step::Exception(HARD_FAULT));
    // A return to nowhere
    let mut m = inside(false, &[BX_R3], ALL_FAULTS);
    m.cpu.set_r(3, 0xFFFF_FFF0);
    m.cpu.primask = true;
    assert_eq!(m.step(), Step::Exception(HARD_FAULT));
    assert_eq!((m.read(CFSR), m.read(HFSR)), (1 << 18, 1 << 30));
    // CCR.BFHFNMIGN is for the priorities below 0.
    let mut m = machine(&[LOAD]);
    m.write(CCR, 1 << 8 | 1 << 9);
    (m.cpu.primask, m.cpu.low[1]) = (true, 0x4000_0000);
    assert_eq!(m.step(), Step::Exception(HARD_FAULT));
}

#[test]
fn the_beginning_and_the_end_of_an_exception_are_events() {
    let mut m = machine(&[WFE, WFE, NOP]);
    m.memory.put(handler(16), &[WFE, BX_LR]);
    drive(&mut m, 1, false);
    m.cpu.event = false;
    assert_eq!(m.step(), Step::Exception(16));
    drive(&mut m, 0, false);
    // Each of the two lets one WFE pass, and nothing is left for the second in the program.
    m.run(3);
    assert_eq!(
        (m.cpu.handler(), m.cpu.sleep(), m.cpu.pc()),
        (false, Sleep::Awake, START + 2)
    );
    m.run(1);
    assert_eq!(m.step(), Step::Asleep);
}

/// §B1.5.8, the last of the integrity checks: a HardFault is over with any return that is not the NMI's.
#[test]
fn a_return_from_elsewhere_ends_a_hard_fault_too() {
    let mut m = machine(&[UDF]);
    m.memory.put(handler(3), &[BX_LR]);
    m.memory.put(handler(2), &[BX_LR]);
    m.step();
    m.write(SHCSR, ALL_FAULTS);
    drive(&mut m, 0, true);
    assert_eq!(m.step(), Step::Exception(NMI));
    // The NMI goes back into the HardFault's program, but its frame says that this is the program of interrupt 0.
    let sp = m.cpu.r(13);
    m.memory.set_word(sp + 0x1C, 1 << 24 | 16);
    m.run(1);
    assert_eq!((m.cpu.xpsr() & 0x1FF, active(&m)), (16, vec![HARD_FAULT]));
    // Interrupt 0 is not active, so its return is wrong. With the HardFault still there, it would be the end.
    assert_eq!(m.step(), Step::Exception(USAGE_FAULT));
    assert_eq!(
        (active(&m), m.read(CFSR)),
        (vec![USAGE_FAULT], 1 << 18 | 1 << 16)
    );
}

#[test]
fn a_frame_is_read_and_put_back_with_the_rights_of_the_program_that_goes_on() {
    // Who may read or write the stack without privilege; the value for the return; the number in the frame; what CFSR shows
    let (nobody, read_only) = (1, 2);
    let (thread, handler_mode) = (0xFFFF_FFF9, 0xFFFF_FFF1);
    for (rights, value, number, npriv, status) in [
        (nobody, thread, 0, false, 0),
        (nobody, thread, 0, true, 1 << 3),
        (nobody, handler_mode, 16, true, 0),
        (read_only, thread, 0, true, 0),
        (read_only, thread, 5, false, 1 << 18),
        (read_only, thread, 5, true, 1 << 18 | 1 << 4),
        (read_only, handler_mode, 0, true, 1 << 18),
        (read_only, handler_mode, 0, false, 1 << 18),
    ] {
        let mut m = inside(false, &[BX_R3], ALL_FAULTS);
        let sp = m.cpu.r(13);
        m.memory.set_word(sp + 0x1C, 1 << 24 | number);
        m.write(MPU + 8, 1 << 4);
        m.write(MPU + 12, 6 << 24 | 15 << 1 | 1);
        m.write(MPU + 8, RAM | 1 << 4 | 1);
        m.write(MPU + 12, rights << 24 | 15 << 1 | 1);
        m.write(MPU, 1);
        m.cpu.npriv = npriv;
        m.cpu.set_r(3, value);
        let step = m.step();
        assert_eq!(
            step == Step::Instruction,
            status == 0,
            "{rights} {value:#x} {npriv}"
        );
        assert_eq!(m.read(CFSR), status, "{rights} {value:#x} {npriv}");
    }
}

#[test]
fn a_frame_brings_back_the_state_of_the_program() {
    // The block of an IT, right behind it: 0b0000_0011 stands in three places of the status word.
    let mut m = machine(&[0xBF03, NOP, NOP, NOP, NOP]);
    m.memory.put(handler(16), &[BX_LR]);
    m.run(1);
    drive(&mut m, 1, false);
    assert_eq!((m.step(), m.cpu.it), (Step::Exception(16), 0));
    drive(&mut m, 0, false);
    m.run(1);
    assert_eq!(m.cpu.it, 0b11);
    // Bit 9 counts only with CCR.STKALIGN, and bit 0 of the address never does.
    for (aligns, gap) in [(0, 0), (1, 4)] {
        let mut m = inside(false, &[BX_LR], 0);
        m.write(CCR, aligns << 9);
        let sp = m.cpu.r(13);
        m.memory.set_word(sp + 0x18, START | 1);
        m.memory.set_word(sp + 0x1C, 1 << 24 | 1 << 9);
        m.run(1);
        assert_eq!((m.cpu.r(13), m.cpu.pc()), (sp + 0x20 + gap, START));
    }
    // Without the Thumb bit, the program is a fault with its next instruction.
    let mut m = inside(false, &[BX_LR], ALL_FAULTS);
    let sp = m.cpu.r(13);
    m.memory.set_word(sp + 0x1C, 0);
    m.run(1);
    assert_eq!(
        (m.step(), m.read(CFSR)),
        (Step::Exception(USAGE_FAULT), 1 << 17)
    );
}

#[test]
fn a_program_may_not_stand_where_devices_are() {
    let mut m = machine(&[]);
    m.write(SHCSR, ALL_FAULTS);
    m.cpu.pc = 0x4000_0000;
    // The default map forbids it before the bus is asked.
    assert_eq!((m.step(), m.read(CFSR)), (Step::Exception(MEM_MANAGE), 1));
}

/// What a chip asks before it says that nothing can come. The answers are what the next step does, in every state.
#[test]
fn whether_it_would_go_on() {
    const HERE: u16 = 0xE7FE; // B to itself
    let mut found = [[0; 2]; 2];
    let of = [3, 5, 2, 2, 2, 3, 5, 3];
    for mut n in 0..of.iter().product::<usize>() {
        let digits = of.map(|of| {
            let digit = n % of;
            n /= of;
            digit
        });
        let [sleep, mask, enabled, sends, event, lockup, active, waits] = digits;
        let state = |more: Option<u8>| {
            let mut m = Machine::new(M4, &[HERE]);
            let cpu = &mut m.cpu;
            cpu.sleep = [Sleep::Awake, Sleep::Event, Sleep::Interrupt][sleep];
            cpu.primask = mask == 1;
            cpu.faultmask = mask == 2;
            cpu.basepri = [0, 0, 0, 0x20, 0x60][mask];
            cpu.enabled.set(20, enabled == 1);
            cpu.scr = [0, SEV_ON_PEND][sends];
            cpu.event = event == 1;
            // One that is locked up does not sleep.
            cpu.lockup = [None, Some(-1), Some(-2)][if sleep == 0 { lockup } else { 0 }];
            if let Some(number) =
                [None, Some(NMI), Some(HARD_FAULT), Some(21), Some(PEND_SV)][active]
            {
                cpu.active.set(number, true);
            }
            for (number, priority) in [(20, 0x20), (21, 0x40), (SYS_TICK, 0x60), (PEND_SV, 0x20)] {
                cpu.priority[usize::from(number)] = priority;
            }
            if let Some(number) = [None, Some(SYS_TICK), Some(20)][waits] {
                cpu.pending.set(number, true);
            }
            if let Some(number) = more {
                cpu.pend(number);
            }
            m
        };
        let goes_on = |more: Option<u8>| {
            let mut m = state(more);
            let slept = m.cpu.sleep != Sleep::Awake;
            match m.step() {
                Step::Exception(_) => true,
                Step::Instruction => slept,
                _ => false,
            }
        };
        let m = state(None);
        let is_called = goes_on(None);
        assert_eq!(m.cpu.is_called(), is_called, "{digits:?}");
        for number in [NMI, PEND_SV, SYS_TICK, 20, 21] {
            // One that is pending already comes no second time.
            if m.cpu.pending.has(number) {
                continue;
            }
            let would = m.cpu.would_go_on(number);
            assert_eq!(
                is_called || would,
                goes_on(Some(number)),
                "{number} {digits:?}"
            );
            found[usize::from(is_called)][usize::from(would)] += 1;
        }
    }
    assert!(found.as_flattened().iter().all(|n| *n > 500), "{found:?}");
}
