//! The core's own interrupt controller and `pmpcfgm0`, reached as a program reaches them. The controller's rules by
//! themselves have their tests beside `crate::xh3irq`.

use super::*;
use crate::interrupts::wake_pending;
use crate::xh3irq::{MEICONTEXT, MEIEA, MEIFA, MEINEXT, MEIPA, MEIPRA};

const PMPCFGM0: u16 = 0xBD0;
const MSLEEP: u16 = 0xBF0;
const EXTERNAL: u64 = 0x8000_000B;

/// One of the six instructions: `funct3` 1 to 3 with a register, 5 to 7 with an immediate.
fn access(address: u16, funct3: u32, rd: u32, rs1: u32) -> u32 {
    u32::from(address) << 20 | rs1 << 15 | funct3 << 12 | rd << 7 | 0x73
}

/// Runs one such instruction on `address`, with `value` in x6, and gives what x5 has then.
fn reg(hart: &mut ArchitecturalState, address: u16, funct3: u32, value: u64) -> u64 {
    let pc = hart.pc();
    hart.set_pc(BASE);
    hart.write_x(6, value);
    run(hart, &mut Memory::with(&[access(address, funct3, 5, 6)]), 1);
    assert_eq!(hart.pc(), BASE + 4);
    hart.set_pc(pc);
    hart.read_x(5)
}

/// The register's value, read by an instruction that writes nothing.
fn seen(hart: &mut ArchitecturalState, address: u16) -> u64 {
    let pc = hart.pc();
    hart.set_pc(BASE);
    run(hart, &mut Memory::with(&[access(address, 2, 5, 0)]), 1);
    hart.set_pc(pc);
    hart.read_x(5)
}

/// Line 20 enabled with priority 3, and machine mode open to external interrupts.
fn ready() -> ArchitecturalState {
    let mut h = hart();
    reg(&mut h, MEIEA, 1, 0x0010_0001);
    reg(&mut h, MEIPRA, 1, 0x0003_0005);
    csr_write(&mut h, MIE, 1 << 11).unwrap();
    csr_write(&mut h, MSTATUS, 1 << 3).unwrap();
    h
}

fn lines(hart: &mut ArchitecturalState, external_lines: u64) {
    hart.drive(Inputs {
        external_lines,
        ..Inputs::default()
    });
}

#[test]
fn six_instructions_reach_a_window() {
    let mut h = hart();
    assert_eq!(reg(&mut h, MEIEA, 1, 0x00FF_0002), 0);
    assert_eq!(reg(&mut h, MEIEA, 2, 0x0100_0002), 0x00FF_0000);
    assert_eq!(reg(&mut h, MEIEA, 3, 0x000F_0002), 0x01FF_0000);
    assert_eq!(seen(&mut h, MEIEA), 0, "nothing written: window 0");
    // With an immediate, the number itself is the window: x2 holds something else.
    h.write_x(2, 0xFFFF_0003);
    for (funct3, old, new) in [
        (6, 0x01F0_0000, 0x01F0_0000),
        (7, 0x01F0_0000, 0x01F0_0000),
        (5, 0x01F0_0000, 0),
    ] {
        h.set_pc(BASE);
        run(&mut h, &mut Memory::with(&[access(MEIEA, funct3, 5, 2)]), 1);
        assert_eq!(h.read_x(5), old, "{funct3}");
        assert_eq!(reg(&mut h, MEIEA, 2, 2), new, "{funct3}");
    }
    // An immediate of 0 writes nothing for a set, and is a write of 0 for csrrwi.
    reg(&mut h, MEIEA, 1, 0xFFFF_0000);
    for (funct3, left) in [(6, 0xFFFF_0000), (7, 0xFFFF_0000), (5, 0)] {
        h.set_pc(BASE);
        run(&mut h, &mut Memory::with(&[access(MEIEA, funct3, 5, 0)]), 1);
        assert_eq!(h.read_x(5), 0xFFFF_0000);
        assert_eq!(seen(&mut h, MEIEA), left, "{funct3}");
    }
}

#[test]
fn the_numbers_of_the_registers_and_the_smallest_immediate_count() {
    let mut h = hart();
    h.write_x(7, 0x00FF_0002);
    h.write_x(6, 0xFFFF_0000);
    run(
        &mut h,
        &mut Memory::with(&[access(MEIEA, 1, 0, 7), access(MEIEA, 6, 9, 2)]),
        2,
    );
    assert_eq!(h.read_x(9), 0x00FF_0000, "x7 was written and not x6");
    // An immediate of 1 is a write, and tells the context that no line is to be served.
    h.set_pc(BASE);
    run(&mut h, &mut Memory::with(&[access(MEINEXT, 6, 9, 1)]), 1);
    assert_eq!(seen(&mut h, MEICONTEXT), 16 << 16 | 1 << 15);
}

#[test]
fn user_mode_reads_a_counter_as_before() {
    let mut h = user();
    h.set_mode(PrivilegeMode::M);
    csr_write(&mut h, 0x306, 1).unwrap();
    csr_write(&mut h, MCYCLE, 41).unwrap();
    h.set_mode(PrivilegeMode::U);
    run(&mut h, &mut Memory::with(&[access(0xC00, 2, 5, 0)]), 1);
    assert_eq!((h.pc(), h.read_x(5)), (BASE + 4, 41));
}

#[test]
fn user_mode_reaches_none_of_its_registers() {
    for address in [MEIEA, MEIPA, MEIFA, MEIPRA, MEINEXT, MEICONTEXT] {
        for funct3 in 1..4 {
            let mut h = user();
            h.write_x(5, 77);
            let word = access(address, funct3, 5, 6);
            assert_eq!(trap(&mut h, &mut Memory::with(&[word])), (2, BASE));
            assert_eq!(h.read_x(5), 77);
            assert_eq!(h, {
                let mut same = user();
                same.write_x(5, 77);
                trap(&mut same, &mut Memory::with(&[0]));
                same
            });
        }
    }
}

#[test]
fn a_line_interrupts_and_the_return_gives_its_priority_back() {
    let mut h = ready();
    h.drive(Inputs {
        machine_external: true,
        ..Inputs::default()
    });
    run(&mut h, &mut Memory::with(&[0x13]), 1);
    assert_eq!(h.pc(), BASE + 4, "the hart's own controller decides alone");
    lines(&mut h, 1 << 20);
    assert_eq!(get(&h, 0x344), 1 << 11);
    run(&mut h, &mut Memory::with(&[]), 1);
    assert_eq!((h.pc(), get(&h, MCAUSE)), (HANDLER, EXTERNAL));
    assert_eq!(get(&h, MEPC), BASE + 4);
    assert_eq!(seen(&mut h, MEICONTEXT), 4 << 16 | 1 << 15 | 1);
    assert_eq!(get(&h, 0x344), 0, "priority 3 does not interrupt itself");
    assert_eq!(seen(&mut h, MEINEXT), 20 << 2);
    lines(&mut h, 0);
    h.set_pc(BASE);
    run(&mut h, &mut Memory::with(&[word("mret", &[])]), 1);
    assert_eq!(h.pc(), BASE + 4);
    assert_eq!(seen(&mut h, MEICONTEXT), 1 << 15);
}

#[test]
fn another_trap_keeps_the_priorities_for_its_own_return() {
    // An illegal instruction, and the timer's interrupt.
    for timer in [false, true] {
        let mut h = hart();
        reg(&mut h, MEICONTEXT, 1, 5 << 24 | 9 << 16 | 1);
        if timer {
            csr_write(&mut h, MIE, 1 << 7).unwrap();
            csr_write(&mut h, MSTATUS, 1 << 3).unwrap();
            h.drive(Inputs {
                machine_timer: true,
                ..Inputs::default()
            });
        }
        h.set_pc(BASE);
        run(&mut h, &mut Memory::with(&[0]), 1);
        assert_eq!(h.pc(), HANDLER);
        h.drive(Inputs::default());
        assert_eq!(seen(&mut h, MEICONTEXT), 5 << 24 | 9 << 16);
        h.set_pc(BASE);
        run(&mut h, &mut Memory::with(&[word("mret", &[])]), 1);
        assert_eq!(seen(&mut h, MEICONTEXT), 5 << 24 | 9 << 16);
    }
}

#[test]
fn a_sleeping_hart_wakes_for_a_line_that_may_interrupt() {
    let mut h = ready();
    csr_write(&mut h, MSTATUS, 0).unwrap();
    lines(&mut h, 1 << 21);
    assert!(!wake_pending(&h), "line 21 is not enabled");
    lines(&mut h, 1 << 20);
    assert!(wake_pending(&h));
    reg(&mut h, MEICONTEXT, 1, 4 << 16);
    assert!(!wake_pending(&h), "its priority is 3");
}

#[test]
fn only_a_read_of_meinext_ends_the_force() {
    for (funct3, rd, left) in [(1, 0, 0x0010_0000), (1, 1, 0), (1, 5, 0), (2, 0, 0)] {
        let mut h = ready();
        csr_write(&mut h, MSTATUS, 0).unwrap();
        reg(&mut h, MEIFA, 1, 0x0010_0001);
        h.set_pc(BASE);
        h.write_x(6, 0);
        run(
            &mut h,
            &mut Memory::with(&[access(MEINEXT, funct3, rd, 6)]),
            1,
        );
        assert_eq!(reg(&mut h, MEIPA, 2, 1), left, "{funct3} {rd}");
    }
}

#[test]
fn the_context_clears_and_restores_two_enables_of_mie() {
    let mut h = hart();
    csr_write(&mut h, MIE, 0x888).unwrap();
    assert_eq!(reg(&mut h, MEICONTEXT, 2, 2), 1 << 15 | 0b1100);
    assert_eq!(get(&h, MIE), 0x800);
    reg(&mut h, MEICONTEXT, 1, 0b0100);
    assert_eq!(get(&h, MIE), 0x808);
}

#[test]
fn a_region_binds_machine_mode_without_a_lock() {
    let mut h = hart();
    // Region 1 is the 32 bytes at BASE + 0x100 and may only be read; region 2 is the 32 bytes behind it, with no right.
    for n in 1..3 {
        csr_write(
            &mut h,
            PMPADDR0 + n,
            (BASE + 0xE0 + 0x20 * u64::from(n)) >> 2 | 3,
        )
        .unwrap();
    }
    csr_write(&mut h, PMPCFG0, (ON | R) << 8 | ON << 16).unwrap();
    let rights = |h: &ArchitecturalState, offset| {
        [Load, Store, Fetch].map(|kind| permits(h, BASE + offset, 4, kind))
    };
    assert_eq!(
        (rights(&h, 0x100), rights(&h, 0x120)),
        ([true; 3], [true; 3])
    );
    csr_write(&mut h, PMPCFGM0, 1 << 1).unwrap();
    assert_eq!(rights(&h, 0x100), [true, false, false]);
    assert_eq!(rights(&h, 0x120), [true; 3], "region 2 is not named");
    assert_eq!(rights(&h, 0x140), [true; 3], "machine mode has the rest");
    csr_write(&mut h, PMPCFGM0, 1).unwrap();
    csr_write(&mut h, PMPADDR0, (BASE + 0x140) >> 2 | 3).unwrap();
    csr_write(&mut h, PMPCFG0, (ON | R) << 8 | ON << 16 | ON | X).unwrap();
    assert_eq!(rights(&h, 0x140), [false, false, true], "region 0 alone");
    assert_eq!(rights(&h, 0x100), [true; 3]);
    csr_write(&mut h, PMPCFGM0, 1 << 1).unwrap();
    // It is no lock.
    csr_write(&mut h, PMPCFG0, 0).unwrap();
    assert_eq!(get(&h, PMPCFG0), 0);
    assert_eq!(rights(&h, 0x100), [true; 3]);
}

#[test]
fn two_registers_keep_their_bits() {
    for (address, bits) in [(PMPCFGM0, 0xFFFF), (MSLEEP, 7)] {
        let mut h = hart();
        assert_eq!(get(&h, address), 0);
        csr_write(&mut h, address, 0xFFFF_FFFF).unwrap();
        assert_eq!(get(&h, address), bits);
    }
}
