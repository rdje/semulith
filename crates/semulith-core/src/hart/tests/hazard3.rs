//! The Hazard3 of the RP2350 run through the shared evaluator: what it has beyond the E31, and what it does otherwise.
//! The expected values are worked out here from the specifications' words; `RP2350-DS` is the chip's data sheet.

use super::{Memory, BASE};
use crate::definition_hazard3::{FIELDS, INSNS};
use crate::exec_rv64gc::{step, StepRv64gc};
use crate::inputs::Inputs;
use crate::pmp::permits;
use crate::privilege::{csr_read, csr_write, PrivilegeMode};
use crate::state_hazard3::ArchitecturalState;
use crate::translation::AccessKind::{self, Atomic, Fetch, Load, Store};

mod controller;

const HANDLER: u64 = BASE + 0x400;
const STACK: u64 = BASE + 0x800;

const MSTATUS: u16 = 0x300;
const MIE: u16 = 0x304;
const MTVEC: u16 = 0x305;
const MCOUNTINHIBIT: u16 = 0x320;
const MEPC: u16 = 0x341;
const MCAUSE: u16 = 0x342;
const MTVAL: u16 = 0x343;
const PMPCFG0: u16 = 0x3A0;
const PMPADDR0: u16 = 0x3B0;
const MCYCLE: u16 = 0xB00;
const MINSTRET: u16 = 0xB02;

/// The three rights in this core's order (erratum RP2350-E6), the one mode of address that it has, and the lock.
const X: u64 = 1;
const W: u64 = 2;
const R: u64 = 4;
const ON: u64 = 3 << 3;
const LOCK: u64 = 1 << 7;

/// The word of an instruction with these values in its fields.
fn word(name: &str, fields: &[(&str, u32)]) -> u32 {
    let insn = INSNS.iter().find(|i| i.name == name).expect(name);
    assert_eq!(insn.operands.len(), fields.len(), "the fields of {name}");
    fields.iter().fold(insn.value, |word, (field, value)| {
        assert!(insn.operands.contains(field), "{name} has no {field}");
        let place = FIELDS.iter().find(|f| f.name == *field).expect(field);
        assert!(*value < 1 << (place.hi - place.lo + 1));
        word | value << place.lo
    })
}

fn hart() -> ArchitecturalState {
    let mut hart = ArchitecturalState::zeroed_at(BASE);
    csr_write(&mut hart, MTVEC, HANDLER).unwrap();
    hart
}

/// A hart in user mode that may do everything everywhere.
fn user() -> ArchitecturalState {
    let mut hart = hart();
    csr_write(&mut hart, PMPADDR0 + 7, 0x3FFF_FFFF).unwrap();
    csr_write(&mut hart, PMPCFG0 + 1, (ON | R | W | X) << 24).unwrap();
    hart.set_mode(PrivilegeMode::U);
    hart
}

fn run(hart: &mut ArchitecturalState, memory: &mut Memory, steps: usize) {
    for _ in 0..steps {
        assert_eq!(step(hart, memory), StepRv64gc::Executed);
    }
}

fn get(hart: &ArchitecturalState, address: u16) -> u64 {
    csr_read(hart, address).unwrap()
}

/// (mcause, mepc) after one step that must trap to the handler.
fn trap(hart: &mut ArchitecturalState, memory: &mut Memory) -> (u64, u64) {
    run(hart, memory, 1);
    assert_eq!((hart.pc(), hart.mode()), (HANDLER, PrivilegeMode::M));
    (get(hart, MCAUSE), get(hart, MEPC))
}

/// What stands in the 32-bit words of memory from `from` to before `to`.
fn words(memory: &Memory, from: u64, to: u64) -> Vec<u64> {
    let step = |a| memory.read(a, 4).unwrap();
    (from..to).step_by(4).map(step).collect()
}

// ---- the registers after reset and what they keep ----------------------------------------------

#[test]
fn the_registers_start_with_the_data_sheets_values() {
    let hart = ArchitecturalState::zeroed_at(BASE);
    for (address, value) in [
        (0x301, 0x4090_1105),
        (0xF11, 0x493),
        (0xF12, 0x1B),
        (0xF13, 0x86FC_4E3F),
        (0xF14, 0),
        (0xF15, 0),
        (MSTATUS, 0x1800),
        (MIE, 0),
        (MTVEC, 0x7FFC),
        (MCOUNTINHIBIT, 5),
        (0x306, 0),
        (0x3A2, 0x001F_1F1F),
        (0x3B8, 0x01FF_FFFF),
        (0x3B9, 0x13FF_FFFF),
        (0x3BA, 0x35FF_FFFF),
    ] {
        assert_eq!(get(&hart, address), value, "{address:#x}");
    }
}

#[test]
fn a_register_keeps_the_bits_that_it_has() {
    let ones = 0xFFFF_FFFF;
    for (address, written, kept) in [
        (MSTATUS, ones, 0x0022_1888),
        (MIE, ones, 0x888),
        (MTVEC, ones, 0xFFFF_FFFD),
        (MTVEC, 2, 0),
        (MEPC, ones, 0xFFFF_FFFE),
        (MCAUSE, ones, 0x8000_000F),
        (MCOUNTINHIBIT, ones, 5),
        (0x306, ones, 7),
        (0x301, 0, 0x4090_1105),
        (0x3A2, 0, 0x001F_1F1F),
        (0x3B8, 0, 0x01FF_FFFF),
        // no top-of-range and no four-byte mode: both switch the region off
        (PMPCFG0, 0x0810_1F00 | 0x07, 0x0000_1F07),
        (PMPADDR0, ones, 0x3FFF_FFF8),
        (MTVAL, ones, 0),
        (0x30A, ones, 0),
        (0x310, ones, 0),
        (0x31A, ones, 0),
        (0x323, ones, 0),
        (0x33F, ones, 0),
        (0xB03, ones, 0),
        (0xB9F, ones, 0),
        (0x3A3, ones, 0),
        (0x3BB, ones, 0),
        (0x3BF, ones, 0),
    ] {
        let mut hart = ArchitecturalState::zeroed_at(BASE);
        csr_write(&mut hart, address, written).unwrap();
        assert_eq!(get(&hart, address), kept, "{address:#x} after {written:#x}");
    }
}

#[test]
fn the_previous_mode_is_rounded_to_the_nearest_that_exists() {
    let mut hart = hart();
    for (written, kept) in [(0, 0), (1, 0), (2, 3), (3, 3)] {
        csr_write(&mut hart, MSTATUS, written << 11).unwrap();
        assert_eq!(get(&hart, MSTATUS), kept << 11);
    }
}

#[test]
fn a_register_that_is_not_in_the_data_sheets_list_is_an_illegal_instruction() {
    // Delegation belongs to supervisor mode, the time is not in the core, and user mode has no event counters.
    let absent = [
        0x100, 0x302, 0x303, 0x3C0, 0x747, 0xC01, 0xC03, 0xC81, 0xC83,
    ];
    // Those of its breakpoints are not modelled yet, and those of debug mode are for a debugger.
    let not_yet = [0x7A0, 0x7A2, 0x7B0, 0xBFF];
    for address in absent.into_iter().chain(not_yet) {
        let mut hart = hart();
        assert!(csr_read(&hart, address).is_err(), "{address:#x}");
        let csrr = word("csrrs", &[("rd", 5), ("rs1", 0), ("csr", address.into())]);
        assert_eq!(trap(&mut hart, &mut Memory::with(&[csrr])), (2, BASE));
    }
}

// ---- the counters ------------------------------------------------------------------------------

#[test]
fn both_counters_stand_still_until_software_lets_them_run() {
    const NOP: u32 = 0x0000_0013;
    let write = |v| {
        word(
            "csrrwi",
            &[("rd", 0), ("zimm5", v), ("csr", MCOUNTINHIBIT.into())],
        )
    };
    let mut hart = hart();
    let memory = &mut Memory::with(&[NOP, NOP, write(4), NOP, NOP, write(1), NOP, write(5), NOP]);
    let mut seen = Vec::new();
    for _ in 0..9 {
        run(&mut hart, memory, 1);
        seen.push((get(&hart, MCYCLE), get(&hart, MINSTRET)));
    }
    // The instruction that starts a counter is not counted, and the one that stops it is.
    assert_eq!(
        seen,
        [
            (0, 0),
            (0, 0),
            (0, 0),
            (1, 0),
            (2, 0),
            (3, 0),
            (3, 1),
            (3, 2),
            (3, 2)
        ]
    );
}

#[test]
fn a_trap_and_an_interrupt_count_as_the_register_says() {
    for (stopped, cycles) in [(0, 2), (1, 0)] {
        let mut hart = hart();
        csr_write(&mut hart, MCOUNTINHIBIT, stopped).unwrap();
        let ecall = word("ecall", &[]);
        assert_eq!(trap(&mut hart, &mut Memory::with(&[ecall])), (11, BASE));
        hart.drive(Inputs {
            machine_timer: true,
            ..Inputs::default()
        });
        csr_write(&mut hart, MIE, 1 << 7).unwrap();
        csr_write(&mut hart, MSTATUS, 1 << 3).unwrap();
        assert_eq!(
            trap(&mut hart, &mut Memory::with(&[ecall])),
            (0x8000_0007, HANDLER)
        );
        assert_eq!((get(&hart, MCYCLE), get(&hart, MINSTRET)), (cycles, 0));
    }
}

// ---- traps -------------------------------------------------------------------------------------

#[test]
fn a_trap_leaves_no_value_and_knows_an_address_that_is_no_multiple_of_4() {
    let load = word("lw", &[("rd", 5), ("rs1", 6), ("imm12", 0)]);
    let nop = word("c.nop", &[("c_nzimm6hi", 0), ("c_nzimm6lo", 0)]);
    let mut memory = Memory::with(&[nop | load << 16, load >> 16]);
    let mut hart = hart();
    hart.write_x(6, 0x1000_0002);
    run(&mut hart, &mut memory, 1);
    assert_eq!(trap(&mut hart, &mut memory), (4, BASE + 2));
    assert_eq!(get(&hart, MTVAL), 0);
}

#[test]
fn user_mode_obeys_the_global_interrupt_enable_here() {
    // Erratum RP2350-E7. The architecture lets a machine-mode interrupt come in user mode whatever mstatus.MIE holds.
    for (enable, mode, comes) in [
        (0, PrivilegeMode::U, false),
        (1, PrivilegeMode::U, true),
        (0, PrivilegeMode::M, false),
        (1, PrivilegeMode::M, true),
    ] {
        let mut hart = user();
        csr_write_as_machine(&mut hart, MSTATUS, enable << 3);
        csr_write_as_machine(&mut hart, MIE, 1 << 3);
        hart.set_mode(mode);
        hart.drive(Inputs {
            machine_software: true,
            ..Inputs::default()
        });
        run(&mut hart, &mut Memory::with(&[0x13]), 1);
        assert_eq!(hart.pc() == HANDLER, comes, "{enable} in {mode:?}");
    }
}

fn csr_write_as_machine(hart: &mut ArchitecturalState, address: u16, value: u64) {
    let mode = hart.mode();
    hart.set_mode(PrivilegeMode::M);
    csr_write(hart, address, value).unwrap();
    hart.set_mode(mode);
}

#[test]
fn user_mode_can_wait_unless_machine_mode_forbids_it() {
    let wfi = word("wfi", &[]);
    let mut waiting = user();
    run(&mut waiting, &mut Memory::with(&[wfi]), 1);
    assert_eq!((waiting.pc(), waiting.mode()), (BASE + 4, PrivilegeMode::U));
    // It goes no further, until an interrupt is pending and enabled; user mode does not take it here.
    run(&mut waiting, &mut Memory::with(&[wfi, 0x13]), 3);
    assert_eq!(waiting.pc(), BASE + 4);
    csr_write_as_machine(&mut waiting, MIE, 1 << 7);
    waiting.drive(Inputs {
        machine_timer: true,
        ..Inputs::default()
    });
    run(&mut waiting, &mut Memory::with(&[wfi, 0x13]), 1);
    assert_eq!((waiting.pc(), waiting.mode()), (BASE + 8, PrivilegeMode::U));

    let mut refused = user();
    csr_write_as_machine(&mut refused, MSTATUS, 1 << 21);
    assert_eq!(trap(&mut refused, &mut Memory::with(&[wfi])), (2, BASE));

    let mut machine = hart();
    csr_write(&mut machine, MSTATUS, 1 << 21).unwrap();
    run(&mut machine, &mut Memory::with(&[wfi]), 1);
    assert_eq!(machine.pc(), BASE + 4);
}

// ---- the protection of memory ------------------------------------------------------------------

/// A hart in user mode with these regions: (region, configuration, address register).
fn protected(regions: &[(u16, u64, u64)]) -> ArchitecturalState {
    let mut hart = hart();
    for &(n, config, address) in regions {
        csr_write(&mut hart, PMPADDR0 + n, address).unwrap();
        let (register, shift) = (PMPCFG0 + n / 4, 8 * (n % 4));
        let old = get(&hart, register) & !(0xFF << shift);
        csr_write(&mut hart, register, old | config << shift).unwrap();
    }
    hart.set_mode(PrivilegeMode::U);
    hart
}

#[test]
fn a_region_has_32_bytes_at_least() {
    let at = BASE >> 2;
    // Whatever the lowest two bits say, the region covers its 32 bytes; the third makes it 64.
    for (low, bytes) in [
        (0b000, 32),
        (0b001, 32),
        (0b010, 32),
        (0b011, 32),
        (0b111, 64),
    ] {
        let hart = protected(&[(0, ON | R, at | low)]);
        let covered: Vec<u64> = (BASE - 64..BASE + 128)
            .filter(|a| permits(&hart, *a, 1, Load))
            .collect();
        assert_eq!(
            covered,
            (BASE..BASE + bytes).collect::<Vec<_>>(),
            "{low:#b}"
        );
    }
}

#[test]
fn the_lowest_bits_of_a_regions_address_show_its_mode() {
    let mut hart = hart();
    csr_write(&mut hart, PMPADDR0, 0x2000_0004).unwrap();
    let mut seen = Vec::new();
    for config in [0, ON, 0] {
        csr_write(&mut hart, PMPCFG0, config).unwrap();
        seen.push(get(&hart, PMPADDR0));
    }
    // Bit 2 is not seen while the region is off, and is still there when it is on again.
    assert_eq!(seen, [0x2000_0000, 0x2000_0007, 0x2000_0000]);
    // No other register has such bits.
    csr_write(&mut hart, MEPC, 0x6).unwrap();
    assert_eq!(get(&hart, MEPC), 6);
}

#[test]
fn each_right_opens_its_own_kind_of_access() {
    let allowed = |config: u64| -> Vec<AccessKind> {
        let hart = protected(&[(0, ON | config, BASE >> 2 | 0xFF)]);
        [Fetch, Load, Store, Atomic]
            .into_iter()
            .filter(|kind| permits(&hart, BASE, 4, *kind))
            .collect()
    };
    assert_eq!(allowed(X), [Fetch]);
    assert_eq!(allowed(W), [Store]);
    assert_eq!(allowed(R), [Load]);
    assert_eq!(allowed(R | W), [Load, Store, Atomic]);
    assert_eq!(allowed(0), []);
}

#[test]
fn an_instruction_across_two_regions_is_refused_unless_a_lower_one_holds_it_all() {
    let (first, second) = (ON | R | W | X, ON | R | W | X);
    let (at, next) = (BASE >> 2, (BASE + 32) >> 2);
    let nop = word("c.nop", &[("c_nzimm6hi", 0), ("c_nzimm6lo", 0)]);
    let mut memory = Memory::with(&[0x13; 16]);
    memory.bytes[30..34].copy_from_slice(&0x13_u32.to_le_bytes());
    let start = |regions: &[(u16, u64, u64)], pc| {
        let mut hart = protected(regions);
        hart.set_pc(pc);
        hart
    };
    let split = [(1, first, at), (2, second, next)];
    let mut refused = start(&split, BASE + 30);
    csr_write_as_machine(&mut refused, MCOUNTINHIBIT, 0);
    assert_eq!(trap(&mut refused, &mut memory), (1, BASE + 30));
    // The time of the refused fetch passes, and no instruction has completed.
    assert_eq!((get(&refused, MCYCLE), get(&refused, MINSTRET)), (1, 0));
    let mut whole = start(&[(0, first, at | 0xFF), split[0], split[1]], BASE + 30);
    run(&mut whole, &mut memory, 1);
    assert_eq!(whole.pc(), BASE + 34);
    // Sixteen bits, or 32 inside one region, are no such case.
    memory.bytes[30..32].copy_from_slice(&nop.to_le_bytes()[..2]);
    let mut short = start(&split, BASE + 26);
    memory.bytes[26..30].copy_from_slice(&0x13_u32.to_le_bytes());
    run(&mut short, &mut memory, 2);
    assert_eq!(short.pc(), BASE + 32);
    // Nor is an instruction whose last byte is the region's last.
    memory.bytes[28..32].copy_from_slice(&0x13_u32.to_le_bytes());
    let mut last = start(&split[..1], BASE + 28);
    run(&mut last, &mut memory, 1);
    assert_eq!(last.pc(), BASE + 32);
}

#[test]
fn three_regions_are_fixed_and_the_free_ones_go_before_them() {
    let hart = protected(&[]);
    for (from, to) in [
        (0, 0x1000_0000_u64),
        (0x4000_0000, 0x6000_0000),
        (0xD000_0000, 0xE000_0000),
    ] {
        for kind in [Fetch, Load, Store, Atomic] {
            assert!(permits(&hart, from, 4, kind) && permits(&hart, to - 4, 4, kind));
            assert!(
                !permits(&hart, to, 4, kind)
                    && !permits(&hart, from.wrapping_sub(4) as u32 as u64, 4, kind)
            );
        }
    }
    let closed = protected(&[(7, ON, 0x4000_0000 >> 2 | 0xFF)]);
    assert!(!permits(&closed, 0x4000_0000, 4, Load) && permits(&closed, 0x4000_0800, 4, Load));
}

#[test]
fn a_locked_region_binds_machine_mode_and_cannot_be_changed() {
    let mut hart = protected(&[(1, LOCK | ON | R, BASE >> 2)]);
    hart.set_mode(PrivilegeMode::M);
    assert!(permits(&hart, BASE, 4, Load) && !permits(&hart, BASE, 4, Store));
    assert!(permits(&hart, BASE + 32, 4, Store));
    csr_write(&mut hart, PMPCFG0, 0).unwrap();
    csr_write(&mut hart, PMPADDR0 + 1, 0).unwrap();
    assert_eq!(get(&hart, PMPCFG0), (LOCK | ON | R) << 8);
    assert_eq!(get(&hart, PMPADDR0 + 1), BASE >> 2 | 3);
}

// ---- the instructions of its own ---------------------------------------------------------------

#[test]
fn a_field_of_1_to_8_bits_is_cut_out_at_any_place() {
    for value in [0xFFFF_FFFF_u32, 0x8000_0001, 0x1234_5678, 0xDEAD_BEEF] {
        for size in 0..8 {
            // Every seventh place under Miri, which is far slower (`CI-RECOVERY.7`).
            for shift in (0..32).step_by(if cfg!(miri) { 7 } else { 1 }) {
                let expected = u64::from(value >> shift) & ((2 << size) - 1);
                let by_word = word(
                    "h3.bextmi",
                    &[("rd", 5), ("rs1", 6), ("shamtw", shift), ("h3_size", size)],
                );
                let by_register = word(
                    "h3.bextm",
                    &[("rd", 5), ("rs1", 6), ("rs2", 7), ("h3_size", size)],
                );
                for word in [by_word, by_register] {
                    let mut hart = hart();
                    hart.write_x(6, value.into());
                    // Only the lowest five bits of the amount count.
                    hart.write_x(7, u64::from(shift | 0xABCD_EF00 | 0xE0));
                    run(&mut hart, &mut Memory::with(&[word]), 1);
                    assert_eq!(hart.read_x(5), expected, "{value:#x} >> {shift}, {size}");
                }
            }
        }
    }
}

#[test]
fn a_reserved_bit_makes_it_no_instruction() {
    let good = word(
        "h3.bextmi",
        &[("rd", 5), ("rs1", 6), ("shamtw", 1), ("h3_size", 1)],
    );
    for bit in [25, 29, 30, 31, 12, 13] {
        let word = good | 1 << bit;
        let refused = StepRv64gc::ReservedDecode { at: BASE, word };
        assert_eq!(
            step(&mut hart(), &mut Memory::with(&[word])),
            refused,
            "{bit}"
        );
    }
}

// ---- lists of registers ------------------------------------------------------------------------

/// The registers of each list number, the lowest first (RVI-ZC §28.1.13): ra, then s0, s1 and so on to s11.
fn list(number: u32) -> Vec<u8> {
    let all = [1, 8, 9, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27];
    // There is no list with s10 and without s11, so the last one is a register longer.
    all[..if number == 15 {
        13
    } else {
        number as usize - 3
    }]
        .to_vec()
}

fn frame(number: u32, more: u32) -> u64 {
    let bytes = 4 * list(number).len() as u64;
    bytes.next_multiple_of(16) + 16 * u64::from(more)
}

fn of_list(name: &str, number: u32, more: u32) -> u32 {
    word(name, &[("c_rlist", number), ("c_spimm", more)])
}

#[test]
fn a_push_stores_its_registers_below_the_stack_and_moves_it() {
    for number in 4..16 {
        for more in 0..4 {
            let mut hart = hart();
            (1..32).for_each(|n| hart.write_x(n, 0x1000 + u64::from(n)));
            hart.write_x(2, STACK);
            let mut memory = Memory::with(&[of_list("cm.push", number, more)]);
            run(&mut hart, &mut memory, 1);
            assert_eq!(
                (hart.pc(), hart.read_x(2)),
                (BASE + 2, STACK - frame(number, more))
            );
            let stored: Vec<u64> = list(number)
                .iter()
                .map(|n| 0x1000 + u64::from(*n))
                .collect();
            let from = STACK - 4 * stored.len() as u64;
            assert_eq!(words(&memory, from, STACK), stored, "{number}");
            assert_eq!(words(&memory, from - 64, from), [0; 16]);
            assert_eq!(words(&memory, STACK, STACK + 64), [0; 16]);
        }
    }
}

#[test]
fn a_pop_loads_them_from_the_top_of_its_frame() {
    for name in ["cm.pop", "cm.popret", "cm.popretz"] {
        for number in 4..16 {
            for more in 0..4 {
                let mut hart = hart();
                (1..32).for_each(|n| hart.write_x(n, u64::from(n)));
                hart.write_x(2, STACK);
                let mut memory = Memory::with(&[of_list(name, number, more)]);
                let registers = list(number);
                let top = STACK + frame(number, more);
                for (i, n) in registers.iter().enumerate() {
                    // An odd return address: the jump clears the lowest bit.
                    let at = (top - BASE) as usize - 4 * (registers.len() - i);
                    memory.bytes[at..at + 4]
                        .copy_from_slice(&(0x2001 + 16 * u32::from(*n)).to_le_bytes());
                }
                run(&mut hart, &mut memory, 1);
                for n in 1..32 {
                    let expected = match n {
                        2 => top,
                        10 if name == "cm.popretz" => 0,
                        n if registers.contains(&n) => 0x2001 + 16 * u64::from(n),
                        n => u64::from(n),
                    };
                    assert_eq!(
                        hart.read_x(n),
                        expected,
                        "x{n} after {name} {number} {more}"
                    );
                }
                let next = if name == "cm.pop" { BASE + 2 } else { 0x2010 };
                assert_eq!(hart.pc(), next, "{name}");
            }
        }
    }
}

#[test]
fn a_fault_in_a_list_leaves_the_stack_pointer_and_what_was_done_before_it() {
    // The first 32 bytes above BASE + 0x700 are closed to user mode; lists reach down into them.
    let closed = BASE + 0x700;
    let hart = || {
        let mut hart = user();
        csr_write_as_machine(&mut hart, PMPADDR0, closed >> 2);
        csr_write_as_machine(&mut hart, PMPCFG0, ON | X);
        (1..32).for_each(|n| hart.write_x(n, 0x1000 + u64::from(n)));
        hart
    };
    let start = closed + 40;
    let mut pushing = hart();
    pushing.write_x(2, start);
    let mut memory = Memory::with(&[of_list("cm.push", 9, 0)]);
    assert_eq!(trap(&mut pushing, &mut memory), (7, BASE));
    assert_eq!(pushing.read_x(2), start);
    // s4 and s3 are above the closed bytes; the next one is not stored.
    assert_eq!(
        words(&memory, closed, start),
        [0, 0, 0, 0, 0, 0, 0, 0, 0x1013, 0x1014]
    );

    let mut popping = hart();
    popping.write_x(2, start - frame(9, 0));
    for (i, byte) in memory.bytes[0x700..0x728].iter_mut().enumerate() {
        *byte = i as u8;
    }
    memory.bytes[..2].copy_from_slice(&of_list("cm.popretz", 9, 0).to_le_bytes()[..2]);
    assert_eq!(trap(&mut popping, &mut memory), (5, BASE));
    let (s4, s3, s2) = (popping.read_x(20), popping.read_x(19), popping.read_x(18));
    assert_eq!((s4, s3, s2), (0x2726_2524, 0x2322_2120, 0x1012));
    assert_eq!(
        (popping.read_x(2), popping.read_x(10)),
        (start - 32, 0x100A)
    );
    // The handler opens the bytes, and the same instruction runs again from its start.
    csr_write(&mut popping, PMPCFG0, 0).unwrap();
    popping.set_pc(BASE);
    popping.set_mode(PrivilegeMode::U);
    run(&mut popping, &mut memory, 1);
    assert_eq!((popping.read_x(2), popping.read_x(10)), (start, 0));
    assert_eq!(
        (popping.read_x(18), popping.pc()),
        (0x1F1E_1D1C, 0x1312_1110)
    );
}

#[test]
fn a_stack_that_is_no_multiple_of_4_is_a_misaligned_access() {
    for (name, cause) in [("cm.push", 6), ("cm.pop", 4)] {
        let mut hart = hart();
        hart.write_x(2, STACK + 2);
        assert_eq!(
            trap(&mut hart, &mut Memory::with(&[of_list(name, 5, 0)])),
            (cause, BASE)
        );
        assert_eq!(hart.read_x(2), STACK + 2);
    }
}

#[test]
fn a_misaligned_atomic_is_for_software_to_answer() {
    let add = [("rd", 5), ("rs1", 6), ("rs2", 7), ("aq", 0), ("rl", 0)];
    let mut hart = hart();
    hart.write_x(6, STACK + 2);
    let memory = &mut Memory::with(&[word("amoadd.w", &add)]);
    assert_eq!(trap(&mut hart, memory), (6, BASE));
}

#[test]
fn a_reserved_list_or_pair_is_an_illegal_instruction() {
    for name in ["cm.push", "cm.pop", "cm.popret", "cm.popretz"] {
        for number in 0..4 {
            let mut hart = hart();
            hart.write_x(2, STACK);
            let memory = &mut Memory::with(&[of_list(name, number, 0)]);
            assert_eq!(trap(&mut hart, memory), (2, BASE), "{name} {number}");
            assert_eq!(hart.read_x(2), STACK);
        }
    }
    for s in 0..8 {
        let same = word("cm.mvsa01", &[("c_sreg1", s), ("c_sreg2", s)]);
        assert_eq!(trap(&mut hart(), &mut Memory::with(&[same])), (2, BASE));
        let source = word("cm.mva01s", &[("c_sreg1", s), ("c_sreg2", s)]);
        let mut hart = hart();
        hart.write_x([8, 9, 18, 19, 20, 21, 22, 23][s as usize], 77);
        run(&mut hart, &mut Memory::with(&[source]), 1);
        assert_eq!((hart.read_x(10), hart.read_x(11)), (77, 77));
    }
}
