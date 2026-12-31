//! The E31 hart run through the shared evaluator: what a 32-bit hart without supervisor mode does otherwise than rv64gc.
//! The instruction words are LLVM's (`llvm-mc -triple=riscv32 -mattr=+m,+a,+c`).

use crate::env::{BoundaryError, Environment, Failure, Request, Response};
use crate::exec_rv64gc::{step, StepRv64gc};
use crate::hart::Hart as _;
use crate::inputs::Inputs;
use crate::privilege::{self, csr_read, csr_write, PrivilegeMode};
use crate::state_e31::ArchitecturalState;
use crate::state_rv64gc;

mod hazard3;

const BASE: u64 = 0x8000_0000;
const HANDLER: u64 = 0x8000_0400;

/// Memory from [`BASE`]; whether it takes an AMO and a reservation is the machine's affair (`SIFIVE-FE310-G002 §3.5`).
struct Memory {
    bytes: Vec<u8>,
    amo: bool,
    reservations: bool,
}

impl Memory {
    fn with(words: &[u32]) -> Self {
        let mut bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        bytes.resize(4096, 0);
        Self {
            bytes,
            amo: true,
            reservations: true,
        }
    }
    fn at(&self, address: u64, bytes: usize) -> Result<std::ops::Range<usize>, BoundaryError> {
        if !address.is_multiple_of(bytes as u64) {
            return Err(Failure::Misaligned.into());
        }
        let from = address
            .checked_sub(BASE)
            .map(|o| o as usize)
            .filter(|o| o + bytes <= self.bytes.len())
            .ok_or(Failure::AccessFault)?;
        Ok(from..from + bytes)
    }
    fn read(&self, address: u64, bytes: usize) -> Result<u64, BoundaryError> {
        let from = self.at(address, bytes)?;
        Ok(self.bytes[from]
            .iter()
            .rev()
            .fold(0, |v, b| v << 8 | u64::from(*b)))
    }
}

impl Environment for Memory {
    fn request(&mut self, request: Request) -> Result<Response, BoundaryError> {
        match request {
            Request::AtomicLoad { .. } if !self.amo => return Err(Failure::AccessFault.into()),
            Request::LoadReserved { .. } | Request::StorePermission { .. }
                if !self.reservations =>
            {
                return Err(Failure::AccessFault.into())
            }
            _ => {}
        }
        Ok(match request {
            Request::Fetch { addr } => Response::Fetch(self.read(addr, 4)? as u32),
            Request::FetchParcel { addr } => Response::FetchParcel(self.read(addr, 2)? as u16),
            Request::Load { width, addr }
            | Request::AtomicLoad { width, addr }
            | Request::LoadReserved { width, addr } => {
                Response::Load(self.read(addr, width.bits() as usize / 8)?)
            }
            Request::Store { width, addr, data } => {
                let range = self.at(addr, width.bits() as usize / 8)?;
                let n = range.len();
                self.bytes[range].copy_from_slice(&data.to_le_bytes()[..n]);
                Response::StoreDone
            }
            Request::StorePermission { width, addr } => {
                self.at(addr, width.bits() as usize / 8)?;
                Response::StorePermitted
            }
            Request::WalkAccess { .. } => panic!("a hart without translation walks no table"),
        })
    }
}

fn hart() -> ArchitecturalState {
    let mut hart = ArchitecturalState::zeroed_at(BASE);
    csr_write(&mut hart, 0x305, HANDLER).unwrap();
    hart
}

/// A hart in user mode, with one region that lets it reach the whole address space.
fn user() -> ArchitecturalState {
    let mut hart = hart();
    csr_write(&mut hart, 0x3B0, 0xFFFF_FFFF).unwrap();
    csr_write(&mut hart, 0x3A0, 0x1F).unwrap();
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

/// (mcause, mtval, mepc) after one step that must trap to the handler in M.
fn trap(hart: &mut ArchitecturalState, memory: &mut Memory) -> (u64, u64, u64) {
    run(hart, memory, 1);
    assert_eq!(
        (hart.pc(), hart.mode()),
        (HANDLER, PrivilegeMode::M),
        "the step did not trap"
    );
    (get(hart, 0x342), get(hart, 0x343), get(hart, 0x341))
}

/// x10 after the instruction `word` with these values in x11 and x12.
fn result(word: u32, a: u32, b: u32) -> u64 {
    let mut hart = hart();
    hart.write_x(11, u64::from(a));
    hart.write_x(12, u64::from(b));
    run(&mut hart, &mut Memory::with(&[word]), 1);
    assert_eq!(hart.pc(), BASE + 4, "{word:#010x} did not complete");
    hart.read_x(10)
}

#[test]
fn arithmetic_is_that_of_32_bits() {
    type Rule = fn(u32, u32) -> u32;
    let signed = |f: fn(i32, i32) -> i32, a: u32, b: u32| f(a as i32, b as i32) as u32;
    let table: [(u32, &str, Rule); 21] = [
        (0x00C5_8533, "add", |a, b| a.wrapping_add(b)),
        (0x40C5_8533, "sub", |a, b| a.wrapping_sub(b)),
        (0x00C5_9533, "sll", |a, b| a << (b & 31)),
        (0x00C5_D533, "srl", |a, b| a >> (b & 31)),
        (0x40C5_D533, "sra", |a, b| ((a as i32) >> (b & 31)) as u32),
        (0x00C5_A533, "slt", |a, b| {
            u32::from((a as i32) < (b as i32))
        }),
        (0x00C5_B533, "sltu", |a, b| u32::from(a < b)),
        (0xFFE5_A513, "slti -2", |a, _| u32::from((a as i32) < -2)),
        (0xFFE5_B513, "sltiu -2", |a, _| u32::from(a < 0xFFFF_FFFE)),
        (0x02C5_8533, "mul", |a, b| a.wrapping_mul(b)),
        (0x02C5_9533, "mulh", |a, b| {
            ((i64::from(a as i32) * i64::from(b as i32)) >> 32) as u32
        }),
        (0x02C5_A533, "mulhsu", |a, b| {
            ((i64::from(a as i32) * i64::from(b)) >> 32) as u32
        }),
        (0x02C5_B533, "mulhu", |a, b| {
            ((u64::from(a) * u64::from(b)) >> 32) as u32
        }),
        (0x02C5_D533, "divu", |a, b| {
            a.checked_div(b).unwrap_or(u32::MAX)
        }),
        (0x02C5_F533, "remu", |a, b| a.checked_rem(b).unwrap_or(a)),
        (0x41F5_D513, "srai 31", |a, _| ((a as i32) >> 31) as u32),
        (0x01F5_9513, "slli 31", |a, _| a << 31),
        (0x8000_0537, "lui", |_, _| 0x8000_0000),
        (0x8000_0517, "auipc", |_, _| 0),
        (0x02C5_C533, "div", |a, b| {
            if b == 0 {
                u32::MAX
            } else {
                (a as i32).wrapping_div(b as i32) as u32
            }
        }),
        (0x02C5_E533, "rem", |a, b| {
            if b == 0 {
                a
            } else {
                (a as i32).wrapping_rem(b as i32) as u32
            }
        }),
    ];
    assert_eq!(
        signed(i32::wrapping_div, 0x8000_0000, u32::MAX),
        0x8000_0000
    );
    let values = [
        0,
        1,
        2,
        31,
        32,
        33,
        0x7FFF_FFFF,
        0x8000_0000,
        0x8000_0001,
        0xFFFF_FFFE,
        0xFFFF_FFFF,
        0x1234_5678,
        0xDEAD_BEEF,
    ];
    // Every pair of the values; under Miri, which is far slower (`CI-RECOVERY.7`), a quarter of them, with each value on both sides.
    let one_in = if cfg!(miri) { 4 } else { 1 };
    for (word, name, rule) in table {
        for (n, a) in values.into_iter().enumerate() {
            for b in values.into_iter().skip(n % one_in).step_by(one_in) {
                let expected = u64::from(rule(a, b));
                assert_eq!(result(word, a, b), expected, "{name} {a:#x}, {b:#x}");
            }
        }
    }
}

#[test]
fn a_branch_compares_as_its_name_says() {
    type Rule = fn(u32, u32) -> bool;
    // each word is `b.. a1, a2, .+8`
    let table: [(u32, &str, Rule); 6] = [
        (0x00C5_8463, "beq", |a, b| a == b),
        (0x00C5_9463, "bne", |a, b| a != b),
        (0x00C5_C463, "blt", |a, b| (a as i32) < (b as i32)),
        (0x00C5_D463, "bge", |a, b| (a as i32) >= (b as i32)),
        (0x00C5_E463, "bltu", |a, b| a < b),
        (0x00C5_F463, "bgeu", |a, b| a >= b),
    ];
    let values = [0, 1, 0x7FFF_FFFF, 0x8000_0000, 0xFFFF_FFFF];
    for (word, name, rule) in table {
        for a in values {
            for b in values {
                let mut hart = hart();
                hart.write_x(11, u64::from(a));
                hart.write_x(12, u64::from(b));
                run(&mut hart, &mut Memory::with(&[word]), 1);
                let next = BASE + if rule(a, b) { 8 } else { 4 };
                assert_eq!(hart.pc(), next, "{name} {a:#x}, {b:#x}");
            }
        }
    }
}

#[test]
fn a_computed_jump_clears_the_lowest_bit() {
    // jalr ra, 3(a1): the sum is odd, or even
    for (base, target) in [(0x100, 0x102), (0x101, 0x104)] {
        let mut hart = hart();
        hart.write_x(11, BASE + base);
        run(&mut hart, &mut Memory::with(&[0x0035_80E7]), 1);
        assert_eq!((hart.pc(), hart.read_x(1)), (BASE + target, BASE + 4));
    }
}

#[test]
fn setting_or_clearing_no_bits_is_no_write() {
    // csrrs, csrrc with x0, csrrsi, csrrci with 0, on the read-only cycle: a read
    for word in [0xC000_2573, 0xC000_3573, 0xC000_6573, 0xC000_7573] {
        let mut hart = hart();
        csr_write(&mut hart, 0xB00, 77).unwrap();
        run(&mut hart, &mut Memory::with(&[word]), 1);
        assert_eq!((hart.pc(), hart.read_x(10)), (BASE + 4, 77), "{word:#x}");
    }
    // csrrs with a1, though it holds 0, and csrrsi with 1: a write
    for word in [0xC005_A573, 0xC000_E573] {
        let (mut hart, mut memory) = (hart(), Memory::with(&[word]));
        assert_eq!(
            trap(&mut hart, &mut memory),
            (2, u64::from(word), BASE),
            "{word:#x}"
        );
    }
}

#[test]
fn an_address_wraps_at_32_bits() {
    // lw a0, 0(a1) at the last word of the space, and jalr to an address made by adding past the end
    let mut h = hart();
    h.write_x(11, 0xFFFF_FFFC);
    let mut m = Memory::with(&[0x0005_A503]);
    assert_eq!(trap(&mut h, &mut m), (5, 0xFFFF_FFFC, BASE));
    // jalr ra, 16(a1) from a1 = -16 lands on zero, where there is no memory
    let mut h = hart();
    h.write_x(11, 0xFFFF_FFF0);
    let mut m = Memory::with(&[0x0105_80E7]);
    run(&mut h, &mut m, 1);
    assert_eq!((h.pc(), h.read_x(1)), (0, BASE + 4));
    assert_eq!(trap(&mut h, &mut m), (1, 0, 0));
}

#[test]
fn a_loaded_word_is_a_plain_number() {
    // lw a0, 16(a1); lh a0, 16(a1); lbu a0, 19(a1)
    for (word, value) in [
        (0x0105_A503, 0x8765_89AB),
        (0x0105_9503, 0xFFFF_89AB),
        (0x0135_C503, 0x87),
    ] {
        let mut h = hart();
        h.write_x(11, BASE);
        let mut m = Memory::with(&[word, 0, 0, 0, 0x8765_89AB]);
        run(&mut h, &mut m, 1);
        assert_eq!(h.read_x(10), value);
    }
}

#[test]
fn compressed_word_2001_is_a_call_here() {
    // c.jal 8: on a 64-bit hart the same bits are c.addiw
    let mut h = hart();
    run(&mut h, &mut Memory::with(&[0x2021]), 1);
    assert_eq!((h.pc(), h.read_x(1)), (BASE + 8, BASE + 2));
}

#[test]
fn words_of_the_64_bit_base_are_no_instructions() {
    for (word, name) in [
        (0x0005_B503u32, "ld"),
        (0x00A5_B023, "sd"),
        (0x0005_E503, "lwu"),
        (0x0015_851B, "addiw"),
        (0x00C5_853B, "addw"),
        (0x0205_9513, "slli by 32"),
        (0x02C5_853B, "mulw"),
        (0x1005_B52F, "lr.d"),
        (0x0005_3507, "fld"),
        (0x1020_0073, "sret"),
        (0x1200_0073, "sfence.vma"),
    ] {
        let mut h = hart();
        let got = step(&mut h, &mut Memory::with(&[word]));
        let expected = StepRv64gc::ReservedDecode { at: BASE, word };
        assert_eq!(got, expected, "{name}");
    }
}

#[test]
fn a_counter_has_two_halves_and_counts_across_them() {
    let mut h = hart();
    csr_write(&mut h, 0xB00, 0xFFFF_FFFE).unwrap();
    csr_write(&mut h, 0xB80, 7).unwrap();
    assert_eq!((get(&h, 0xB00), get(&h, 0xB80)), (0xFFFF_FFFE, 7));
    // three instructions: add
    run(&mut h, &mut Memory::with(&[0x00C5_8533; 3]), 3);
    assert_eq!((get(&h, 0xB00), get(&h, 0xB80)), (1, 8));
    assert_eq!((get(&h, 0xC00), get(&h, 0xC80)), (1, 8), "the shadows");
    assert_eq!((get(&h, 0xB02), get(&h, 0xB82)), (3, 0));
    // a write of one half leaves the other
    csr_write(&mut h, 0xB00, 5).unwrap();
    assert_eq!((get(&h, 0xB00), get(&h, 0xB80)), (5, 8));
    csr_write(&mut h, 0xB80, 9).unwrap();
    assert_eq!((get(&h, 0xB00), get(&h, 0xB80)), (5, 9));
}

#[test]
fn a_write_of_either_half_replaces_the_count_of_its_own_instruction() {
    // csrw mcycle, a1 · csrw mcycleh, a1 · csrw minstret, a1 · csrw minstreth, a1
    for (word, own, other) in [
        (0xB005_9073u32, 0xB00, 0xB02),
        (0xB805_9073, 0xB00, 0xB02),
        (0xB025_9073, 0xB02, 0xB00),
        (0xB825_9073, 0xB02, 0xB00),
    ] {
        let mut h = hart();
        csr_write(&mut h, 0xB00, 0x10).unwrap();
        csr_write(&mut h, 0xB02, 0x10).unwrap();
        h.write_x(11, 0x10);
        run(&mut h, &mut Memory::with(&[word]), 1);
        assert_eq!(get(&h, own), 0x10, "{word:#x}: no tick");
        assert_eq!(get(&h, other), 0x11, "{word:#x}: the other counter ticks");
    }
}

#[test]
fn an_event_counter_keeps_forty_bits() {
    let mut h = hart();
    for (low, high) in [(0xB03, 0xB83), (0xB04, 0xB84)] {
        csr_write(&mut h, low, 0xFFFF_FFFF).unwrap();
        csr_write(&mut h, high, 0xFFFF_FFFF).unwrap();
        assert_eq!((get(&h, low), get(&h, high)), (0xFFFF_FFFF, 0xFF));
        assert_eq!(
            (get(&h, low + 0x100), get(&h, high + 0x100)),
            (0xFFFF_FFFF, 0xFF)
        );
    }
}

#[test]
fn registers_that_are_fixed_at_zero_take_a_write_and_keep_nothing() {
    let mut h = hart();
    let ranges = [
        (0x3A2, 0x3A3),
        (0x3B8, 0x3BF),
        (0x325, 0x33F),
        (0xB05, 0xB1F),
        (0xB85, 0xB9F),
    ];
    for address in ranges.into_iter().flat_map(|(a, b)| a..=b) {
        csr_write(&mut h, address, 0xFFFF_FFFF).unwrap();
        assert_eq!(csr_read(&h, address), Ok(0), "{address:#x}");
    }
    for address in (0xC05..=0xC1F).chain(0xC85..=0xC9F) {
        assert_eq!(csr_read(&h, address), Ok(0), "{address:#x}");
        assert!(csr_write(&mut h, address, 0).is_err(), "{address:#x}");
    }
}

#[test]
fn a_register_that_the_core_does_not_have_is_an_illegal_instruction() {
    let mut h = hart();
    for (address, name) in [
        (0xC01, "time"),
        (0xC81, "timeh"),
        (0x100, "sstatus"),
        (0x180, "satp"),
        (0x106, "scounteren"),
        (0x302, "medeleg"),
        (0x303, "mideleg"),
        (0x30A, "menvcfg"),
        (0x310, "mstatush"),
        (0x320, "mcountinhibit"),
        (0x747, "mseccfg"),
        (0xF15, "mconfigptr"),
        (0x001, "fflags"),
        (0x7A0, "tselect"),
        (0x7B0, "dcsr"),
    ] {
        assert!(csr_read(&h, address).is_err(), "{name}");
        assert!(csr_write(&mut h, address, 0).is_err(), "{name}");
    }
    // csrr a0, time in a program: cause 2 with the instruction's bits
    let word = 0xC010_2573;
    let mut m = Memory::with(&[word]);
    assert_eq!(trap(&mut h, &mut m), (2, u64::from(word), BASE));
}

#[test]
fn the_registers_hold_what_the_manual_gives_them() {
    let mut h = hart();
    let mut kept = |address: u16, value: u64| {
        csr_write(&mut h, address, value).unwrap();
        csr_read(&h, address).unwrap()
    };
    assert_eq!(kept(0x301, 0), 0x4010_1105, "misa");
    assert_eq!(
        kept(0x305, 0x8000_047D),
        0x8000_0441,
        "mtvec: a table of handlers stands at a multiple of 64"
    );
    assert_eq!(
        kept(0x305, 0x8000_0442),
        0x8000_0440,
        "mtvec: mode 2 becomes 0, also after mode 1"
    );
    assert_eq!(
        kept(0x305, 0x8000_0454),
        0x8000_0454,
        "mtvec: one handler stands at any multiple of 4"
    );
    assert_eq!(
        kept(0x305, 0x8000_047B),
        0x8000_0441,
        "mtvec: mode 3 becomes 1, also after mode 0, and the address is that of a table"
    );
    assert_eq!(kept(0x341, 0xFFFF_FFFF), 0xFFFF_FFFE, "mepc");
    assert_eq!(kept(0x304, 0xFFFF_FFFF), 0x888, "mie");
    assert_eq!(kept(0x344, 0xFFFF_FFFF), 0, "mip: read-only");
    assert_eq!(kept(0x340, 0xFFFF_FFFF), 0xFFFF_FFFF, "mscratch");
    assert_eq!(
        kept(0x306, 0xFFFF_FFFF),
        0x1D,
        "mcounteren: no bit for the time"
    );
    assert_eq!(kept(0x300, 0xFFFF_FFFF), 0x0002_1888, "mstatus");
    // one bit is stored for MPP, whatever it held: supervisor mode becomes machine mode, and the reserved 2 user mode
    for before in [0, 0x1800] {
        for (written, holds) in [(0x0800, 0x1800), (0x1000, 0)] {
            kept(0x300, before);
            assert_eq!(kept(0x300, written), holds, "MPP, after {before:#x}");
        }
    }
    assert_eq!(kept(0x300, 0), 0, "mstatus");
    assert_eq!(kept(0x3B0, 0xFFFF_FFFF), 0x3FFF_FFFF, "pmpaddr0");
    for address in [0xF11, 0xF12, 0xF13, 0xF14] {
        assert_eq!(csr_read(&h, address), Ok(0));
    }
}

#[test]
fn user_mode_reads_a_counter_that_machine_mode_opened() {
    let mut h = hart();
    let counters = [(0xC00u16, 0u32), (0xC02, 2), (0xC03, 3), (0xC04, 4)];
    for (address, bit) in counters {
        for opened in 0..5 {
            h.set_mode(PrivilegeMode::M);
            csr_write(&mut h, 0x306, 1 << opened).unwrap();
            h.set_mode(PrivilegeMode::U);
            let open = opened == bit;
            assert!(csr_read(&h, 0xC01).is_err(), "there is no time register");
            assert_eq!(
                csr_read(&h, address).is_ok(),
                open,
                "{address:#x}, {opened}"
            );
            assert_eq!(
                csr_read(&h, address + 0x80).is_ok(),
                open,
                "{address:#x} high"
            );
        }
    }
    // a counter that is fixed at zero has an enable bit fixed at zero
    assert!(csr_read(&h, 0xC05).is_err());
    assert!(csr_read(&h, 0xB00).is_err(), "a machine register");
}

#[test]
fn user_mode_runs_nothing_until_a_region_lets_it() {
    let mut h = hart();
    h.set_mode(PrivilegeMode::U);
    assert_eq!(trap(&mut h, &mut Memory::with(&[0x13])), (1, BASE, BASE));
}

#[test]
fn a_call_from_each_mode_and_the_return() {
    // ecall; and at the handler mret
    let mut m = Memory::with(&[0x0000_0073]);
    m.bytes[0x400..0x404].copy_from_slice(&0x3020_0073u32.to_le_bytes());
    let mut h = hart();
    assert_eq!(trap(&mut h, &mut m), (11, 0, BASE));
    assert_eq!(get(&h, 0x300) >> 11 & 3, 3, "MPP is M");
    let mut h = user();
    assert_eq!(trap(&mut h, &mut m), (8, 0, BASE));
    assert_eq!(get(&h, 0x300) >> 11 & 3, 0, "MPP is U");
    run(&mut h, &mut m, 1);
    assert_eq!((h.pc(), h.mode()), (BASE, PrivilegeMode::U));
    // mret in user mode is an illegal instruction
    h.set_pc(HANDLER);
    assert_eq!(trap(&mut h, &mut m), (2, 0x3020_0073, HANDLER));
}

#[test]
fn a_breakpoint_leaves_zero_in_mtval() {
    // ebreak and c.ebreak, with mtval full of ones before
    for word in [0x0010_0073u32, 0x0001_9002] {
        for mut h in [hart(), user()] {
            let mode = h.mode();
            h.set_mode(PrivilegeMode::M);
            csr_write(&mut h, 0x343, 0xFFFF_FFFF).unwrap();
            h.set_mode(mode);
            assert_eq!(
                trap(&mut h, &mut Memory::with(&[word])),
                (3, 0, BASE),
                "{word:#x}"
            );
        }
    }
}

#[test]
fn a_return_to_user_mode_keeps_mprv_here_and_ends_it_on_rv64gc() {
    let mut e31 = hart();
    csr_write(&mut e31, 0x300, 1 << 17).unwrap();
    privilege::xret(&mut e31, PrivilegeMode::M);
    assert_eq!(e31.mode(), PrivilegeMode::U);
    e31.set_mode(PrivilegeMode::M);
    assert_eq!(get(&e31, 0x300) >> 17 & 1, 1);

    let mut gc = state_rv64gc::ArchitecturalState::zeroed_at(BASE);
    csr_write(&mut gc, 0x300, 1 << 17).unwrap();
    privilege::xret(&mut gc, PrivilegeMode::M);
    assert_eq!(gc.mode(), PrivilegeMode::U);
    gc.set_mode(PrivilegeMode::M);
    assert_eq!(csr_read(&gc, 0x300).unwrap() >> 17 & 1, 0);
}

#[test]
fn the_interrupts_come_in_the_manuals_order_and_to_their_vectors() {
    let every = Inputs {
        machine_software: true,
        machine_timer: true,
        machine_external: true,
        ..Inputs::default()
    };
    // external, then software, then timer
    for (enabled, cause) in [(0x888u64, 11u64), (0x088, 3), (0x080, 7)] {
        for vectored in [0, 1] {
            let mut h = hart();
            h.drive(every);
            assert_eq!(get(&h, 0x344), 0x888);
            csr_write(&mut h, 0x305, HANDLER | vectored).unwrap();
            csr_write(&mut h, 0x304, enabled).unwrap();
            csr_write(&mut h, 0x300, 1 << 3).unwrap();
            run(&mut h, &mut Memory::with(&[0x0000_0013]), 1);
            assert_eq!(h.pc(), HANDLER + 4 * cause * vectored);
            assert_eq!(get(&h, 0x342), 1 << 31 | cause);
            assert_eq!(get(&h, 0x341), BASE);
            assert_eq!(get(&h, 0x300), 3 << 11 | 1 << 7, "MPP, MPIE, and MIE clear");
        }
    }
}

#[test]
fn waiting_ends_with_an_enabled_interrupt_and_is_not_for_user_mode() {
    let wfi = 0x1050_0073;
    let mut h = hart();
    csr_write(&mut h, 0x304, 1 << 7).unwrap();
    let mut m = Memory::with(&[wfi, 0x0000_0013]);
    run(&mut h, &mut m, 5);
    assert_eq!((h.pc(), get(&h, 0xB02)), (BASE + 4, 1), "it waits");
    // software is pending and not enabled: it waits on; the timer is enabled, though not globally
    h.drive(Inputs {
        machine_software: true,
        ..Inputs::default()
    });
    run(&mut h, &mut m, 1);
    assert_eq!(h.pc(), BASE + 4);
    h.drive(Inputs {
        machine_timer: true,
        ..Inputs::default()
    });
    run(&mut h, &mut m, 1);
    assert_eq!(h.pc(), BASE + 8, "it goes on without a trap");

    let mut h = user();
    assert_eq!(trap(&mut h, &mut m), (2, wfi.into(), BASE));
}

#[test]
fn a_misaligned_atomic_is_left_to_software() {
    // lr.w a0, (a1) · sc.w a0, a2, (a1) · amoadd.w a0, a2, (a1)
    for (word, cause) in [(0x1005_A52Fu32, 4), (0x18C5_A52F, 6), (0x00C5_A52F, 6)] {
        let mut h = hart();
        h.write_x(11, BASE + 0x102);
        let mut m = Memory::with(&[word]);
        assert_eq!(
            trap(&mut h, &mut m),
            (cause, BASE + 0x102, BASE),
            "{word:#x}"
        );
    }
}

#[test]
fn memory_can_take_an_amo_and_refuse_a_reservation() {
    // lr.w a0, (a1) · sc.w a0, a2, (a1) · amoadd.w a0, a2, (a1): the chip's data memory takes the last alone
    for (word, cause) in [(0x1005_A52Fu32, 5), (0x18C5_A52F, 7), (0x00C5_A52F, 7)] {
        for (amo, reservations) in [(false, false), (true, false), (false, true)] {
            let mut h = hart();
            h.write_x(11, BASE + 0x100);
            h.write_x(12, 5);
            let mut m = Memory::with(&[word]);
            (m.amo, m.reservations) = (amo, reservations);
            if if word == 0x00C5_A52F {
                amo
            } else {
                reservations
            } {
                run(&mut h, &mut m, 1);
                assert_eq!(h.pc(), BASE + 4, "{word:#x}");
            } else {
                assert_eq!(
                    trap(&mut h, &mut m),
                    (cause, BASE + 0x100, BASE),
                    "{word:#x}"
                );
            }
        }
    }
}

#[test]
fn only_this_hart_asks_for_a_reservation_with_a_kind_of_its_own() {
    let (width, addr) = (crate::env::AccessWidth::W, BASE);
    assert_eq!(
        ArchitecturalState::load_reserved(width, addr),
        Request::LoadReserved { width, addr }
    );
    assert_eq!(
        state_rv64gc::ArchitecturalState::load_reserved(width, addr),
        Request::AtomicLoad { width, addr }
    );
}

#[test]
fn atomics_compare_and_add_at_32_bits() {
    let memory = |m: &Memory| m.read(BASE + 0x100, 4).unwrap();
    // amoadd.w, amomax.w, amomaxu.w a0, a2, (a1) on 0xFFFFFFFF with 2
    for (word, after) in [
        (0x00C5_A52Fu32, 1),
        (0xA0C5_A52F, 2),
        (0xE0C5_A52F, 0xFFFF_FFFF),
    ] {
        let mut h = hart();
        h.write_x(11, BASE + 0x100);
        h.write_x(12, 2);
        let mut m = Memory::with(&[word]);
        m.bytes[0x100..0x104].fill(0xFF);
        run(&mut h, &mut m, 1);
        assert_eq!(
            (h.read_x(10), memory(&m)),
            (0xFFFF_FFFF, after),
            "{word:#x}"
        );
    }
    // lr.w and sc.w: the pair succeeds, and a second sc.w fails
    let mut h = hart();
    h.write_x(11, BASE + 0x100);
    h.write_x(12, 0x8000_0001);
    let mut m = Memory::with(&[0x1005_A52F, 0x18C5_A52F, 0x18C5_A52F]);
    run(&mut h, &mut m, 2);
    assert_eq!((h.read_x(10), memory(&m)), (0, 0x8000_0001));
    run(&mut h, &mut m, 1);
    assert_eq!(h.read_x(10), 1);
}

#[test]
fn a_protected_region_stops_each_kind_of_access() {
    // user mode may run the first 16 bytes and read the next 16
    let at = BASE >> 2;
    let mut h = hart();
    csr_write(&mut h, 0x3B0, at | 1).unwrap();
    csr_write(&mut h, 0x3B1, (at + 4) | 1).unwrap();
    csr_write(&mut h, 0x3A0, 0x1C | 0x19 << 8).unwrap();
    let start = h.clone();
    let mut go = |words: [u32; 5], a1: u64| {
        h = start.clone();
        h.set_mode(PrivilegeMode::U);
        h.write_x(11, a1);
        let mut m = Memory::with(&words);
        for _ in 0..8 {
            run(&mut h, &mut m, 1);
            if h.mode() == PrivilegeMode::M {
                return (get(&h, 0x342), get(&h, 0x343), get(&h, 0x341));
            }
        }
        panic!("no trap");
    };
    let nop = 0x0000_0013;
    // lw a0, 0(a1); sw a0, 0(a1)
    let (lw, sw) = (0x0005_A503, 0x00A5_A023);
    assert_eq!(go([lw; 5], BASE), (5, BASE, BASE), "a read of the program");
    assert_eq!(
        go([lw, sw, nop, nop, nop], BASE + 16),
        (7, BASE + 16, BASE + 4),
        "the read passes and the write does not"
    );
    assert_eq!(
        go([nop; 5], 0),
        (1, BASE + 16, BASE + 16),
        "a fetch behind the end"
    );
    // amoadd.w a0, a2, (a1)
    assert_eq!(go([0x00C5_A52F; 5], BASE + 16), (7, BASE + 16, BASE));
}

#[test]
fn an_interrupt_leaves_zero_in_mtval() {
    let mut h = hart();
    // lw x5, 2(x0): the address is no multiple of 4, and mtval has it.
    run(&mut h, &mut Memory::with(&[0x0020_2283]), 1);
    assert_eq!((h.pc(), get(&h, 0x343)), (HANDLER, 2));
    h.drive(Inputs {
        machine_timer: true,
        ..Inputs::default()
    });
    csr_write(&mut h, 0x304, 1 << 7).unwrap();
    csr_write(&mut h, 0x300, 1 << 3).unwrap();
    run(&mut h, &mut Memory::with(&[]), 1);
    assert_eq!((get(&h, 0x342), get(&h, 0x343)), (0x8000_0007, 0));
}
