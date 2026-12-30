//! The beginning and the end of exceptions, their order, and what happens when one of them fails.

use super::*;
use crate::testing::{handler, Machine, M0P, RAM, START, TOP};
use crate::Options;

const NOP: u16 = 0xBF00;
const BX_LR: u16 = 0x4770;
const SVC: u16 = 0xDF07;
const WFE: u16 = 0xBF20;
const WFI: u16 = 0xBF30;
const SEV: u16 = 0xBF40;
const UDF: u16 = 0xDE00;
const CPSID: u16 = 0xB672;
const CPSIE: u16 = 0xB662;

const ENABLE: u32 = 0xE000_E100;
const PEND: u32 = 0xE000_E200;
const PRIORITY: u32 = 0xE000_E400;
const ICSR: u32 = 0xE000_ED04;
const SCR: u32 = 0xE000_ED10;

/// A machine whose external interrupts are all switched on.
fn machine(code: &[u16]) -> Machine {
    let mut m = Machine::new(M0P, code);
    m.write(ENABLE, u32::MAX);
    m.memory.accesses.clear();
    m
}

fn frame(m: &mut Machine, sp: u32) -> [u32; 8] {
    std::array::from_fn(|i| m.memory.word(sp + 4 * i as u32))
}

#[test]
fn a_reset_takes_the_stack_and_the_start_from_the_table() {
    let mut m = machine(&[NOP]);
    m.cpu.set_r(3, 7);
    m.cpu.set_apsr(u32::MAX);
    m.write(PEND, 1);
    m.write(PRIORITY, 0x40);
    m.write(ICSR, 1 << 28);
    m.step();
    assert!(m.cpu.handler());
    m.memory.set_word(0, TOP - 0x101);
    m.cpu.reset(&mut m.memory).unwrap();
    let mut expected = [0; 17];
    (expected[13], expected[14], expected[15], expected[16]) =
        (TOP - 0x104, u32::MAX, START, 1 << 24);
    assert_eq!(m.state(), expected);
    assert_eq!(
        (
            m.cpu.cycles(),
            m.read(ENABLE),
            m.read(PRIORITY),
            m.read(ICSR)
        ),
        (0, 0, 0, 0)
    );
    assert_eq!(m.cpu.stacks(), [TOP - 0x104, 0]);
    // A line that is up at the reset interrupts as soon as it may; the NMI does at once.
    m.cpu.drive(0b1010, true);
    m.cpu.reset(&mut m.memory).unwrap();
    assert_eq!((m.read(PEND), m.step()), (0b1010, Step::Exception(2)));
    m.cpu.drive(0b1010, true);
    assert_eq!(m.read(ICSR) >> 31, 0);
    // Without a table there is no program.
    for broken in [0, 4] {
        m.memory.broken = Some(broken);
        m.cpu.reset(&mut m.memory).unwrap();
        assert_eq!(
            (m.cpu.locked_up(), m.cpu.pc(), m.step()),
            (true, 0xFFFF_FFFE, Step::LockedUp)
        );
    }
}

#[test]
fn an_exception_leaves_a_frame_and_its_return_takes_it_back() {
    // From the main stack and from the process stack, at both alignments of 8 bytes.
    for process in [false, true] {
        for (shift, below) in [(0, 0), (4, 0), (0, 8), (4, 8)] {
            let mut m = machine(&[NOP, NOP]);
            let top = if process { RAM + 0x5000 } else { TOP } - shift - below;
            if process {
                m.cpu.sp[1] = top;
                m.cpu.spsel = true;
            } else {
                m.cpu.sp[0] = top;
            }
            for n in 0..13 {
                m.cpu.set_r(n, 0x100 + n);
            }
            m.cpu.set_r(14, 0x1234);
            m.cpu.set_apsr(0xA000_0000);
            m.run(1);
            let before = m.state();
            m.cpu.drive(1 << 3, false);
            assert_eq!(m.step(), Step::Exception(19));
            let sp = top - 0x20 - shift;
            assert_eq!(
                frame(&mut m, sp),
                [
                    0x100,
                    0x101,
                    0x102,
                    0x103,
                    0x10C,
                    0x1234,
                    START + 2,
                    0xA100_0000 | shift << 7
                ]
            );
            assert_eq!(
                (m.cpu.pc(), m.cpu.r(14)),
                (handler(19), if process { 0xFFFF_FFFD } else { 0xFFFF_FFF9 })
            );
            assert_eq!(m.cpu.xpsr() & 0x3F, 19);
            assert_eq!(m.cpu.r(13), if process { TOP } else { sp });
            assert_eq!(m.cpu.cost(), 15);
            // Its program changes what it likes, and the frame brings it back.
            for n in [0, 1, 2, 3, 12] {
                m.cpu.set_r(n, 0);
            }
            m.cpu.set_apsr(0);
            m.cpu.drive(0, false);
            m.memory.put(handler(19), &[BX_LR]);
            m.run(1);
            assert_eq!(m.state(), before);
            assert_eq!(m.cpu.stacks()[usize::from(process)], top);
        }
    }
}

#[test]
fn the_more_urgent_exception_begins_first_and_interrupts_the_others() {
    let mut m = machine(&[NOP; 4]);
    // Interrupts 0 to 3 have the priorities 3, 1, 1, 2; PendSV has 1 and the SVC 0.
    m.write(PRIORITY, 0x8040_40C0);
    m.write(0xE000_ED20, 1 << 22);
    m.write(PEND, 0b1111);
    assert_eq!(m.read(ICSR) >> 12 & 0x1FF, 17);
    assert_eq!(m.step(), Step::Exception(17)); // the lowest number among equals
    assert_eq!(
        (m.cpu.execution_priority(), m.step()),
        (1, Step::Instruction)
    );
    m.write(ICSR, 1 << 28);
    m.run(1); // PendSV is no more urgent than what runs
    m.write(0xE000_ED20, 0);
    assert_eq!(m.step(), Step::Exception(14));
    assert_eq!(m.cpu.r(14), 0xFFFF_FFF1);
    m.write(ICSR, 1 << 31);
    assert_eq!(m.step(), Step::Exception(2));
    assert_eq!(
        (m.cpu.execution_priority(), m.read(ICSR) >> 12 & 0x1FF),
        (-2, 18)
    );
    // Back through all of them: the next one that waits begins where another ends, without a new frame.
    let sp = m.cpu.r(13);
    for n in [2, 14, 17, 18, 19, 16] {
        m.memory.put(handler(n), &[BX_LR]);
        m.memory.put(handler(n) + 2, &[BX_LR, BX_LR]);
    }
    assert_eq!((m.step(), m.cpu.r(13)), (Step::Instruction, sp + 0x20)); // PendSV goes on
    let rest: Vec<Step> = (0..4)
        .map(|_| {
            let s = m.step();
            if s == Step::Instruction {
                m.step()
            } else {
                s
            }
        })
        .collect();
    assert_eq!(
        rest.iter()
            .filter_map(|s| if let Step::Exception(n) = s {
                Some(*n)
            } else {
                None
            })
            .collect::<Vec<_>>(),
        [18, 19, 16]
    );
}

#[test]
fn one_exception_after_another_needs_no_new_frame() {
    let mut m = machine(&[NOP, NOP]);
    m.write(PEND, 0b11);
    assert_eq!(m.step(), Step::Exception(16));
    let sp = m.cpu.r(13);
    m.memory.put(handler(16), &[0x2063, 0x4718]); // MOVS r0, #99; BX r3
    m.run(1);
    (m.cpu.low[3], m.cpu.lr) = (0xFFFF_FFF9, 0);
    m.memory.accesses.clear();
    assert_eq!(m.step(), Step::Exception(17));
    // Only the table was read; the registers are those that the first program left.
    assert_eq!(m.memory.accesses, [(false, 4, 4 * 17)]);
    assert_eq!(
        (m.cpu.r(13), m.cpu.r(14), m.cpu.r(0), m.cpu.pc()),
        (sp, 0xFFFF_FFF9, 99, handler(17))
    );
    // Our choice where the manuals say nothing: a word of a frame takes a cycle, here 2 for the BX and 15 - 8 for the beginning,
    // and then 2 for the BX and 8 for the frame.
    assert_eq!(m.cpu.cost(), 2 + 7);
    m.memory.put(handler(17), &[BX_LR]);
    m.run(1);
    assert_eq!(m.cpu.cost(), 2 + 8);
    assert_eq!((m.cpu.r(13), m.cpu.r(0), m.cpu.pc()), (TOP, 0, START));
}

#[test]
fn a_masked_interrupt_waits_and_a_fault_does_not() {
    let mut m = machine(&[CPSID, NOP, UDF, NOP]);
    m.cpu.drive(1, false);
    m.cpu.drive(0, false);
    m.cpu.enabled = 0;
    m.run(1); // it is switched off
    m.cpu.enabled = 1;
    m.run(1); // and masked
    assert_eq!((m.cpu.execution_priority(), m.read(ICSR) >> 23 & 1), (0, 0));
    assert_eq!(m.step(), Step::Exception(3));
    m.memory.put(handler(3), &[CPSIE, NOP]);
    m.run(2); // a HardFault is more urgent than any interrupt
    m.memory.set_word(m.cpu.r(13) + 0x18, START + 6);
    m.memory.put(handler(3) + 4, &[BX_LR]);
    assert_eq!(m.step(), Step::Exception(16));
}

#[test]
fn a_supervisor_call_goes_on_behind_itself() {
    let mut m = machine(&[SVC, NOP]);
    assert_eq!(m.step(), Step::Exception(11));
    let sp = m.cpu.r(13);
    assert_eq!(m.memory.word(sp + 0x18), START + 2);
    // From a program that is as urgent as the call: a HardFault, which goes on behind it too.
    m.memory.put(handler(11), &[SVC]);
    assert_eq!(m.step(), Step::Exception(3));
    let sp = m.cpu.r(13);
    assert_eq!(
        (
            m.memory.word(sp + 0x18),
            m.memory.word(sp + 0x1C) & 0x3F,
            m.cpu.r(14)
        ),
        (handler(11) + 2, 11, 0xFFFF_FFF1)
    );
    // From the HardFault's own program nothing helps.
    m.memory.put(handler(3), &[SVC]);
    assert_eq!(
        (m.step(), m.step(), m.cpu.pc()),
        (Step::LockedUp, Step::LockedUp, 0xFFFF_FFFE)
    );
    // While interrupts are masked, the call cannot begin either.
    let mut m = machine(&[CPSID, SVC]);
    m.run(1);
    assert_eq!(m.step(), Step::Exception(3));
}

#[test]
fn a_processor_that_is_locked_up_hears_the_nmi_alone() {
    let mut m = machine(&[UDF]);
    m.memory.put(handler(3), &[UDF]);
    assert_eq!((m.step(), m.step()), (Step::Exception(3), Step::LockedUp));
    m.cpu.drive(u32::MAX, false);
    assert_eq!(m.step(), Step::LockedUp);
    m.cpu.drive(u32::MAX, true);
    assert_eq!(m.step(), Step::Exception(2));
    let sp = m.cpu.r(13);
    assert_eq!(
        (m.memory.word(sp + 0x18), m.memory.word(sp + 0x1C) & 0x3F),
        (0xFFFF_FFFE, 3)
    );
    // It goes back to the same place, and there is still nothing to run.
    m.memory.put(handler(2), &[BX_LR]);
    m.run(1);
    assert_eq!((m.cpu.pc(), m.step()), (0xFFFF_FFFE, Step::LockedUp));
    // Locked up in the NMI's own program: only a reset helps.
    let mut m = machine(&[NOP]);
    m.cpu.drive(0, true);
    m.memory.put(handler(2), &[UDF]);
    assert_eq!((m.step(), m.step()), (Step::Exception(2), Step::LockedUp));
    m.cpu.drive(0, false);
    m.cpu.drive(0, true);
    assert_eq!((m.step(), m.step()), (Step::LockedUp, Step::LockedUp));
    m.cpu.reset(&mut m.memory).unwrap();
    assert!(!m.cpu.locked_up());
}

#[test]
fn a_frame_that_cannot_be_written_makes_a_hard_fault_first() {
    let mut m = machine(&[NOP, NOP]);
    m.cpu.sp[1] = 0x3000_0000;
    m.cpu.spsel = true;
    m.cpu.drive(1, false);
    assert_eq!(m.step(), Step::Exception(3));
    assert_eq!(
        (m.cpu.r(14), m.cpu.r(13), m.cpu.stacks()[1]),
        (0xFFFF_FFFD, TOP, 0x2FFF_FFE0)
    );
    // The interrupt waits for its turn.
    assert_eq!(m.read(ICSR) >> 12 & 0x1FF, 16);
    // The NMI is more urgent than the HardFault that it causes.
    let mut m = machine(&[NOP]);
    m.cpu.sp[1] = 0x3000_0000;
    m.cpu.spsel = true;
    m.cpu.drive(0, true);
    assert_eq!(
        (m.step(), m.step()),
        (Step::Exception(2), Step::Instruction)
    );
    assert_eq!(m.read(ICSR) >> 12 & 0x1FF, 3);
    // A call waits for its turn too.
    let mut m = machine(&[SVC]);
    m.cpu.sp[1] = 0x3000_0000;
    m.cpu.spsel = true;
    assert_eq!(
        (m.step(), m.read(0xE000_ED24)),
        (Step::Exception(3), 1 << 15)
    );
    // Out of the most urgent program that is no fault's, a HardFault can still begin.
    let mut m = machine(&[SVC]);
    m.memory.put(handler(11), &[UDF]);
    assert_eq!(
        (m.step(), m.cpu.execution_priority()),
        (Step::Exception(11), 0)
    );
    m.cpu.sp[0] = 0x3000_0000;
    assert_eq!(m.step(), Step::Exception(3));
    // Out of a HardFault's program there is no way on.
    let mut m = machine(&[UDF]);
    m.step();
    m.cpu.sp[0] = 0x3000_0000;
    m.cpu.drive(0, true);
    assert_eq!(
        (m.step(), m.cpu.locked_up(), m.cpu.pc()),
        (Step::LockedUp, true, 0xFFFF_FFFE)
    );
}

#[test]
fn a_table_that_cannot_be_read_makes_a_hard_fault_or_the_end() {
    let mut m = machine(&[NOP]);
    m.memory.broken = Some(4 * 16);
    m.cpu.drive(1, false);
    assert_eq!(m.step(), Step::Exception(3));
    assert_eq!(
        (m.cpu.r(14), m.read(ICSR) >> 12 & 0x1FF, m.cpu.active),
        (0xFFFF_FFF9, 16, 1 << 3)
    );
    for (broken, code, nmi) in [(12, UDF, false), (8, NOP, true)] {
        let mut m = machine(&[code]);
        m.memory.broken = Some(broken);
        m.cpu.drive(0, nmi);
        assert_eq!((m.step(), m.cpu.locked_up()), (Step::LockedUp, true));
    }
}

/// In the program of interrupt 0, which came out of a program on the main or on the process stack.
fn inside(process: bool, code: &[u16]) -> Machine {
    let mut m = machine(&[NOP]);
    m.cpu.sp[1] = RAM + 0x5000;
    m.cpu.spsel = process;
    m.write(PEND, 1);
    m.memory.put(handler(16), code);
    assert_eq!(m.step(), Step::Exception(16));
    m
}

#[test]
fn a_return_that_does_not_fit_is_a_hard_fault() {
    // No such value; back into another exception, though none is there; bits that are not all ones
    for value in [
        0xFFFF_FFF0,
        0xFFFF_FFFB,
        0xFFFF_FFF1,
        0xF000_0009,
        0xFFFF_FF99,
    ] {
        let mut m = inside(false, &[0x4718]); // BX r3
        let sp = m.cpu.r(13);
        m.cpu.primask = value & 1 == 0;
        m.cpu.set_r(3, value);
        assert_eq!(m.step(), Step::Exception(3), "{value:#x}");
        // The interrupt has ended, and its frame is still there.
        assert_eq!(
            (m.cpu.r(14), m.cpu.r(13), m.cpu.active),
            (value, sp, 1 << 3),
            "{value:#x}"
        );
    }
    // To Thread mode while another exception is active
    let mut m = inside(false, &[SVC]);
    m.write(PRIORITY, 0xC0);
    m.memory.put(handler(11), &[BX_LR]);
    assert_eq!(m.step(), Step::Exception(11));
    m.cpu.set_r(14, 0xFFFF_FFF9);
    assert_eq!(
        (m.step(), m.cpu.active),
        (Step::Exception(3), 1 << 3 | 1 << 16)
    );
    // Outside of every exception, such a value is an address, at which nothing can run.
    let mut m = machine(&[BX_LR]);
    m.cpu.set_r(14, 0xFFFF_FFF9);
    m.run(1);
    assert_eq!((m.cpu.pc(), m.step()), (0xFFFF_FFF8, Step::Exception(3)));
}

#[test]
fn a_frame_whose_number_does_not_fit_goes_back_and_makes_a_hard_fault() {
    // Also while interrupts are masked: a HardFault is more urgent still.
    for masked in [false, true] {
        let mut m = inside(false, &[0x4718]); // BX r3
        let sp = m.cpu.r(13);
        m.cpu.primask = masked;
        m.cpu.set_r(3, 0xFFFF_FFF9);
        m.cpu.set_r(14, 0);
        m.memory.set_word(sp, 0x55);
        m.memory.set_word(sp + 0x18, START + 1);
        m.memory.set_word(sp + 0x1C, 0x0100_0405);
        m.memory.accesses.clear();
        assert_eq!(m.step(), Step::Exception(3));
        assert_eq!(
            (m.cpu.r(0), m.cpu.r(13), m.cpu.r(14)),
            (0x55, sp, 0xFFFF_FFF9)
        );
        assert_eq!(
            (m.memory.word(sp + 0x18), m.memory.word(sp + 0x1C)),
            (START, 0x0100_0005)
        );
        let words = |writes: bool| (0..8).map(move |i| (writes, 4, sp + 4 * i));
        let expected: Vec<_> = words(false)
            .chain(words(true))
            .chain([(false, 4, 12)])
            .collect();
        assert_eq!(m.memory.accesses, expected);
    }
    // Back into an exception that is not active
    let mut m = inside(false, &[SVC]);
    m.write(PRIORITY, 0xC0);
    m.memory.put(handler(11), &[BX_LR]);
    m.step();
    let sp = m.cpu.r(13);
    m.memory.set_word(sp + 0x1C, 0x0100_0011);
    assert_eq!(m.step(), Step::Exception(3));
    // Without privilege, the number in the frame does not count.
    let mut m = inside(true, &[BX_LR]);
    m.cpu.npriv = true;
    m.memory.set_word(RAM + 0x5000 - 4, 0x0100_0005);
    m.run(1);
    assert_eq!((m.cpu.xpsr() & 0x3F, m.cpu.pc()), (0, START));
}

#[test]
fn a_frame_that_cannot_be_read_is_a_hard_fault_on_one_stack_and_the_end_on_the_other() {
    for word in 0..8 {
        let mut m = inside(true, &[BX_LR]);
        let before = m.state();
        m.memory.broken = Some(RAM + 0x5000 - 0x20 + 4 * word);
        assert_eq!((m.step(), m.cpu.r(14)), (Step::Exception(3), 0xFFFF_FFFD));
        assert_eq!(
            (m.state()[..14].to_vec(), m.cpu.stacks()[1]),
            (before[..14].to_vec(), RAM + 0x5000 - 0x20)
        );
        let mut m = inside(false, &[BX_LR]);
        m.memory.broken = Some(TOP - 0x20 + 4 * word);
        assert_eq!(
            (m.step(), m.cpu.locked_up(), m.cpu.pc()),
            (Step::LockedUp, true, 0xFFFF_FFFE)
        );
        assert_eq!((m.cpu.xpsr() & 0x3F, m.cpu.active), (3, 1 << 3));
        m.memory.broken = None;
        m.cpu.pend(1 << 3);
        assert_eq!(m.step(), Step::LockedUp);
        m.cpu.drive(1, true);
        assert_eq!(m.step(), Step::Exception(2));
    }
}

#[test]
fn the_lowest_bit_of_the_way_back_does_not_count() {
    let mut m = inside(false, &[BX_LR]);
    m.memory.set_word(TOP - 8, START + 0x11);
    m.run(1);
    assert_eq!(m.cpu.pc(), START + 0x10);
    // The Thumb bit does: without it, nothing can run there.
    let mut m = inside(false, &[BX_LR]);
    m.memory.set_word(TOP - 4, 0);
    m.run(1);
    assert_eq!((m.cpu.pc(), m.step()), (START, Step::Exception(3)));
}

#[test]
fn a_line_that_stays_up_interrupts_again() {
    let mut m = machine(&[NOP; 10]);
    for n in [16, 19] {
        m.memory.put(handler(n), &[BX_LR]);
        m.cpu.drive(1 << (n - 16), false);
        for _ in 0..3 {
            assert_eq!(m.step(), Step::Exception(n as u8));
        }
        m.cpu.drive(0, false);
        m.run(3);
    }
    // A pulse counts once, also while its own program runs.
    m.cpu.drive(1, false);
    m.cpu.drive(0, false);
    assert_eq!(m.step(), Step::Exception(16));
    m.cpu.drive(1, false);
    m.cpu.drive(0, false);
    assert_eq!(
        (m.step(), m.step(), m.step()),
        (Step::Exception(16), Step::Instruction, Step::Instruction)
    );
    // An interrupt that the processor has not is none.
    m.cpu.drive(1 << 26, false);
    assert_eq!(m.read(PEND), 0);
    let mut m = Machine::new(
        Options {
            interrupts: 32,
            ..M0P
        },
        &[NOP],
    );
    m.cpu.drive(u32::MAX, false);
    m.write(ENABLE, u32::MAX);
    assert_eq!((m.read(PEND), m.read(ENABLE)), (u32::MAX, u32::MAX));
    // The NMI counts when its line rises, not while it is up.
    let mut m = machine(&[NOP; 4]);
    m.memory.put(handler(2), &[BX_LR]);
    m.cpu.drive(0, true);
    m.cpu.drive(0, true);
    assert_eq!(
        (m.step(), m.step(), m.step()),
        (Step::Exception(2), Step::Instruction, Step::Instruction)
    );
    m.cpu.drive(0, true);
    m.run(1);
    m.cpu.drive(0, false);
    m.cpu.drive(0, true);
    assert_eq!(m.step(), Step::Exception(2));
}

#[test]
fn a_priority_that_no_register_holds() {
    let m = machine(&[]);
    assert_eq!([0, 1, 2, 3].map(|n| m.cpu.priority_of(n)), [4, -3, -2, -1]);
}

#[test]
fn an_interrupt_ends_the_wait_for_one_also_when_it_is_masked() {
    let mut m = machine(&[WFI, NOP]);
    m.run(1);
    assert_eq!(m.step(), Step::Asleep);
    m.cpu.drive(1, false);
    assert_eq!(
        (m.step(), m.memory.word(TOP - 8)),
        (Step::Exception(16), START + 2)
    );
    // Masked: the program goes on, and the interrupt waits.
    let mut m = machine(&[CPSID, WFI, NOP, NOP]);
    m.run(2);
    assert_eq!(m.step(), Step::Asleep);
    m.cpu.drive(1, false);
    m.run(2);
    assert_eq!((m.cpu.sleep(), m.cpu.pc()), (Sleep::Awake, START + 8));
    // One that is switched off, or not more urgent than what runs, changes nothing.
    let mut m = inside(false, &[WFI, NOP]);
    m.run(1);
    m.write(ENABLE + 0x80, 1 << 2);
    m.cpu.drive(0b110, false);
    assert_eq!(m.step(), Step::Asleep);
}

#[test]
fn an_event_ends_the_wait_for_one_and_is_used_up() {
    // SEV before the wait counts; the second wait sleeps.
    let mut m = machine(&[SEV, WFE, WFE, NOP]);
    m.run(3);
    assert_eq!(
        (m.step(), m.cpu.take_event_sent(), m.cpu.take_event_sent()),
        (Step::Asleep, true, false)
    );
    m.cpu.send_in_event();
    m.run(1);
    assert_eq!(m.cpu.sleep(), Sleep::Awake);
    // A masked interrupt is an event only if SCR says so, and only when it begins to wait.
    for on_pend in [false, true] {
        let mut m = machine(&[CPSID, WFE, WFE, NOP]);
        m.write(SCR, u32::from(on_pend) << 4);
        m.cpu.enabled = 0;
        m.run(2);
        assert_eq!(m.step(), Step::Asleep);
        m.cpu.drive(1, false);
        if on_pend {
            m.run(1);
            m.cpu.drive(0, false);
            m.cpu.drive(1, false);
        }
        assert_eq!(m.step(), Step::Asleep);
    }
    // The beginning and the end of an exception are events.
    let mut m = machine(&[WFE, WFE, WFE]);
    m.memory.put(handler(16), &[WFE, BX_LR]);
    m.run(1);
    m.write(PEND, 1);
    assert_eq!(m.step(), Step::Exception(16));
    m.run(2);
    m.run(2);
    assert_eq!((m.cpu.pc(), m.step()), (START + 6, Step::Asleep));
}

#[test]
fn a_processor_may_sleep_whenever_an_exception_has_ended() {
    let mut m = machine(&[NOP; 4]);
    m.write(SCR, 1 << 1);
    m.memory.put(handler(16), &[BX_LR]);
    m.write(PEND, 1);
    assert_eq!(
        (m.step(), m.step(), m.step()),
        (Step::Exception(16), Step::Instruction, Step::Asleep)
    );
    m.write(PEND, 1);
    assert_eq!(
        (m.step(), m.step(), m.step()),
        (Step::Exception(16), Step::Instruction, Step::Asleep)
    );
    assert_eq!(m.cpu.pc(), START);
}

#[test]
fn an_exception_makes_the_main_stack_the_one_in_use() {
    let mut m = inside(true, &[0xF380, 0x8814, 0xF3EF, 0x8114, BX_LR]); // MSR CONTROL, r0; MRS r1, CONTROL
    m.cpu.set_r(0, 3);
    m.run(2);
    // Its program may take the privilege from the others, but not choose its stack.
    assert_eq!((m.cpu.r(1), m.cpu.r(13)), (1, TOP));
    m.cpu.drive(0, false);
    m.run(1);
    assert_eq!((m.cpu.r(13), m.cpu.privileged()), (RAM + 0x5000, false));
    // A processor without levels of privilege has none to take.
    let mut m = Machine::new(
        Options {
            unprivileged: false,
            ..M0P
        },
        &[0xF380, 0x8814, 0xF3EF, 0x8114],
    );
    m.cpu.set_r(0, 3);
    m.run(2);
    assert_eq!((m.cpu.r(1), m.cpu.privileged()), (2, true));
}

/// What a chip asks before it says that nothing can come. The answers are what the next step does, in every state.
#[test]
fn whether_it_would_go_on() {
    const HERE: u16 = 0xE7FE; // B to itself
    let mut found = [[0; 2]; 2];
    let states = (0..3 * 2 * 2 * 2 * 2 * 3 * 5 * 3).map(|mut n| {
        std::array::from_fn::<usize, 8, _>(|i| {
            let of = [3, 2, 2, 2, 2, 3, 5, 3][i];
            let digit = n % of;
            n /= of;
            digit
        })
    });
    for [sleep, masked, enabled, sends, event, lockup, active, waits] in states {
        let state = |more: u64| {
            let mut m = machine(&[HERE]);
            let cpu = &mut m.cpu;
            cpu.sleep = [Sleep::Awake, Sleep::Event, Sleep::Interrupt][sleep];
            cpu.primask = masked == 1;
            cpu.enabled = [0, 1 << 4][enabled];
            cpu.scr = [0, SEV_ON_PEND][sends];
            cpu.event = event == 1;
            // One that is locked up does not sleep.
            cpu.lockup = [None, Some(-1), Some(-2)][if sleep == 0 { lockup } else { 0 }];
            cpu.active = [0, 1 << NMI, 1 << HARD_FAULT, 1 << 21, 1 << PEND_SV][active];
            cpu.priority[21] = 2;
            cpu.priority[20] = 1;
            cpu.priority[usize::from(SYS_TICK)] = 3;
            cpu.priority[usize::from(PEND_SV)] = 1;
            cpu.pending = [0, 1 << SYS_TICK, 1 << 20][waits];
            cpu.pend(more);
            m
        };
        let goes_on = |more: u64| {
            let mut m = state(more);
            let slept = m.cpu.sleep != Sleep::Awake;
            match m.step() {
                Step::Exception(_) => true,
                Step::Instruction => slept,
                _ => false,
            }
        };
        let m = state(0);
        let is_called = goes_on(0);
        let why = [sleep, masked, enabled, sends, event, lockup, active, waits];
        assert_eq!(m.cpu.is_called(), is_called, "{why:?}");
        for number in [NMI, PEND_SV, SYS_TICK, 20, 21] {
            // One that is pending already comes no second time.
            if m.cpu.pending >> number & 1 != 0 {
                continue;
            }
            let would = m.cpu.would_go_on(number);
            assert_eq!(is_called || would, goes_on(1 << number), "{number} {why:?}");
            found[usize::from(is_called)][usize::from(would)] += 1;
        }
    }
    assert!(found.as_flattened().iter().all(|n| *n > 500), "{found:?}");
}
