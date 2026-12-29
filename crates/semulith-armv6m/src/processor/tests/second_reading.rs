//! A second reading of the manual, compared with the engine on every 16-bit instruction and on the 32-bit ones.
//!
//! The definition was written from the diagrams and the pseudocode of chapter A6. This reading is written from the decoding tables of chapter
//! A5 (tables A5-1 to A5-11), from the manual's words for the arithmetic, in wider integers than the processor has, and for the cycles from
//! table 3-1 of the Cortex-M0+ manual. The same person wrote both, so a sentence that was misunderstood twice is not found here: that
//! is what `scripts/compare_armv6m.py` is for, which asks QEMU.

use crate::processor::{Processor, Sleep, Stop};
use crate::testing::M0P;
use semulith_core::env::{BoundaryError, Environment, Failure, Request, Response};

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
    (0..bytes).map(|i| byte(addr + i) << (8 * i)).sum()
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
                Response::Load(little_endian(addr, width.bytes() as u32).into())
            }
            Request::Store { width, addr, data } => {
                let addr = there(addr)?;
                self.stores.push((addr, width.bytes() as u32, data as u32));
                Response::StoreDone
            }
            _ => unreachable!("{request:?}"),
        })
    }
}

/// What a program can see of the processor.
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
    masked: bool,
    without_privilege: bool,
    process_stack: bool,
    event: bool,
    sleep: Sleep,
}

/// The state, and what the instruction gives besides.
struct Reading {
    s: State,
    next: u32,
    thumb: bool,
    cycles: u32,
    stores: Vec<(u32, u32, u32)>,
    /// An access to the processor's own registers, which are not compared here.
    private: bool,
}

const SP: usize = 13;
const LR: usize = 14;
const PC: usize = 15;

fn signed(value: u32, bits: u32) -> u32 {
    let half = 1 << (bits - 1);
    if value >= half {
        value.wrapping_sub(2 * half)
    } else {
        value
    }
}

impl Reading {
    fn result(&mut self, value: u32) -> u32 {
        (self.s.n, self.s.z) = ((value as i32) < 0, value == 0);
        value
    }

    /// "Carry" is an unsigned sum that does not fit, "overflow" a signed one.
    fn sum(&mut self, x: u32, y: u32, carry: bool) -> u32 {
        let unsigned = u64::from(x) + u64::from(y) + u64::from(carry);
        let with_sign = i64::from(x as i32) + i64::from(y as i32) + i64::from(carry);
        let value = self.result(unsigned as u32);
        self.s.c = unsigned > u64::from(u32::MAX);
        self.s.v = with_sign != i64::from(value as i32);
        value
    }

    fn minus(&mut self, x: u32, y: u32) -> u32 {
        self.sum(x, !y, true)
    }

    /// Left, right, right with the sign, round: the value stands in the upper or the lower half of 64 bits, and the carry beside it.
    fn shift(&mut self, kind: u32, x: u32, by: u32) -> u32 {
        if by > 0 {
            let far = by.min(33);
            let high = i64::from(x as i32) << 32;
            let (value, carry) = match kind {
                0 => (u64::from(x) << far, 32),
                1 => ((high as u64) >> far, 31),
                2 => ((high >> far) as u64, 31),
                _ => (((high as u64) | u64::from(x)) >> ((by - 1) % 32 + 1), 31),
            };
            self.s.c = value & 1 << carry != 0;
            let x = if kind == 1 || kind == 2 {
                value >> 32
            } else {
                value
            };
            return self.result(x as u32);
        }
        self.result(x)
    }

    fn may(&mut self, addr: u32, bytes: u32) -> Result<(), Stop> {
        self.private |= addr.is_multiple_of(bytes) && (0xE000_0000..=0xE00F_FFFF).contains(&addr);
        if !addr.is_multiple_of(bytes) || absent(addr) || self.private {
            return Err(Stop::Fault);
        }
        Ok(())
    }

    fn load(&mut self, addr: u32, bytes: u32) -> Result<u32, Stop> {
        self.may(addr, bytes)?;
        Ok(little_endian(addr, bytes))
    }

    fn store(&mut self, addr: u32, bytes: u32, value: u32) -> Result<(), Stop> {
        self.may(addr, bytes)?;
        let kept = u64::from(value) % (1 << (8 * bytes));
        self.stores.push((addr, bytes, kept as u32));
        Ok(())
    }

    /// A write to any register but the last; the stack pointer has no lowest two bits.
    fn write(&mut self, d: usize, value: u32) {
        self.s.r[d] = if d == SP { value / 4 * 4 } else { value };
    }

    /// A write to any register, with the time it takes.
    fn write_any(&mut self, d: usize, value: u32) {
        if d == PC {
            (self.next, self.cycles) = (value / 2 * 2, 2);
        } else {
            self.write(d, value);
        }
    }

    fn exchange(&mut self, target: u32) {
        (self.next, self.thumb) = (target / 2 * 2, target % 2 == 1);
    }

    /// Table A5-1.
    fn narrow(&mut self, h: u32) -> Result<(), Stop> {
        let middle = (h >> 8 & 7) as usize;
        let words = 4 * (h & 0xFF);
        let here = self.s.r[PC] / 4 * 4;
        match h >> 10 {
            0..=15 => self.shift_add_compare(h),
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
            52..=55 => match h >> 8 & 15 {
                14 => return Err(Stop::Undefined),
                15 => return Err(Stop::SupervisorCall),
                condition => {
                    if self.fulfils(condition) {
                        self.next = self.s.r[PC].wrapping_add(signed(2 * (h & 0xFF), 9));
                        self.cycles = 2;
                    }
                }
            },
            _ => {
                self.next = self.s.r[PC].wrapping_add(signed(2 * (h & 0x7FF), 12));
                self.cycles = 2;
            }
        }
        Ok(())
    }

    /// Table A6-1, in its order.
    fn fulfils(&self, condition: u32) -> bool {
        let State { n, z, c, v, .. } = self.s;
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
        ][condition as usize]
    }

    /// Table A5-2.
    fn shift_add_compare(&mut self, h: u32) {
        let [a, b, c, middle] = [0, 3, 6, 8].map(|at| (h >> at & 7) as usize);
        let (by, small, large) = (h >> 6 & 31, h >> 6 & 7, h & 0xFF);
        let (x, y, m) = (self.s.r[b], self.s.r[c], self.s.r[middle]);
        match h >> 9 & 31 {
            0..=3 => self.s.r[a] = self.shift(0, x, by),
            kind @ 4..=11 => self.s.r[a] = self.shift(kind / 4, x, if by == 0 { 32 } else { by }),
            12 => self.s.r[a] = self.sum(x, y, false),
            13 => self.s.r[a] = self.minus(x, y),
            14 => self.s.r[a] = self.sum(x, small, false),
            15 => self.s.r[a] = self.minus(x, small),
            16..=19 => self.s.r[middle] = self.result(large),
            20..=23 => _ = self.minus(m, large),
            24..=27 => self.s.r[middle] = self.sum(m, large, false),
            _ => self.s.r[middle] = self.minus(m, large),
        }
    }

    /// Table A5-3.
    fn data_processing(&mut self, h: u32) {
        let (d, m) = ((h & 7) as usize, (h >> 3 & 7) as usize);
        let (x, y, carry) = (self.s.r[d], self.s.r[m], self.s.c);
        self.s.r[d] = match h >> 6 & 15 {
            0 => self.result(x & y),
            1 => self.result(x ^ y),
            2 => self.shift(0, x, y % 256),
            3 => self.shift(1, x, y % 256),
            4 => self.shift(2, x, y % 256),
            5 => self.sum(x, y, carry),
            6 => self.sum(x, !y, carry),
            7 => self.shift(3, x, y % 256),
            8 => {
                self.result(x & y);
                x
            }
            9 => self.minus(0, y),
            10 => {
                self.minus(x, y);
                x
            }
            11 => {
                self.sum(x, y, false);
                x
            }
            12 => self.result(x | y),
            13 => self.result((u64::from(x) * u64::from(y)) as u32),
            14 => self.result(x & !y),
            _ => self.result(!y),
        };
    }

    /// Table A5-4.
    fn special_data(&mut self, h: u32) -> Result<(), Stop> {
        let (d, m) = ((h >> 4 & 8 | h & 7) as usize, (h >> 3 & 15) as usize);
        let (x, y) = (self.s.r[d], self.s.r[m]);
        match h >> 8 & 3 {
            0 if d == PC && m == PC => return Err(Stop::Unpredictable),
            0 => self.write_any(d, x.wrapping_add(y)),
            1 if d < 8 && m < 8 || d == PC || m == PC => return Err(Stop::Unpredictable),
            1 => _ = self.minus(x, y),
            2 => self.write_any(d, y),
            _ if h & 7 != 0 || m == PC => return Err(Stop::Unpredictable),
            _ => {
                if h & 0x80 != 0 {
                    self.s.r[LR] = self.next + 1;
                }
                self.exchange(y);
                self.cycles = 2;
            }
        }
        Ok(())
    }

    /// Table A5-5.
    fn load_or_store(&mut self, h: u32) -> Result<(), Stop> {
        let (t, n, m) = (
            (h & 7) as usize,
            (h >> 3 & 7) as usize,
            (h >> 6 & 7) as usize,
        );
        let (group, second) = (h >> 12, h >> 9 & 7);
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
            (
                self.s.r[SP].wrapping_add(4 * (h & 0xFF)),
                (h >> 8 & 7) as usize,
            )
        } else {
            (self.s.r[n].wrapping_add(bytes * (h >> 6 & 31)), t)
        };
        if second < 4 {
            return self.store(addr, bytes, self.s.r[t]);
        }
        self.s.r[t] = self.load(addr, bytes)?;
        Ok(())
    }

    /// STM and LDM: a word for each register of the list, the lowest one first.
    fn several(&mut self, h: u32, n: usize) -> Result<(), Stop> {
        let list: Vec<usize> = (0..8).filter(|i| h & 1 << i != 0).collect();
        if list.is_empty() {
            return Err(Stop::Unpredictable);
        }
        let start = self.s.r[n];
        let end = start.wrapping_add(4 * list.len() as u32);
        if h & 0x800 == 0 {
            self.store_all(start, &list)?;
            self.s.r[n] = end;
        } else {
            let values = self.load_all(start, list.len())?;
            self.s.r[n] = end;
            for (&i, value) in list.iter().zip(values) {
                self.s.r[i] = value; // a base that is in the list keeps what was loaded
            }
        }
        self.cycles = 1 + list.len() as u32;
        Ok(())
    }

    fn store_all(&mut self, start: u32, list: &[usize]) -> Result<(), Stop> {
        for (i, &register) in (0..).zip(list) {
            self.store(start.wrapping_add(4 * i), 4, self.s.r[register])?;
        }
        Ok(())
    }

    fn load_all(&mut self, start: u32, words: usize) -> Result<Vec<u32>, Stop> {
        (0..words as u32)
            .map(|i| self.load(start.wrapping_add(4 * i), 4))
            .collect()
    }

    /// Table A5-6; what it does not name is undefined.
    fn miscellaneous(&mut self, h: u32) -> Result<(), Stop> {
        let (d, y) = ((h & 7) as usize, self.s.r[(h >> 3 & 7) as usize]);
        let [b0, b1, b2, b3] = y.to_le_bytes();
        match h >> 5 & 127 {
            0..=3 => self.write(SP, self.s.r[SP].wrapping_add(4 * (h & 127))),
            4..=7 => self.write(SP, self.s.r[SP].wrapping_sub(4 * (h & 127))),
            16 | 17 => self.s.r[d] = signed(y % 0x1_0000, 16),
            18 | 19 => self.s.r[d] = signed(y % 0x100, 8),
            20 | 21 => self.s.r[d] = y % 0x1_0000,
            22 | 23 => self.s.r[d] = y % 0x100,
            32..=47 => {
                let mut list: Vec<usize> = (0..8).filter(|i| h & 1 << i != 0).collect();
                list.extend((h & 0x100 != 0).then_some(LR));
                if list.is_empty() {
                    return Err(Stop::Unpredictable);
                }
                let low = self.s.r[SP].wrapping_sub(4 * list.len() as u32);
                self.store_all(low, &list)?;
                self.s.r[SP] = low;
                self.cycles = 1 + list.len() as u32;
            }
            51 if h & 15 != 2 => return Err(Stop::Unpredictable),
            51 => self.s.masked = h & 16 != 0,
            80 | 81 => self.s.r[d] = u32::from_be_bytes([b0, b1, b2, b3]),
            82 | 83 => self.s.r[d] = u32::from_be_bytes([b2, b3, b0, b1]),
            86 | 87 => self.s.r[d] = signed(u32::from_be_bytes([0, 0, b0, b1]), 16),
            96..=111 => {
                let mut list: Vec<usize> = (0..8).filter(|i| h & 1 << i != 0).collect();
                list.extend((h & 0x100 != 0).then_some(PC));
                if list.is_empty() {
                    return Err(Stop::Unpredictable);
                }
                let start = self.s.r[SP];
                let values = self.load_all(start, list.len())?;
                self.s.r[SP] = start.wrapping_add(4 * list.len() as u32);
                self.cycles = 1 + list.len() as u32;
                for (&i, value) in list.iter().zip(values) {
                    if i == PC {
                        self.exchange(value);
                        self.cycles = 3 + list.len() as u32;
                    } else {
                        self.s.r[i] = value;
                    }
                }
            }
            112..=119 => return Err(Stop::Breakpoint(h & 0xFF)),
            120..=127 if h & 15 != 0 => return Err(Stop::Undefined), // IT, which this architecture has not
            120..=127 => match h >> 4 & 15 {
                2 => (self.s.sleep, self.cycles) = (Sleep::Event, 2),
                3 => (self.s.sleep, self.cycles) = (Sleep::Interrupt, 2),
                4 => self.s.event = true,
                _ => {}
            },
            _ => return Err(Stop::Undefined),
        }
        Ok(())
    }

    /// Tables A5-9 to A5-11. A bit in parentheses in the manual has to be as it says, or the instruction has no meaning.
    fn wide(&mut self, first: u32, second: u32) -> Result<(), Stop> {
        let (op1, op2) = (first >> 4 & 127, second >> 12 & 7);
        if first >> 11 != 0b11110 || second >> 15 == 0 {
            return Err(Stop::Undefined);
        }
        self.cycles = 3;
        let (register, special) = ((first & 15) as usize, second & 0xFF);
        let meaningful =
            register != SP && register != PC && matches!(special, 0..=3 | 5..=9 | 16 | 20);
        match (op2, op1) {
            (0 | 2, 0b011_1000 | 0b011_1001) => {
                if op2 != 0 || op1 & 1 != 0 || second >> 8 & 15 != 8 || !meaningful {
                    return Err(Stop::Unpredictable);
                }
                self.write_special(special, self.s.r[register]);
            }
            (0 | 2, 0b011_1011) => {
                if !matches!(second >> 4 & 15, 4..=6) {
                    return Err(Stop::Undefined);
                }
                if op2 != 0 || register != 15 || second >> 8 & 15 != 15 {
                    return Err(Stop::Unpredictable);
                }
            }
            (0 | 2, 0b011_1110 | 0b011_1111) => {
                let d = (second >> 8 & 15) as usize;
                let named = matches!(special, 0..=3 | 5..=9 | 16 | 20);
                if op2 != 0 || op1 & 1 != 0 || register != 15 || d == SP || d == PC || !named {
                    return Err(Stop::Unpredictable);
                }
                self.s.r[d] = self.read_special(special);
            }
            (5 | 7, _) => {
                // Two bits of the offset are held as "the same as the sign".
                let sign = first >> 10 & 1;
                let same = |at: u32| u32::from(second >> at & 1 == sign);
                let offset = [
                    (sign, 24),
                    (same(13), 23),
                    (same(11), 22),
                    (first & 0x3FF, 12),
                    (second & 0x7FF, 1),
                ];
                let offset = offset.iter().map(|(part, at)| part << at).sum();
                self.s.r[LR] = self.next + 1;
                self.next = self.s.r[PC].wrapping_add(signed(offset, 25));
            }
            _ => return Err(Stop::Undefined), // also UDF.W, which is undefined for ever
        }
        Ok(())
    }

    /// Sections B4.2.2 and B4.2.3, for a program that is no exception's and has privilege.
    fn read_special(&self, number: u32) -> u32 {
        let State { n, z, c, v, .. } = self.s;
        let stacks = [self.s.r[SP], self.s.other_stack];
        match number {
            0..=3 => {
                [n, z, c, v]
                    .iter()
                    .fold(0, |all, &flag| 2 * all + u32::from(flag))
                    << 28
            }
            8 | 9 => stacks[usize::from((number == 9) != self.s.process_stack)],
            16 => u32::from(self.s.masked),
            20 => 2 * u32::from(self.s.process_stack),
            _ => 0,
        }
    }

    fn write_special(&mut self, number: u32, value: u32) {
        match number {
            0..=3 => {
                [self.s.n, self.s.z, self.s.c, self.s.v] =
                    [31, 30, 29, 28].map(|at| value & 1 << at != 0)
            }
            8 | 9 if (number == 9) == self.s.process_stack => self.write(SP, value),
            8 | 9 => self.s.other_stack = value / 4 * 4,
            16 => self.s.masked = value % 2 == 1,
            20 => {
                self.s.without_privilege = value % 2 == 1;
                if self.s.process_stack != (value & 2 != 0) {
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

    /// Mostly addresses, else a small number, one at an edge, or any.
    fn value(&mut self) -> u32 {
        let any = self.next();
        match self.next() % 8 {
            0..=3 => 0x2000_0000 + any % 0x1_0000 * 4,
            4 => any % 40,
            5 => [
                0,
                1,
                0x7FFF_FFFF,
                0x8000_0000,
                u32::MAX,
                0x2FFF_FFF8,
                0x80,
                0x8000,
            ][any as usize % 8],
            _ => any,
        }
    }

    fn state(&mut self) -> (u32, State) {
        let pc = self.next() % 0x1000_0000 * 2;
        let mut r = std::array::from_fn(|_| self.value());
        r[SP] &= !3;
        r[PC] = pc + 4;
        let [n, z, c, v, masked, process_stack, event, _] =
            std::array::from_fn(|_| self.next() & 1 != 0);
        let state = State {
            r,
            other_stack: self.value() & !3,
            n,
            z,
            c,
            v,
            masked,
            without_privilege: false,
            process_stack,
            event,
            sleep: Sleep::Awake,
        };
        (pc, state)
    }
}

fn into_processor(pc: u32, s: &State) -> Processor {
    let mut cpu = Processor::new(M0P);
    cpu.low.copy_from_slice(&s.r[..13]);
    cpu.sp = [s.r[SP], s.other_stack];
    if s.process_stack {
        cpu.sp.reverse();
    }
    (cpu.lr, cpu.pc, cpu.thumb) = (s.r[LR], pc, true);
    (cpu.n, cpu.z, cpu.c, cpu.v) = (s.n, s.z, s.c, s.v);
    (cpu.primask, cpu.spsel, cpu.event) = (s.masked, s.process_stack, s.event);
    cpu.cost = 1; // as each step begins
    cpu
}

fn out_of(cpu: &Processor) -> State {
    let process = usize::from(cpu.spsel);
    State {
        r: std::array::from_fn(|n| cpu.r(n as u32)),
        other_stack: cpu.sp[1 - process],
        n: cpu.n,
        z: cpu.z,
        c: cpu.c,
        v: cpu.v,
        masked: cpu.primask,
        without_privilege: cpu.npriv,
        process_stack: cpu.spsel,
        event: cpu.event,
        sleep: cpu.sleep,
    }
}

/// One instruction from one state, by both. Whether it was compared to its end.
fn compare(first: u32, second: u32, chance: &mut Chance) -> bool {
    let (pc, before) = chance.state();
    let long = first >> 11 > 0b11100;
    let mut reading = Reading {
        s: before.clone(),
        next: pc + if long { 4 } else { 2 },
        thumb: true,
        cycles: 1,
        stores: Vec::new(),
        private: false,
    };
    if first == 0xBF20 {
        reading.s.event = false; // an event that was there is used up, and nobody waits
    }
    let read = if long {
        reading.wide(first, second)
    } else {
        reading.narrow(first)
    };
    if first == 0xBF20 && before.event {
        reading.s.sleep = Sleep::Awake;
    }
    if reading.private {
        return false;
    }
    let mut cpu = into_processor(pc, &before);
    let mut memory = Endless {
        code: [first as u16, second as u16],
        pc,
        stores: Vec::new(),
    };
    let done = cpu.instruction(&mut memory);
    let what = format!("{first:04x} {second:04x} at {pc:#x} from {before:x?}");
    assert_eq!(done, read, "{what}");
    assert_eq!(memory.stores, reading.stores, "{what}");
    if read.is_ok() {
        assert_eq!(out_of(&cpu), reading.s, "{what}");
        let rest = (cpu.next, cpu.thumb, cpu.cost);
        assert_eq!(
            rest,
            (reading.next, reading.thumb, reading.cycles),
            "{what}"
        );
    } else {
        assert_eq!(out_of(&cpu), before, "{what}");
        if read != Err(Stop::Fault) {
            assert_eq!(cpu.cost, 1, "{what}"); // the time of the access that failed is not known
        }
    }
    read.is_ok()
}

#[test]
fn every_16_bit_instruction_is_what_a_second_reading_says() {
    let mut chance = Chance(0x1234_5678_9ABC_DEF1);
    let mut whole = 0;
    for first in 0..0b11101 << 11 {
        whole += (0..8).filter(|_| compare(first, 0, &mut chance)).count();
    }
    assert!(whole > 300_000, "{whole}");
}

#[test]
fn the_32_bit_instructions_are_what_a_second_reading_says() {
    let mut chance = Chance(0x0FED_CBA9_8765_4321);
    for first in 0b11101 << 11..1 << 16 {
        for _ in 0..8 {
            let second = chance.next() & 0xFFFF;
            compare(first, second, &mut chance);
        }
    }
    // The few that are not BL: each beginning with ends that have a meaning, and with one bit of them changed.
    let ends = |chance: &mut Chance| {
        let special =
            [0, 1, 2, 3, 5, 6, 7, 8, 9, 16, 20, 4, 10, 17, 21, 255][chance.next() as usize % 16];
        [
            0x8800 | special,
            0x8000 | chance.next() & 0xF00 | special,
            0x8F40 | chance.next() & 0x3F,
            0xA000 | chance.next() & 0xFFF,
        ]
    };
    for first in [
        0xF380..0xF3A0,
        0xF3B0..0xF3C0,
        0xF3E0..0xF400,
        0xF7F0..0xF800,
    ]
    .into_iter()
    .flatten()
    {
        for _ in 0..64 {
            for end in ends(&mut chance) {
                compare(first, end, &mut chance);
                compare(first, end ^ 1 << (chance.next() % 16), &mut chance);
            }
        }
    }
}
