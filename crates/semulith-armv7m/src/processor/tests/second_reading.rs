//! A second reading of the manual, compared with the engine on every 16-bit instruction and on the 32-bit ones.
//!
//! The definition was written from the diagrams and the pseudocode of chapter A7. This reading is written from the decoding tables of
//! chapter A5 (tables A5-1 to A5-30) and A6 (tables A6-4 to A6-9), from the manual's words for the arithmetic, in wider integers than the processor has, and for the
//! cycles from table 3-1 of the Cortex-M4 manual. The same person wrote both, so a sentence that was misunderstood twice is not found
//! here: that is what `scripts/compare_armv7m.py` is for, which asks QEMU.

use crate::definition::{Pattern, PATTERNS};
use crate::processor::{Fault, Options, Processor, Sleep, Stop};
use semulith_core::env::{BoundaryError, Environment, Failure, Request, Response};

mod unit;
use unit::Unit;

/// A memory without end: each byte is a function of its address, except from 0x3000_0000 to 0x3FFF_FFFF, where there is none. Writes
/// are only noted, because no instruction reads what it wrote.
struct Endless {
    code: [u16; 2],
    pc: u32,
    stores: Vec<(u32, u32, u32)>,
}

fn byte(addr: u32) -> u32 {
    addr.wrapping_mul(0x9E37_79B9) >> 24
}

fn little_endian(addr: u32, bytes: u32) -> u32 {
    (0..bytes)
        .map(|i| byte(addr.wrapping_add(i)) << (8 * i))
        .sum()
}

fn absent(addr: u32) -> bool {
    addr >> 28 == 3
}

impl Environment for Endless {
    fn request(&mut self, request: Request) -> Result<Response, BoundaryError> {
        let there = |addr: u64| {
            let addr = u32::try_from(addr).expect("32 bits");
            if absent(addr) {
                return Err(BoundaryError::Target(Failure::AccessFault));
            }
            Ok(addr)
        };
        Ok(match request {
            Request::FetchParcel { addr } => {
                let second = addr != u64::from(self.pc);
                Response::FetchParcel(self.code[usize::from(second)])
            }
            Request::Load { width, addr } => {
                let addr = there(addr)?;
                assert_eq!(u64::from(addr) % width.bytes(), 0);
                Response::Load(little_endian(addr, width.bytes() as u32).into())
            }
            Request::Store { width, addr, data } => {
                let addr = there(addr)?;
                assert_eq!(u64::from(addr) % width.bytes(), 0);
                self.stores.push((addr, width.bytes() as u32, data as u32));
                Response::StoreDone
            }
            _ => unreachable!("{request:?}"),
        })
    }
}

/// What a program can see of the processor, in Thread mode.
#[derive(Clone, Debug, PartialEq, Eq)]
struct State {
    /// R0 to R14, and the address of the instruction plus 4.
    r: [u32; 16],
    /// The stack pointer that is not in use.
    other_stack: u32,
    n: bool,
    z: bool,
    c: bool,
    v: bool,
    q: bool,
    greater: u32,
    masked: bool,
    fault_masked: bool,
    base_priority: u32,
    without_privilege: bool,
    process_stack: bool,
    exclusive: bool,
    event: bool,
    sleep: Sleep,
    /// What the instructions of an IT block that are left wait for: a condition for each, the next one first.
    block: Vec<u32>,
    /// Two bits of the Configuration and Control Register: a division by zero and an address between two units are faults.
    traps: [bool; 2],
    unit: Unit,
}

/// The state, and what the instruction gives besides.
struct Reading {
    s: State,
    next: u32,
    thumb: bool,
    cycles: u32,
    /// The cycles in which the pipeline fills again.
    refill: u32,
    stores: Vec<(u32, u32, u32)>,
    /// An access to the processor's own registers, which are not compared here.
    private: bool,
    /// The instruction stands in an IT block, and is not its last one.
    is_inside: bool,
    is_before_the_last: bool,
}

const SP: usize = 13;
const LR: usize = 14;
const PC: usize = 15;

type Done = Result<(), Stop>;
const MEANINGLESS: Done = Err(Stop::Unpredictable);
const UNDEFINED: Done = Err(Stop::Undefined);

fn fault(fault: Fault) -> Stop {
    Stop::Fault(fault)
}

/// So many bits from bit `at` on.
fn part(value: u32, at: u32, bits: u32) -> u32 {
    (u64::from(value) >> at) as u32 % (1 << bits)
}

fn register(value: u32, at: u32) -> usize {
    part(value, at, 4) as usize
}

fn signed(value: u32, bits: u32) -> u32 {
    let half = 1 << (bits - 1);
    if value >= half {
        value.wrapping_sub(2 * half)
    } else {
        value
    }
}

/// The stack pointer or the program counter, which most 32-bit instructions do not take.
fn bad(registers: &[usize]) -> bool {
    registers.iter().any(|r| matches!(*r, SP | PC))
}

impl Reading {
    fn flags(&mut self, value: u32) {
        (self.s.n, self.s.z) = ((value as i32) < 0, value == 0);
    }

    /// "Carry" is an unsigned sum that does not fit, "overflow" a signed one.
    fn sum(&mut self, sets: bool, x: u32, y: u32, carry: bool) -> u32 {
        let unsigned = u64::from(x) + u64::from(y) + u64::from(carry);
        let with_sign = i64::from(x as i32) + i64::from(y as i32) + i64::from(carry);
        let value = unsigned as u32;
        if sets {
            self.flags(value);
            self.s.c = unsigned > u64::from(u32::MAX);
            self.s.v = with_sign != i64::from(value as i32);
        }
        value
    }

    /// A result with the carry that came out of the shift before it.
    fn logic(&mut self, sets: bool, value: u32, carry: bool) -> u32 {
        if sets {
            self.flags(value);
            self.s.c = carry;
        }
        value
    }

    /// Left, right, right with the sign, round: the value stands in the upper or the lower half of 64 bits, and the carry beside it.
    fn shifted(&self, kind: u32, x: u32, by: u32) -> (u32, bool) {
        if by == 0 {
            return (x, self.s.c);
        }
        let far = by.min(33);
        let high = i64::from(x as i32) << 32;
        let (value, carry) = match kind {
            0 => (u64::from(x) << far, 32),
            1 => ((high as u64) >> far, 31),
            2 => ((high >> far) as u64, 31),
            _ => ((high as u64 | u64::from(x)) >> ((by - 1) % 32 + 1), 31),
        };
        let half = if matches!(kind, 1 | 2) {
            value >> 32
        } else {
            value
        };
        (half as u32, value >> carry & 1 != 0)
    }

    /// A register that is shifted by a number in the instruction: "LSR #32" is written as 0, and "ROR #0" is RRX (table A5-23).
    fn operand(&self, kind: u32, by: u32, x: u32) -> (u32, bool) {
        match (kind, by) {
            (1 | 2, 0) => self.shifted(kind, x, 32),
            (3, 0) => (
                x / 2 + if self.s.c { 1 << 31 } else { 0 },
                !x.is_multiple_of(2),
            ),
            _ => self.shifted(kind, x, by),
        }
    }

    fn may(&mut self, addr: u32) -> Done {
        self.private |= (0xE000_0000..=0xE00F_FFFF).contains(&addr);
        if absent(addr) || self.private {
            return Err(fault(Fault::DataBus(addr)));
        }
        Ok(())
    }

    /// An access to an address between two units is made of smaller ones: as large as the address allows, and each takes a cycle.
    fn pieces(&mut self, addr: u32, bytes: u32) -> Result<Vec<(u32, u32)>, Stop> {
        let (mut pieces, mut done) = (Vec::new(), 0);
        while done < bytes {
            let at = addr.wrapping_add(done);
            let fits = |size: &u32| at % size == 0 && done + size <= bytes;
            let size = [4, 2, 1].into_iter().find(fits).expect("a byte fits");
            pieces.push((at, size));
            done += size;
        }
        if pieces.len() > 1 {
            self.private |= pieces.iter().any(|&(at, _)| at >> 20 == 0xE00);
            if self.s.traps[1] {
                return Err(fault(Fault::Unaligned));
            }
        }
        self.cycles += pieces.len() as u32 - 1;
        Ok(pieces)
    }

    fn load(&mut self, addr: u32, bytes: u32) -> Result<u32, Stop> {
        for (at, _) in self.pieces(addr, bytes)? {
            self.may(at)?;
        }
        Ok(little_endian(addr, bytes))
    }

    fn store(&mut self, addr: u32, bytes: u32, value: u32) -> Done {
        for (at, size) in self.pieces(addr, bytes)? {
            self.may(at)?;
            let kept = u64::from(value) >> (8 * at.wrapping_sub(addr)) & ((1 << (8 * size)) - 1);
            self.stores.push((at, size, kept as u32));
        }
        Ok(())
    }

    fn must_fit(addr: u32, bytes: u32) -> Done {
        if addr.is_multiple_of(bytes) {
            Ok(())
        } else {
            Err(fault(Fault::Unaligned))
        }
    }

    /// Several words, which must not lie between two units.
    fn load_all(&mut self, start: u32, words: usize) -> Result<Vec<u32>, Stop> {
        Self::must_fit(start, 4)?;
        (0..words as u32)
            .map(|i| self.load(start.wrapping_add(4 * i), 4))
            .collect()
    }

    fn store_all(&mut self, start: u32, list: &[usize]) -> Done {
        Self::must_fit(start, 4)?;
        for (i, &register) in (0..).zip(list) {
            self.store(start.wrapping_add(4 * i), 4, self.s.r[register])?;
        }
        Ok(())
    }

    /// A write to any register but the last; the stack pointer has no lowest two bits.
    fn write(&mut self, d: usize, value: u32) {
        self.s.r[d] = if d == SP { value / 4 * 4 } else { value };
    }

    fn go(&mut self, target: u32) {
        self.next = target / 2 * 2;
        self.cycles += self.refill;
    }

    fn exchange(&mut self, target: u32) {
        self.thumb = target % 2 == 1;
        self.go(target);
    }

    /// The last register gets what was loaded: the program goes on there.
    fn write_loaded(&mut self, d: usize, value: u32) {
        if d == PC {
            self.exchange(value);
        } else {
            self.write(d, value);
        }
    }

    /// Table A5-1.
    fn narrow(&mut self, h: u32) -> Done {
        let middle = part(h, 8, 3) as usize;
        let words = 4 * part(h, 0, 8);
        let here = self.s.r[PC] / 4 * 4;
        match h >> 10 {
            0..=15 => return self.shift_add_compare(h),
            16 => self.data_processing(h),
            17 => return self.special_data(h),
            18 | 19 => {
                self.cycles = 2;
                self.s.r[middle] = self.load(here + words, 4)?;
            }
            20..=39 => return self.load_or_store(h),
            40 | 41 => self.s.r[middle] = here + words,
            42 | 43 => self.s.r[middle] = self.s.r[SP].wrapping_add(words),
            44..=47 => return self.miscellaneous(h),
            48..=51 => return self.several(h, middle),
            52..=55 => match part(h, 8, 4) {
                14 => return UNDEFINED,
                15 => return Err(Stop::SupervisorCall),
                _ if self.is_inside => return MEANINGLESS,
                condition if self.fulfils(condition) => {
                    self.go(self.s.r[PC].wrapping_add(signed(2 * part(h, 0, 8), 9)));
                }
                _ => {}
            },
            _ if self.is_before_the_last => return MEANINGLESS,
            _ => self.go(self.s.r[PC].wrapping_add(signed(2 * part(h, 0, 11), 12))),
        }
        Ok(())
    }

    /// Table A7-1, in its order.
    fn fulfils(&self, condition: u32) -> bool {
        let &State { n, z, c, v, .. } = &self.s;
        [
            z,
            !z,
            c,
            !c,
            n,
            !n,
            v,
            !v,
            c && !z,
            !c || z,
            n == v,
            n != v,
            !z && n == v,
            z || n != v,
            true,
        ][condition as usize]
    }

    /// Table A5-2. In an IT block only a comparison changes the flags.
    fn shift_add_compare(&mut self, h: u32) -> Done {
        let [a, b, c, middle] = [0, 3, 6, 8].map(|at| part(h, at, 3) as usize);
        let (by, small, large) = (part(h, 6, 5), part(h, 6, 3), part(h, 0, 8));
        let (x, y, m) = (self.s.r[b], self.s.r[c], self.s.r[middle]);
        let sets = !self.is_inside;
        match h >> 9 {
            0..=3 if by == 0 && self.is_inside => return MEANINGLESS,
            0..=11 => {
                let (value, carry) = self.operand(h >> 11, by, x);
                self.s.r[a] = self.logic(sets, value, carry);
            }
            12 => self.s.r[a] = self.sum(sets, x, y, false),
            13 => self.s.r[a] = self.sum(sets, x, !y, true),
            14 => self.s.r[a] = self.sum(sets, x, small, false),
            15 => self.s.r[a] = self.sum(sets, x, !small, true),
            16..=19 => self.s.r[middle] = self.logic(sets, large, self.s.c),
            20..=23 => _ = self.sum(true, m, !large, true),
            24..=27 => self.s.r[middle] = self.sum(sets, m, large, false),
            _ => self.s.r[middle] = self.sum(sets, m, !large, true),
        }
        Ok(())
    }

    /// Table A5-3.
    fn data_processing(&mut self, h: u32) {
        let (d, m) = (part(h, 0, 3) as usize, part(h, 3, 3) as usize);
        let (x, y, carry) = (self.s.r[d], self.s.r[m], self.s.c);
        let (sets, by) = (!self.is_inside, y % 256);
        let kind = part(h, 6, 4);
        self.s.r[d] = match kind {
            0 => self.logic(sets, x & y, carry),
            1 => self.logic(sets, x ^ y, carry),
            2 | 3 | 4 | 7 => {
                let (value, carry) = self.shifted((kind - 2).min(3), x, by);
                self.logic(sets, value, carry)
            }
            5 => self.sum(sets, x, y, carry),
            6 => self.sum(sets, x, !y, carry),
            8 => {
                self.logic(true, x & y, carry);
                x
            }
            9 => self.sum(sets, 0, !y, true),
            10 => {
                self.sum(true, x, !y, true);
                x
            }
            11 => {
                self.sum(true, x, y, false);
                x
            }
            12 => self.logic(sets, x | y, carry),
            13 => self.logic(sets, (u64::from(x) * u64::from(y)) as u32, carry),
            14 => self.logic(sets, x & !y, carry),
            _ => self.logic(sets, !y, carry),
        };
    }

    /// Table A5-4.
    fn special_data(&mut self, h: u32) -> Done {
        let d = (8 * part(h, 7, 1) + part(h, 0, 3)) as usize;
        let m = register(h, 3);
        let (x, y) = (self.s.r[d], self.s.r[m]);
        let kind = part(h, 8, 2);
        let is_early_branch = self.is_before_the_last && (kind == 3 || kind != 1 && d == PC);
        match kind {
            _ if is_early_branch => return MEANINGLESS,
            0 if d == PC && m == PC => return MEANINGLESS,
            0 | 2 => {
                let value = if kind == 0 { x.wrapping_add(y) } else { y };
                if d == PC {
                    self.go(value);
                } else {
                    self.write(d, value);
                }
            }
            1 if d < 8 && m < 8 || d == PC || m == PC => return MEANINGLESS,
            1 => _ = self.sum(true, x, !y, true),
            _ if part(h, 0, 3) != 0 => return MEANINGLESS,
            _ if h & 0x80 != 0 => {
                if m == PC {
                    return MEANINGLESS;
                }
                self.s.r[LR] = self.next + 1;
                self.exchange(y);
            }
            _ => self.exchange(y),
        }
        Ok(())
    }

    /// Table A5-5.
    fn load_or_store(&mut self, h: u32) -> Done {
        let [t, n, m] = [0, 3, 6].map(|at| part(h, at, 3) as usize);
        let (group, second) = (h >> 12, part(h, 9, 3));
        self.cycles = 2;
        if group == 5 {
            let addr = self.s.r[n].wrapping_add(self.s.r[m]);
            match second {
                0..=2 => self.store(addr, [4, 2, 1][second as usize], self.s.r[t])?,
                3 => self.s.r[t] = signed(self.load(addr, 1)?, 8),
                7 => self.s.r[t] = signed(self.load(addr, 2)?, 16),
                _ => self.s.r[t] = self.load(addr, [4, 2, 1][second as usize - 4])?,
            }
            return Ok(());
        }
        let bytes = [4, 1, 2, 4][group as usize - 6];
        let (addr, t) = if group == 9 {
            let words = 4 * part(h, 0, 8);
            (self.s.r[SP].wrapping_add(words), part(h, 8, 3) as usize)
        } else {
            (self.s.r[n].wrapping_add(bytes * part(h, 6, 5)), t)
        };
        if second < 4 {
            return self.store(addr, bytes, self.s.r[t]);
        }
        self.s.r[t] = self.load(addr, bytes)?;
        Ok(())
    }

    /// STM and LDM: a word for each register of the list, the lowest one first.
    fn several(&mut self, h: u32, n: usize) -> Done {
        let list: Vec<usize> = (0..8)
            .filter(|&i| part(h, i, 1) != 0)
            .map(|i| i as usize)
            .collect();
        if list.is_empty() {
            return MEANINGLESS;
        }
        let start = self.s.r[n];
        let end = start.wrapping_add(4 * list.len() as u32);
        self.cycles = 1 + list.len() as u32;
        if h & 0x800 == 0 {
            self.store_all(start, &list)?;
            self.s.r[n] = end;
            return Ok(());
        }
        let values = self.load_all(start, list.len())?;
        self.s.r[n] = end;
        for (&i, value) in list.iter().zip(values) {
            self.s.r[i] = value; // a base that is in the list keeps what was loaded
        }
        Ok(())
    }

    /// PUSH, STMDB, STM: the registers go below or from the address of the base on, which moves if it is asked to.
    fn put_away(&mut self, n: usize, list: &[usize], is_below: bool, moves: bool) -> Done {
        let (base, size) = (self.s.r[n], 4 * list.len() as u32);
        let low = if is_below {
            base.wrapping_sub(size)
        } else {
            base
        };
        self.cycles = 1 + list.len() as u32;
        self.store_all(low, list)?;
        if moves {
            self.write(
                n,
                if is_below {
                    low
                } else {
                    base.wrapping_add(size)
                },
            );
        }
        Ok(())
    }

    /// POP, LDMDB, LDM.
    fn get_back(&mut self, n: usize, list: &[usize], is_below: bool, moves: bool) -> Done {
        if self.is_before_the_last && list.contains(&PC) {
            return MEANINGLESS;
        }
        let (base, size) = (self.s.r[n], 4 * list.len() as u32);
        let low = if is_below {
            base.wrapping_sub(size)
        } else {
            base
        };
        self.cycles = 1 + list.len() as u32;
        let values = self.load_all(low, list.len())?;
        if moves {
            self.write(
                n,
                if is_below {
                    low
                } else {
                    base.wrapping_add(size)
                },
            );
        }
        for (&i, value) in list.iter().zip(values) {
            self.write_loaded(i, value);
        }
        Ok(())
    }

    /// Table A5-6; what it does not name is undefined.
    fn miscellaneous(&mut self, h: u32) -> Done {
        let (d, y) = (part(h, 0, 3) as usize, self.s.r[part(h, 3, 3) as usize]);
        let [b0, b1, b2, b3] = y.to_le_bytes();
        let mut list: Vec<usize> = (0..8)
            .filter(|&i| part(h, i, 1) != 0)
            .map(|i| i as usize)
            .collect();
        match part(h, 5, 7) {
            0..=3 => self.write(SP, self.s.r[SP].wrapping_add(4 * part(h, 0, 7))),
            4..=7 => self.write(SP, self.s.r[SP].wrapping_sub(4 * part(h, 0, 7))),
            8..=15 | 24..=31 | 72..=79 | 88..=95 => {
                if self.is_inside {
                    return MEANINGLESS;
                }
                // CBZ and CBNZ look at a register and not at a flag, and only go forward.
                let ahead = 64 * part(h, 9, 1) + 2 * part(h, 3, 5);
                if (self.s.r[d] == 0) == (h & 0x800 == 0) {
                    self.go(self.s.r[PC].wrapping_add(ahead));
                }
            }
            16 | 17 => self.s.r[d] = signed(y % 0x1_0000, 16),
            18 | 19 => self.s.r[d] = signed(y % 0x100, 8),
            20 | 21 => self.s.r[d] = y % 0x1_0000,
            22 | 23 => self.s.r[d] = y % 0x100,
            32..=47 => {
                list.extend((h & 0x100 != 0).then_some(LR));
                if list.is_empty() {
                    return MEANINGLESS;
                }
                return self.put_away(SP, &list, true, true);
            }
            51 if part(h, 2, 2) != 0 || part(h, 0, 2) == 0 || self.is_inside => return MEANINGLESS,
            51 => {
                self.cycles = 2;
                let is_off = h & 16 != 0;
                if h & 2 != 0 && !self.s.without_privilege {
                    self.s.masked = is_off;
                }
                if h & 1 != 0 && !self.s.without_privilege {
                    self.s.fault_masked = is_off;
                }
            }
            80 | 81 => self.s.r[d] = u32::from_be_bytes([b0, b1, b2, b3]),
            82 | 83 => self.s.r[d] = u32::from_be_bytes([b2, b3, b0, b1]),
            86 | 87 => self.s.r[d] = signed(u32::from_be_bytes([0, 0, b0, b1]), 16),
            96..=111 => {
                list.extend((h & 0x100 != 0).then_some(PC));
                if list.is_empty() {
                    return MEANINGLESS;
                }
                return self.get_back(SP, &list, false, true);
            }
            112..=119 => return Err(Stop::Breakpoint(part(h, 0, 8))),
            120..=127 if part(h, 0, 4) != 0 => return self.if_then(part(h, 4, 4), part(h, 0, 4)),
            120..=127 => self.hint(part(h, 4, 4)),
            _ => return UNDEFINED,
        }
        Ok(())
    }

    /// IT. The mask ends with its lowest one: before it, each bit says whether an instruction has the condition or, where it is not the
    /// condition's own lowest bit, the opposite one (table A7-2).
    fn if_then(&mut self, condition: u32, mask: u32) -> Done {
        let others = 3 - mask.trailing_zeros();
        if self.is_inside || condition == 15 || condition == 14 && mask.count_ones() != 1 {
            return MEANINGLESS;
        }
        self.s.block = vec![condition];
        let opposite = |i| condition / 2 * 2 + part(mask, 3 - i, 1);
        self.s.block.extend((0..others).map(opposite));
        Ok(())
    }

    /// Tables A5-7 and A5-14: a hint with another number does nothing.
    fn hint(&mut self, number: u32) {
        match number {
            2 if self.s.event => self.s.event = false, // an event that was there is used up, and nobody waits
            2 => self.s.sleep = Sleep::Event,
            3 => self.s.sleep = Sleep::Interrupt,
            4 => self.s.event = true,
            _ => {}
        }
    }

    /// Table A5-9.
    fn wide(&mut self, first: u32, second: u32) -> Done {
        match (part(first, 11, 2), part(first, 4, 7)) {
            (1, op) if op & 0b110_0100 == 0 => self.list_of_registers(first, second),
            (1, op) if op & 0b110_0100 == 4 => self.two_words_or_exclusive(first, second),
            (1, op) if op & 0b110_0000 == 0b010_0000 => self.shifted_register(first, second),
            (2, _) if second >> 15 == 1 => self.branch_or_control(first, second),
            (2, op) if op & 0b010_0000 == 0 => self.modified_immediate(first, second),
            (2, _) => self.plain_immediate(first, second),
            (3, op) if op & 0b111_0001 == 0 => self.store_one(first, second),
            (3, op) if op & 0b110_0001 == 1 => self.load_one(first, second),
            (3, op) if op & 0b111_0000 == 0b010_0000 => self.register_only(first, second),
            (3, op) if op & 0b111_1000 == 0b011_0000 => self.multiply(first, second),
            (3, op) if op & 0b111_1000 == 0b011_1000 => self.multiply_long(first, second),
            // Table A5-30 has no instruction for 11xxxx and for 00000x.
            (_, op) if op >> 4 == 0b111 || op >> 1 == 0b10_0000 => UNDEFINED,
            (_, op) if op & 0b100_0000 != 0 => self.coprocessor(first, second),
            _ => UNDEFINED,
        }
    }

    /// Table A5-16.
    fn list_of_registers(&mut self, first: u32, second: u32) -> Done {
        let n = register(first, 0);
        let (is_below, moves, loads) = match part(first, 7, 2) {
            1 => (false, part(first, 5, 1) == 1, part(first, 4, 1) == 1),
            2 => (true, part(first, 5, 1) == 1, part(first, 4, 1) == 1),
            _ => return UNDEFINED,
        };
        let list: Vec<usize> = (0..16)
            .filter(|&i| part(second, i, 1) != 0)
            .map(|i| i as usize)
            .collect();
        let is_impossible = if loads {
            list.contains(&LR) && list.contains(&PC)
        } else {
            list.contains(&PC)
        };
        if n == PC
            || list.len() < 2
            || list.contains(&SP)
            || is_impossible
            || moves && list.contains(&n)
        {
            return MEANINGLESS;
        }
        if loads {
            self.get_back(n, &list, is_below, moves)
        } else {
            self.put_away(n, &list, is_below, moves)
        }
    }

    /// Table A5-17.
    fn two_words_or_exclusive(&mut self, first: u32, second: u32) -> Done {
        let (n, t, t2, d) = (
            register(first, 0),
            register(second, 12),
            register(second, 8),
            register(second, 0),
        );
        let is_load = part(first, 4, 1) == 1;
        let words = 4 * part(second, 0, 8);
        if part(first, 8, 1) == 1 || part(first, 5, 1) == 1 {
            // P or W: two words.
            let (is_before, is_up, moves) = (
                part(first, 8, 1) == 1,
                part(first, 7, 1) == 1,
                part(first, 5, 1) == 1,
            );
            let base = self.s.r[n];
            let moved = if is_up {
                base.wrapping_add(words)
            } else {
                base.wrapping_sub(words)
            };
            let is_impossible = if n == PC {
                !is_load || moves || !base.is_multiple_of(4)
            } else {
                moves && (n == t || n == t2)
            };
            if bad(&[t, t2]) || is_load && t == t2 || is_impossible {
                return MEANINGLESS;
            }
            let addr = if is_before { moved } else { base };
            self.cycles = 3;
            if is_load {
                let values = self.load_all(addr, 2)?;
                (self.s.r[t], self.s.r[t2]) = (values[0], values[1]);
            } else {
                self.store_all(addr, &[t, t2])?;
            }
            if moves {
                self.write(n, moved);
            }
            return Ok(());
        }
        let (bytes, status, ones, addr) = match (part(first, 7, 1), part(second, 4, 4)) {
            (0, _) => (
                4,
                t2,
                if is_load { t2 } else { PC },
                self.s.r[n].wrapping_add(words),
            ),
            (_, op @ (4 | 5)) => (op - 3, d, if is_load { t2 & d } else { t2 }, self.s.r[n]),
            (_, op @ (0 | 1)) if is_load => return self.table_branch(n, second, op + 1),
            _ => return UNDEFINED,
        };
        let is_impossible = !is_load && (bad(&[status]) || status == n || status == t);
        if ones != PC || bad(&[t]) || n == PC || is_impossible {
            return MEANINGLESS;
        }
        self.cycles = 2;
        Self::must_fit(addr, bytes)?;
        if is_load {
            self.s.r[t] = self.load(addr, bytes)?;
            self.s.exclusive = true;
            return Ok(());
        }
        if self.s.exclusive {
            self.store(addr, bytes, self.s.r[t])?;
        } else {
            self.private |= addr >> 20 == 0xE00;
        }
        self.s.r[status] = u32::from(!self.s.exclusive);
        self.s.exclusive = false;
        Ok(())
    }

    /// TBB and TBH: a table of distances, which may begin behind the instruction.
    fn table_branch(&mut self, n: usize, second: u32, bytes: u32) -> Done {
        let m = register(second, 0);
        if part(second, 8, 8) != 0xF0 || n == SP || bad(&[m]) || self.is_before_the_last {
            return MEANINGLESS;
        }
        self.cycles = 2;
        let addr = self.s.r[n].wrapping_add(self.s.r[m].wrapping_mul(bytes));
        let distance = self.load(addr, bytes)?;
        self.go(self.s.r[PC].wrapping_add(2 * distance));
        Ok(())
    }

    /// Tables A5-10 and A5-22 name the same operations by the same number. The last operand has been made, with its carry.
    fn operation(
        &mut self,
        first: u32,
        d: usize,
        (y, carry): (u32, bool),
        others: &[usize],
    ) -> Done {
        let (n, sets) = (register(first, 0), part(first, 4, 1) == 1);
        let x = self.s.r[n];
        let op = part(first, 5, 4);
        let is_test = d == PC && sets && matches!(op, 0 | 4 | 8 | 13);
        // ADD and SUB take the stack pointer, and then may write it.
        let is_impossible = match op {
            _ if bad(others) => true,
            0 | 4 => n == PC || n == SP || !is_test && bad(&[d]),
            1 | 10 | 11 | 14 => bad(&[d, n]),
            2 | 3 => bad(&[d]) || n == SP,
            8 | 13 => n == PC || !is_test && (d == PC || d == SP && n != SP),
            _ => return UNDEFINED,
        };
        if is_impossible {
            return MEANINGLESS;
        }
        let c = self.s.c;
        let value = match op {
            0 => self.logic(sets, x & y, carry),
            1 => self.logic(sets, x & !y, carry),
            2 if n == PC => self.logic(sets, y, carry),
            2 => self.logic(sets, x | y, carry),
            3 if n == PC => self.logic(sets, !y, carry),
            3 => self.logic(sets, x | !y, carry),
            4 => self.logic(sets, x ^ y, carry),
            8 => self.sum(sets, x, y, false),
            10 => self.sum(sets, x, y, c),
            11 => self.sum(sets, x, !y, c),
            13 => self.sum(sets, x, !y, true),
            _ => self.sum(sets, y, !x, true),
        };
        if !is_test {
            self.write(d, value);
        }
        Ok(())
    }

    /// Table A5-10, with the constants of table A5-11.
    fn modified_immediate(&mut self, first: u32, second: u32) -> Done {
        let low = part(second, 0, 8);
        let kind = 16 * part(first, 10, 1) + 2 * part(second, 12, 3) + part(low, 7, 1);
        let constant = match kind / 2 {
            0 => (low, self.s.c),
            1 => (low * 0x1_0001, self.s.c),
            2 => (low * 0x100_0100, self.s.c),
            3 => (low * 0x101_0101, self.s.c),
            _ => {
                let value = (low % 128 + 128) << (32 - kind);
                (value, value >> 31 == 1)
            }
        };
        let is_known = matches!(part(first, 5, 4), 0..=4 | 8 | 10 | 11 | 13 | 14);
        if is_known && low == 0 && matches!(kind / 2, 1..=3) {
            return MEANINGLESS;
        }
        self.operation(first, register(second, 8), constant, &[])
    }

    /// Table A5-22.
    fn shifted_register(&mut self, first: u32, second: u32) -> Done {
        let (n, d, m) = (register(first, 0), register(second, 8), register(second, 0));
        let (kind, by) = (
            part(second, 4, 2),
            4 * part(second, 12, 3) + part(second, 6, 2),
        );
        let op = part(first, 5, 4);
        let (x, y) = (self.s.r[n], self.s.r[m]);
        let sets = part(first, 4, 1) == 1;
        if op == 6 {
            if sets || kind % 2 == 1 {
                return UNDEFINED;
            }
            if second >> 15 != 0 || bad(&[d, n, m]) {
                return MEANINGLESS;
            }
            let ([a, b, ..], [.., e, f]) = (x.to_le_bytes(), x.to_le_bytes());
            let moved = self.operand(kind, by, y).0.to_le_bytes();
            self.s.r[d] = u32::from_le_bytes(if kind == 0 {
                [a, b, moved[2], moved[3]]
            } else {
                [moved[0], moved[1], e, f]
            });
            return Ok(());
        }
        if !matches!(op, 0..=4 | 8 | 10 | 11 | 13 | 14) {
            return UNDEFINED;
        }
        if second >> 15 != 0 {
            return MEANINGLESS;
        }
        if op == 2 && n == PC && kind == 0 && by == 0 {
            // MOV: without the flags it takes the stack pointer on one side.
            let is_impossible = d == PC || m == PC || d == SP && m == SP || sets && bad(&[d, m]);
            if is_impossible {
                return MEANINGLESS;
            }
            let value = self.logic(sets, y, self.s.c);
            self.write(d, value);
            return Ok(());
        }
        if d == SP && n == SP && matches!(op, 8 | 13) && (kind != 0 || by > 3) {
            return MEANINGLESS;
        }
        self.operation(first, d, self.operand(kind, by, y), &[m])
    }

    /// Table A5-12.
    fn plain_immediate(&mut self, first: u32, second: u32) -> Done {
        let (n, d) = (register(first, 0), register(second, 8));
        let (x, i) = (self.s.r[n], part(first, 10, 1));
        let twelve = 0x800 * i + 0x100 * part(second, 12, 3) + part(second, 0, 8);
        let sixteen = 0x1000 * n as u32 + twelve;
        let (low, last) = (
            4 * part(second, 12, 3) + part(second, 6, 2),
            part(second, 0, 5),
        );
        let op = part(first, 4, 5);
        let is_known = matches!(op, 0 | 4 | 10 | 12 | 16 | 18 | 20 | 22 | 24 | 26 | 28);
        // A bit that is written as (0) in the manual's diagrams.
        let is_spoilt = op >= 16 && (i != 0 || part(second, 5, 1) != 0);
        if !is_known {
            return UNDEFINED;
        }
        if is_spoilt || d == PC || d == SP && !(matches!(op, 0 | 10) && n == SP) {
            return MEANINGLESS;
        }
        let base = if n == PC { x / 4 * 4 } else { x };
        let value = match op {
            0 => base.wrapping_add(twelve),
            10 => base.wrapping_sub(twelve),
            4 => sixteen,
            12 => 0x1_0000 * sixteen + self.s.r[d] % 0x1_0000,
            22 => {
                if n == SP || last < low {
                    return MEANINGLESS;
                }
                let new = if n == PC { 0 } else { x };
                let is_new = |bit: u32| (low..=last).contains(&bit);
                let bit = |bit: u32| {
                    if is_new(bit) {
                        part(new, bit - low, 1)
                    } else {
                        part(self.s.r[d], bit, 1)
                    }
                };
                (0..32).map(|at| bit(at) << at).sum()
            }
            _ if bad(&[n]) => return MEANINGLESS,
            20 | 28 => {
                if low + last > 31 {
                    return MEANINGLESS;
                }
                let field = u64::from(x) >> low & ((2 << last) - 1);
                if op == 28 || last == 31 {
                    field as u32
                } else {
                    signed(field as u32, last + 1)
                }
            }
            18 | 26 if low == 0 => {
                if last > 15 {
                    return MEANINGLESS;
                }
                let [a, b] = [x % 0x1_0000, x >> 16].map(|half| signed(half, 16) as i32);
                let halves = [a, b].map(|half| self.within(op == 26, last, half));
                halves[1] % 0x1_0000 * 0x1_0000 + halves[0] % 0x1_0000
            }
            _ => {
                let moved = self.operand(op & 2, low, x).0;
                self.within(op >= 24, last, moved as i32)
            }
        };
        self.write(d, value);
        Ok(())
    }

    /// The nearest number that `last` bits hold without a sign, or `last` bits and a sign.
    fn within(&mut self, is_unsigned: bool, last: u32, value: i32) -> u32 {
        let (value, end) = (i64::from(value), 1_i64 << last);
        let lowest = if is_unsigned { 0 } else { -end };
        let nearest = value.max(lowest).min(end - 1);
        self.s.q |= nearest != value;
        nearest as u32
    }

    /// Table A5-13, and in it tables A5-14 and A5-15.
    fn branch_or_control(&mut self, first: u32, second: u32) -> Done {
        let (op, d) = (part(first, 4, 7), register(second, 8));
        let (is_far, links) = (part(second, 12, 1) == 1, part(second, 14, 1) == 1);
        let sign = part(first, 10, 1);
        if is_far {
            // Two bits of the distance are held as "the same as the sign".
            let same = |at: u32| u32::from(part(second, at, 1) == sign);
            let distance = [
                (sign, 24),
                (same(13), 23),
                (same(11), 22),
                (part(first, 0, 10), 12),
                (part(second, 0, 11), 1),
            ];
            let distance = distance.iter().map(|(part, at)| part << at).sum();
            if self.is_before_the_last {
                return MEANINGLESS;
            }
            if links {
                self.s.r[LR] = self.next + 1;
            }
            self.go(self.s.r[PC].wrapping_add(signed(distance, 25)));
            return Ok(());
        }
        if links {
            return UNDEFINED;
        }
        if part(op, 3, 3) != 7 {
            let distance = [
                (sign, 20),
                (part(second, 11, 1), 19),
                (part(second, 13, 1), 18),
                (part(first, 0, 6), 12),
                (part(second, 0, 11), 1),
            ];
            let distance = distance.iter().map(|(part, at)| part << at).sum();
            if self.is_inside {
                return MEANINGLESS;
            }
            if self.fulfils(part(first, 6, 4)) {
                self.go(self.s.r[PC].wrapping_add(signed(distance, 21)));
            }
            return Ok(());
        }
        let (number, n) = (part(second, 0, 8), register(first, 0));
        let exists = matches!(number, 0..=3 | 5..=9 | 16..=20);
        let is_plain = part(second, 13, 1) == 0;
        match op {
            0b011_1000 | 0b011_1001 => {
                let (for_the_greater, for_the_flags) =
                    (part(second, 10, 1) == 1, part(second, 11, 1) == 1);
                let is_mask_right = if number < 4 {
                    for_the_greater || for_the_flags
                } else {
                    for_the_flags && !for_the_greater
                };
                if op & 1 != 0
                    || !is_plain
                    || part(second, 8, 2) != 0
                    || bad(&[n])
                    || !exists
                    || !is_mask_right
                {
                    return MEANINGLESS;
                }
                self.cycles = 2;
                self.write_special(number, for_the_flags, for_the_greater, self.s.r[n]);
            }
            0b011_1110 | 0b011_1111 => {
                if op & 1 != 0 || !is_plain || n != 15 || bad(&[d]) || !exists {
                    return MEANINGLESS;
                }
                self.cycles = 2;
                self.s.r[d] = self.read_special(number);
            }
            0b011_1010 => {
                if d % 8 != 0 {
                    return UNDEFINED;
                }
                if !is_plain || n != 15 || d != 0 || number == 0x14 && self.is_inside {
                    return MEANINGLESS;
                }
                self.hint(number);
            }
            0b011_1011 => {
                let kind = part(second, 4, 4);
                if !matches!(kind, 2 | 4..=6) {
                    return UNDEFINED;
                }
                let option = part(second, 0, 4);
                let stands_alone = kind == 6 || kind == 4 && matches!(option, 0 | 4);
                let is_spoilt = kind == 2 && option != 15;
                if !is_plain || n != 15 || d != 15 || is_spoilt || stands_alone && self.is_inside {
                    return MEANINGLESS;
                }
                match kind {
                    2 => self.s.exclusive = false,
                    6 => self.cycles += self.refill, // what follows an ISB is fetched again
                    _ => {}
                }
            }
            _ => return UNDEFINED, // also UDF.W, which is undefined for ever
        }
        Ok(())
    }

    /// Table A5-21.
    fn store_one(&mut self, first: u32, second: u32) -> Done {
        let (n, t) = (register(first, 0), register(second, 12));
        let bytes = 1 << part(first, 5, 2);
        if bytes == 8 || n == PC {
            return UNDEFINED;
        }
        let Some((addr, moved, is_user)) = self.address(first, second)? else {
            return UNDEFINED;
        };
        let m = register(second, 0);
        let is_by_register = part(first, 7, 1) == 0 && part(second, 11, 1) == 0;
        let is_impossible = t == SP && (bytes < 4 || is_user) || is_by_register && bad(&[m]);
        if t == PC || is_impossible || moved.is_some() && n == t {
            return MEANINGLESS;
        }
        self.cycles = 2;
        self.store(addr, bytes, self.s.r[t])?;
        if let Some(moved) = moved {
            self.write(n, moved);
        }
        Ok(())
    }

    /// The address of a load or store of one item, what its base becomes if it moves, and whether it has the rights of a program
    /// without privilege. `None`: the bits are no instruction.
    #[allow(clippy::type_complexity)]
    fn address(&self, first: u32, second: u32) -> Result<Option<(u32, Option<u32>, bool)>, Stop> {
        let base = self.s.r[register(first, 0)];
        let small = part(second, 0, 8);
        if part(first, 7, 1) == 1 {
            return Ok(Some((base.wrapping_add(part(second, 0, 12)), None, false)));
        }
        let by_register = self.s.r[register(second, 0)] << part(second, 4, 2);
        let (up, down) = (base.wrapping_add(small), base.wrapping_sub(small));
        Ok(Some(match part(second, 8, 4) {
            0 if part(second, 6, 2) == 0 => (base.wrapping_add(by_register), None, false),
            0b1100 => (down, None, false),
            0b1110 => (up, None, true),
            0b1001 => (base, Some(down), false),
            0b1011 => (base, Some(up), false),
            0b1101 => (down, Some(down), false),
            0b1111 => (up, Some(up), false),
            _ => return Ok(None),
        }))
    }

    /// Tables A5-18 to A5-20.
    fn load_one(&mut self, first: u32, second: u32) -> Done {
        let (n, t) = (register(first, 0), register(second, 12));
        let bytes = 1 << part(first, 5, 2);
        let has_sign = part(first, 8, 1) == 1;
        if bytes == 8 || bytes == 4 && has_sign {
            return UNDEFINED;
        }
        let (addr, moved, is_user) = if n == PC {
            let (base, far) = (self.s.r[PC] / 4 * 4, part(second, 0, 12));
            let is_up = part(first, 7, 1) == 1;
            (
                if is_up {
                    base + far
                } else {
                    base.wrapping_sub(far)
                },
                None,
                false,
            )
        } else {
            let Some(address) = self.address(first, second)? else {
                return UNDEFINED;
            };
            address
        };
        let is_by_register = n != PC && part(first, 7, 1) == 0 && part(second, 11, 1) == 0;
        if is_by_register && bad(&[register(second, 0)]) {
            return MEANINGLESS;
        }
        if t == PC && (bytes < 4 || is_user) {
            // The place of a hint: something may soon be read from there.
            return if moved.is_some() || is_user {
                MEANINGLESS
            } else {
                Ok(())
            };
        }
        let is_impossible = t == SP && (bytes < 4 || is_user) || t == PC && self.is_before_the_last;
        if is_impossible || moved.is_some() && n == t {
            return MEANINGLESS;
        }
        self.cycles = 2;
        if t == PC {
            Self::must_fit(addr, 4)?;
        }
        let value = self.load(addr, bytes)?;
        if let Some(moved) = moved {
            self.write(n, moved);
        }
        self.write_loaded(
            t,
            if has_sign {
                signed(value, 8 * bytes)
            } else {
                value
            },
        );
        Ok(())
    }

    /// Tables A5-24 to A5-27.
    fn register_only(&mut self, first: u32, second: u32) -> Done {
        let (n, d, m) = (register(first, 0), register(second, 8), register(second, 0));
        let (kind, op) = (part(second, 4, 4), part(first, 4, 4));
        let (x, y) = (self.s.r[n], self.s.r[m]);
        if register(second, 12) != 15 {
            return UNDEFINED;
        }
        match (op, kind) {
            (0..=7, 0) => {
                if bad(&[d, n, m]) {
                    return MEANINGLESS;
                }
                let (value, carry) = self.shifted(op / 2, x, y % 256);
                self.s.r[d] = self.logic(op % 2 == 1, value, carry);
            }
            (0..=5, 8..=15) => {
                if bad(&[d, m]) || n == SP || kind >= 12 {
                    return MEANINGLESS;
                }
                let turned = y.rotate_right(8 * (kind % 4));
                let field = |at, bits| {
                    let field = part(turned, at, bits);
                    if op % 2 == 0 {
                        signed(field, bits)
                    } else {
                        field
                    }
                };
                // Register 15 says that there is nothing to add to.
                let base = if n == PC { 0 } else { x };
                self.s.r[d] = match op / 2 {
                    0 => base.wrapping_add(field(0, 16)),
                    2 => base.wrapping_add(field(0, 8)),
                    _ => [0, 16]
                        .map(|at| part((base >> at).wrapping_add(field(at, 8)), 0, 16) << at)
                        .iter()
                        .sum(),
                };
            }
            (9, 8..=11) | (11, 8) => {
                if n != m || bad(&[d, m]) {
                    return MEANINGLESS;
                }
                let [b0, b1, b2, b3] = y.to_le_bytes();
                self.s.r[d] = match (op, kind) {
                    (9, 8) => u32::from_be_bytes([b0, b1, b2, b3]),
                    (9, 9) => u32::from_be_bytes([b2, b3, b0, b1]),
                    (9, 10) => (0..32).map(|i| part(y, i, 1) << (31 - i)).sum(),
                    (9, _) => signed(u32::from_be_bytes([0, 0, b0, b1]), 16),
                    _ => (0..32).rev().take_while(|&i| part(y, i, 1) == 0).count() as u32,
                };
            }
            (8 | 9 | 10 | 12 | 13 | 14, 0..=2 | 4..=6) => {
                if bad(&[d, n, m]) {
                    return MEANINGLESS;
                }
                self.s.r[d] = self.side_by_side(op - 8, kind, x, y);
            }
            (8, 8..=11) => {
                if bad(&[d, n, m]) {
                    return MEANINGLESS;
                }
                let mut limited = |value: i64| {
                    let near = value.clamp(i32::MIN.into(), i32::MAX.into());
                    self.s.q |= near != value;
                    near
                };
                let other = limited(i64::from(x as i32) * if kind % 2 == 1 { 2 } else { 1 });
                let whole = i64::from(y as i32) + if kind < 10 { other } else { -other };
                self.s.r[d] = limited(whole) as u32;
            }
            (10, 8) => {
                if bad(&[d, n, m]) {
                    return MEANINGLESS;
                }
                let mut bytes = y.to_le_bytes();
                for (i, byte) in bytes.iter_mut().enumerate() {
                    if self.s.greater >> i & 1 == 1 {
                        *byte = x.to_le_bytes()[i];
                    }
                }
                self.s.r[d] = u32::from_le_bytes(bytes);
            }
            _ => return UNDEFINED,
        }
        Ok(())
    }

    /// Tables A5-25 and A5-26: halves or bytes are added or subtracted each for itself.
    fn side_by_side(&mut self, op: u32, kind: u32, x: u32, y: u32) -> u32 {
        let has_sign = kind < 4;
        let bits = if op.is_multiple_of(4) { 8 } else { 16 };
        let is_crossed = op % 4 == 2;
        let (least, most) = if has_sign {
            (-(1 << (bits - 1)), (1 << (bits - 1)) - 1)
        } else {
            (0, (1 << bits) - 1)
        };
        let (mut result, mut marks) = (0, 0);
        for i in 0..32 / bits {
            let number = |whole, i: u32| {
                let field = part(whole, i * bits, bits);
                if has_sign {
                    signed(field, bits) as i32
                } else {
                    field as i32
                }
            };
            let (a, b) = (number(x, i), number(y, if is_crossed { 1 - i } else { i }));
            // "Add, Subtract" (2) names the upper half first.
            let subtracts = if is_crossed {
                (op == 2) == (i == 0)
            } else {
                op >= 4
            };
            let sum = if subtracts { a - b } else { a + b };
            let field = match kind % 4 {
                0 => sum,
                1 => sum.clamp(least, most),
                _ => sum.div_euclid(2),
            };
            result += part(field as u32, 0, bits) << (i * bits);
            if has_sign && sum >= 0 || !has_sign && (if subtracts { sum >= 0 } else { sum > most })
            {
                marks += ((1 << (bits / 8)) - 1) << (i * bits / 8);
            }
        }
        if kind.is_multiple_of(4) {
            self.s.greater = marks;
        }
        result
    }

    /// Table A5-28.
    fn multiply(&mut self, first: u32, second: u32) -> Done {
        let [n, a, d, m] = [
            register(first, 0),
            register(second, 12),
            register(second, 8),
            register(second, 0),
        ];
        let (op, kind) = (part(first, 4, 3), part(second, 4, 4));
        let kinds = match op {
            1 => 4,
            7 => 1,
            _ => 2,
        };
        if kind >= kinds {
            return UNDEFINED;
        }
        let is_minus = op == 6 || (op, kind) == (0, 1);
        if bad(&[d, n, m]) || a == SP || is_minus && a == PC {
            return MEANINGLESS;
        }
        let (x, y) = (self.s.r[n], self.s.r[m]);
        let whole = |x: u32| i128::from(x as i32);
        let half = |x: u32, i: u32| whole(signed(part(x, 16 * i, 16), 16));
        let other = if a == PC { 0 } else { whole(self.s.r[a]) };
        let exchanged = y.rotate_right(16 * kind);
        let result = match op {
            0 if is_minus => other - whole(x) * whole(y),
            0 => other + whole(x) * whole(y),
            1 => other + half(x, kind / 2) * half(y, kind % 2),
            2 => other + half(x, 0) * half(exchanged, 0) + half(x, 1) * half(exchanged, 1),
            3 => other + (whole(x) * half(y, kind)).div_euclid(0x1_0000),
            4 => other + half(x, 0) * half(exchanged, 0) - half(x, 1) * half(exchanged, 1),
            7 => {
                let distance = |(a, b): (u8, u8)| i128::from(a) - i128::from(b);
                let pairs = x.to_le_bytes().into_iter().zip(y.to_le_bytes());
                other + pairs.map(|pair| distance(pair).abs()).sum::<i128>()
            }
            _ => {
                let product = whole(x) * whole(y);
                let long = (other << 32) + if is_minus { -product } else { product };
                (long + (i128::from(kind) << 31)).div_euclid(1 << 32)
            }
        };
        self.s.r[d] = result as u32;
        // The products of whole words and the distances never set it.
        self.s.q |= matches!(op, 1..=4) && result != whole(result as u32);
        Ok(())
    }

    /// Table A5-29.
    fn multiply_long(&mut self, first: u32, second: u32) -> Done {
        let [n, low, high, m] = [
            register(first, 0),
            register(second, 12),
            register(second, 8),
            register(second, 0),
        ];
        let (x, y) = (self.s.r[n], self.s.r[m]);
        let (op, kind) = (part(first, 4, 3), part(second, 4, 4));
        let has_sign = op % 4 < 2;
        let number = |x: u32| {
            if has_sign {
                i128::from(x as i32)
            } else {
                i128::from(x)
            }
        };
        if matches!((op, kind), (1 | 3, 15)) {
            if low != 15 || bad(&[high, n, m]) {
                return MEANINGLESS;
            }
            if y == 0 && self.s.traps[0] {
                return Err(fault(Fault::DivideByZero));
            }
            // Rust divides towards zero, as the manual asks for.
            let quotient = number(x).checked_div(number(y)).unwrap_or(0);
            let digits = 128 - quotient.unsigned_abs().leading_zeros();
            self.cycles = 2 + digits.div_ceil(3).min(10);
            self.s.r[high] = quotient as u32;
            return Ok(());
        }
        let half = |x: u32, i: u32| i128::from(signed(part(x, 16 * i, 16), 16) as i32);
        let exchanged = y.rotate_right(16 * (kind % 2));
        let (one, two) = (
            half(x, 0) * half(exchanged, 0),
            half(x, 1) * half(exchanged, 1),
        );
        let (above, below) = (self.s.r[high], self.s.r[low]);
        let before = i128::from(u64::from(above) << 32 | u64::from(below));
        let sum = match (op, kind) {
            (0 | 2, 0) => number(x) * number(y),
            (4 | 6, 0) => number(x) * number(y) + before,
            (4, 8..=11) => half(x, kind / 2 % 2) * half(y, kind % 2) + before,
            (4, 12 | 13) => one + two + before,
            (5, 12 | 13) => one - two + before,
            (6, 6) => number(x) * number(y) + i128::from(above) + i128::from(below),
            _ => return UNDEFINED,
        };
        if bad(&[low, high, n, m]) || low == high {
            return MEANINGLESS;
        }
        (self.s.r[low], self.s.r[high]) = (sum as u32, (sum >> 32) as u32);
        Ok(())
    }

    /// Sections B5.2.2 and B5.2.3, for a program that is no exception's.
    fn read_special(&self, number: u32) -> u32 {
        let &State { n, z, c, v, q, .. } = &self.s;
        let stacks = [self.s.r[SP], self.s.other_stack];
        let value = match number {
            0..=3 => {
                let flags = [n, z, c, v, q]
                    .iter()
                    .fold(0, |all, &flag| 2 * all + u32::from(flag));
                return (flags << 27) + (self.s.greater << 16);
            }
            20 => {
                return 4 * u32::from(self.s.unit.is_used())
                    + 2 * u32::from(self.s.process_stack)
                    + u32::from(self.s.without_privilege);
            }
            8 | 9 => stacks[usize::from((number == 9) != self.s.process_stack)],
            16 => u32::from(self.s.masked),
            17 | 18 => self.s.base_priority,
            19 => u32::from(self.s.fault_masked),
            _ => 0,
        };
        if self.s.without_privilege {
            0
        } else {
            value
        }
    }

    fn write_special(
        &mut self,
        number: u32,
        for_the_flags: bool,
        for_the_greater: bool,
        value: u32,
    ) {
        let priority = part(value, 0, 8);
        match number {
            0..=3 => {
                if for_the_flags {
                    [self.s.n, self.s.z, self.s.c, self.s.v, self.s.q] =
                        [31, 30, 29, 28, 27].map(|at| part(value, at, 1) == 1);
                }
                if for_the_greater {
                    self.s.greater = part(value, 16, 4);
                }
            }
            _ if self.s.without_privilege => {}
            8 | 9 if (number == 9) == self.s.process_stack => self.write(SP, value),
            8 | 9 => self.s.other_stack = value / 4 * 4,
            16 => self.s.masked = value % 2 == 1,
            17 => self.s.base_priority = priority,
            18 => {
                let is_stronger = self.s.base_priority == 0 || priority < self.s.base_priority;
                if priority != 0 && is_stronger {
                    self.s.base_priority = priority;
                }
            }
            19 => self.s.fault_masked = value % 2 == 1,
            20 => {
                self.s.without_privilege = value % 2 == 1;
                self.s.unit.mark(part(value, 2, 1) == 1);
                if self.s.process_stack != (part(value, 1, 1) == 1) {
                    self.s.process_stack = !self.s.process_stack;
                    std::mem::swap(&mut self.s.r[SP], &mut self.s.other_stack);
                }
            }
            _ => {}
        }
    }
}

/// Numbers by chance, the same ones in each run (xorshift).
struct Chance(u64);

impl Chance {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as u32
    }

    fn one_in(&mut self, n: u32) -> bool {
        self.next().is_multiple_of(n)
    }

    /// Mostly addresses, else a small number, one at an edge, or any.
    fn value(&mut self) -> u32 {
        let any = self.next();
        match self.next() % 8 {
            0..=2 => 0x2000_0000 + any % 0x1_0000 * 4,
            3 => 0x2000_0000 + any % 0x4_0000,
            4 => any % 40,
            5 => [
                0,
                1,
                0x7FFF_FFFF,
                0x8000_0000,
                u32::MAX,
                0x2FFF_FFF8,
                0x2FFF_FFFE,
                0x3000_0004,
                0x80,
                0x8000,
            ][any as usize % 10],
            _ => any,
        }
    }

    fn state(&mut self) -> (u32, State) {
        let pc = self.next() % 0x0FFF_F000 * 2 + 0x1000;
        let mut r = std::array::from_fn(|_| self.value());
        r[SP] &= !3;
        r[PC] = pc + 4;
        let [n, z, c, v, q, process_stack, event, exclusive] =
            std::array::from_fn(|_| self.next() & 1 != 0);
        // Half of the instructions stand in an IT block: up to three follow, each with the condition or its opposite.
        let mut block = Vec::new();
        if self.one_in(2) {
            let condition = self.next() % 15;
            let others = self.next() % 4;
            block.push(condition);
            block.extend((0..others).map(|_| {
                if condition == 14 {
                    14
                } else {
                    condition ^ self.next() & 1
                }
            }));
        }
        let state = State {
            r,
            other_stack: self.value() & !3,
            n,
            z,
            c,
            v,
            q,
            greater: self.next() % 16,
            masked: self.one_in(2),
            fault_masked: self.one_in(2),
            base_priority: if self.one_in(2) { 0 } else { self.next() % 256 },
            without_privilege: self.one_in(4),
            process_stack,
            exclusive,
            event,
            sleep: Sleep::Awake,
            block,
            traps: [self.one_in(2), self.one_in(4)],
            unit: Unit::chance(self),
        };
        (pc, state)
    }
}

/// The eight bits that hold an IT block (table A7-2).
fn as_bits(block: &[u32]) -> u8 {
    let Some(&condition) = block.first() else {
        return 0;
    };
    // The lowest bit of each condition that follows, then a one, then zeros.
    let mask = block[1..]
        .iter()
        .fold(1, |mask, condition| 2 * mask + condition % 2);
    // The one stands behind the last condition, so the bits are built the other way round here.
    let others = block.len() as u32 - 1;
    let mask = (mask - (1 << others)) * 2 + 1;
    (condition << 4 | mask << (3 - others)) as u8
}

fn into_processor(pc: u32, s: &State, refill: u32) -> Processor {
    let options = Options {
        bit_band: false,
        refill,
        float: s.unit.is_there,
        ..Options::CORTEX_M4
    };
    let mut cpu = Processor::new(options);
    cpu.low.copy_from_slice(&s.r[..13]);
    cpu.sp = [s.r[SP], s.other_stack];
    if s.process_stack {
        cpu.sp.reverse();
    }
    (cpu.lr, cpu.pc, cpu.thumb) = (s.r[LR], pc, true);
    (cpu.n, cpu.z, cpu.c, cpu.v, cpu.q) = (s.n, s.z, s.c, s.v, s.q);
    (cpu.ge, cpu.basepri) = (s.greater as u8, s.base_priority as u8);
    (cpu.primask, cpu.faultmask) = (s.masked, s.fault_masked);
    (cpu.npriv, cpu.spsel) = (s.without_privilege, s.process_stack);
    (cpu.exclusive, cpu.event) = (s.exclusive, s.event);
    cpu.it = as_bits(&s.block);
    let [division, unaligned] = s.traps.map(u32::from);
    cpu.ccr |= division << 4 | unaligned << 3;
    s.unit.put_into(&mut cpu);
    cpu.cost = 1; // as each step begins
    cpu
}

/// What the processor holds now, but for the IT block and the traps, which are compared as bits.
fn out_of(cpu: &Processor, like: &State) -> State {
    let process = usize::from(cpu.spsel);
    State {
        r: std::array::from_fn(|n| cpu.r(n as u32)),
        other_stack: cpu.sp[1 - process],
        n: cpu.n,
        z: cpu.z,
        c: cpu.c,
        v: cpu.v,
        q: cpu.q,
        greater: cpu.ge.into(),
        masked: cpu.primask,
        fault_masked: cpu.faultmask,
        base_priority: cpu.basepri.into(),
        without_privilege: cpu.npriv,
        process_stack: cpu.spsel,
        exclusive: cpu.exclusive,
        event: cpu.event,
        sleep: cpu.sleep,
        block: like.block.clone(),
        traps: like.traps,
        unit: Unit::out_of(&cpu.float, &like.unit),
    }
}

/// One instruction from one state, by both. Whether it was compared to its end.
fn compare(first: u32, second: u32, chance: &mut Chance) -> bool {
    let (pc, before) = chance.state();
    let long = first >> 11 > 0b11100;
    let refill = 1 + chance.next() % 3;
    let mut reading = Reading {
        s: before.clone(),
        next: pc + if long { 4 } else { 2 },
        thumb: true,
        cycles: 1,
        refill,
        stores: Vec::new(),
        private: false,
        is_inside: !before.block.is_empty(),
        is_before_the_last: before.block.len() > 1,
    };
    // An instruction whose condition does not hold does nothing, whatever it is; only a breakpoint does not ask.
    let runs = before
        .block
        .first()
        .is_none_or(|&condition| reading.fulfils(condition));
    if reading.is_inside {
        reading.s.block.remove(0);
    }
    let read = if !runs && first >> 8 != 0xBE {
        Ok(())
    } else if long {
        reading.wide(first, second)
    } else {
        reading.narrow(first)
    };
    if reading.private {
        return false;
    }
    let mut cpu = into_processor(pc, &before, refill);
    let mut memory = Endless {
        code: [first as u16, second as u16],
        pc,
        stores: Vec::new(),
    };
    let done = cpu.instruction(&mut memory);
    let what = format!("{first:04x} {second:04x} at {pc:#x}, refill {refill}, from {before:x?}");
    assert_eq!(done, read, "{what}");
    assert_eq!(memory.stores, reading.stores, "{what}");
    if read.is_ok() {
        assert_eq!(out_of(&cpu, &reading.s), reading.s, "{what}");
        let rest = (cpu.next, cpu.thumb, cpu.cost, cpu.next_it);
        let ours = (
            reading.next,
            reading.thumb,
            reading.cycles,
            as_bits(&reading.s.block),
        );
        assert_eq!(rest, ours, "{what}");
    } else {
        cpu.exclusive = before.exclusive; // the exception that follows takes it away
        let mut before = before;
        before.unit.begun_as(&reading.s.unit);
        assert_eq!(out_of(&cpu, &before), before, "{what}");
        if !matches!(read, Err(Stop::Fault(_))) {
            assert_eq!(cpu.cost, 1, "{what}"); // the time of the access that failed is not known
        }
    }
    read.is_ok() && runs
}

#[test]
fn every_16_bit_instruction_is_what_a_second_reading_says() {
    let mut chance = Chance(0x1234_5678_9ABC_DEF1);
    let mut whole = 0;
    for first in 0..0b11101 << 11 {
        whole += (0..8).filter(|_| compare(first, 0, &mut chance)).count();
    }
    assert!(whole > 250_000, "{whole}");
}

/// Each 32-bit encoding of the definition with fields by chance, and with one bit changed besides.
#[test]
fn the_32_bit_instructions_are_what_a_second_reading_says() {
    let mut chance = Chance(0x0FED_CBA9_8765_4321);
    for pattern in PATTERNS.iter().filter(|pattern| pattern.wide) {
        let mut whole = 0;
        for _ in 0..1_000 {
            let mut op = pattern.value | chance.next() & !pattern.mask;
            // Some name the same register twice, and mean nothing if the two are different.
            if chance.one_in(4) {
                op = pattern.value | (op & 0xFFF0_FFFF | (op & 15) << 16) & !pattern.mask;
            }
            // Few numbers of eight bits are those of a special register.
            if matches!(pattern.name, "msr" | "mrs") && chance.one_in(2) {
                op &= !0xE0;
            }
            // A list of floating-point registers mostly has more words than there are registers.
            if op >> 25 == 0b111_0110 && pattern.name.starts_with('v') && chance.one_in(2) {
                op &= !0xF0 | pattern.value;
            }
            // A bit that has to be as the manual shows it is mostly so.
            if !chance.one_in(8) {
                op = as_shown(pattern.diagram, op);
            }
            whole += usize::from(compare(op >> 16, op & 0xFFFF, &mut chance));
            op ^= 1 << (chance.next() % 32);
            if op >> 27 > 0b11100 {
                compare(op >> 16, op & 0xFFFF, &mut chance);
            }
        }
        // Nothing runs to its end there, but for the few bits that are a narrower row's: a floating-point instruction is one of a coprocessor.
        let has_none = [
            "udf-2",
            "store-nowhere",
            "coprocessor-1",
            "coprocessor-2",
            "coprocessor-none-1",
            "coprocessor-none-2",
            "coprocessor-none-3",
            "coprocessor-none-4",
            "control",
        ];
        let is_short = has_none.contains(&pattern.name);
        let fits = if is_short { whole < 40 } else { whole > 9 };
        assert!(fits, "{}: {whole}", pattern.name);
    }
}

/// The instruction with the bits that the diagram has in parentheses.
fn as_shown(diagram: &str, op: u32) -> u32 {
    let (mut at, mut op) = (32, op);
    let mut rest = diagram;
    while let Some(sign) = rest.chars().next() {
        let length = match sign {
            '(' => {
                at -= 1;
                op = op & !(1 << at) | u32::from(rest.starts_with("(1)")) << at;
                3
            }
            '0' | '1' => {
                at -= 1;
                1
            }
            ' ' | '/' => 1,
            _ => {
                let end = rest.find(' ').unwrap_or(rest.len());
                let field = &rest[..end];
                let field = field.split('(').next().expect("a name");
                let (_, width) = field.split_once(':').expect("a width");
                at -= width.parse::<u32>().expect("a number");
                field.len()
            }
        };
        rest = &rest[length..];
    }
    assert_eq!(at, 0, "{diagram}");
    op
}

/// Bits by chance: most are no instruction, or another one than those above.
#[test]
fn whatever_32_bits_are_they_mean_what_a_second_reading_says() {
    let mut chance = Chance(0x0BAD_CAFE_1234_5677);
    for first in 0b11101 << 11..1 << 16 {
        for _ in 0..16 {
            let second = chance.next() & 0xFFFF;
            compare(first, second, &mut chance);
        }
    }
}

/// What only the DSP extension has (the column "Variant" of tables A5-13 and A5-24 to A5-29): undefined in a Cortex-M3, whatever its registers.
#[test]
fn a_processor_without_the_dsp_extension_does_not_have_its_instructions() {
    let mut chance = Chance(0x0246_8ACE_1357_9BDF);
    let mut only = 0;
    // MSR is there. With GE among what it writes, it has no meaning without the extension (§B5.2.3).
    let is_asked = |pattern: &&Pattern| pattern.wide && pattern.name != "msr";
    for pattern in PATTERNS.iter().filter(is_asked) {
        let differs = (0..50).any(|_| {
            let op = as_shown(
                pattern.diagram,
                pattern.value | chance.next() & !pattern.mask,
            );
            let fits = |other: &&Pattern| other.wide && op & other.mask == other.value;
            if PATTERNS.iter().find(fits).map(|first| first.name) != Some(pattern.name) {
                return false; // a narrower row's: SSAT with a shift of 0 to the right is SSAT16
            }
            let (pc, before) = chance.state();
            let mut memory = Endless {
                code: [(op >> 16) as u16, op as u16],
                pc,
                stores: Vec::new(),
            };
            let [with, without] = [true, false].map(|dsp| {
                let mut cpu = into_processor(pc, &before, 1);
                (cpu.it, cpu.options.dsp) = (0, dsp);
                cpu.instruction(&mut memory)
            });
            assert!(with == without || without == UNDEFINED, "{}", pattern.name);
            with != without
        });
        only += u32::from(differs);
    }
    // 36 side by side, 4 that stop at the limits, SEL, 8 that extend, 13 products, 4 long ones, PKH, SSAT16 and USAT16
    assert_eq!(only, 69);
}
