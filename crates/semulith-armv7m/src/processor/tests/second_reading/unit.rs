//! The second reading of the floating-point instructions, from the decoding tables of chapter A6 (A6-4 to A6-9). What the arithmetic gives is
//! taken from `crate::float`, which has judges of its own; here it is seen which numbers go into it, and what becomes of the result.

use super::*;
use crate::float;
use crate::fpu::Unit as Registers;

/// The floating-point unit, if there is one. No registers of an interrupted program wait in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Unit {
    pub(super) is_there: bool,
    s: [u32; 32],
    status: u32,
    /// The program has used the unit.
    is_used: bool,
    /// CPACR for the unit: nobody, programs with privilege, a value without a meaning, all.
    access: u32,
    /// FPCCR.ASPEN.
    is_marked: bool,
    /// FPDSCR.
    first: u32,
}

impl Unit {
    pub(super) fn chance(chance: &mut Chance) -> Self {
        let is_there = !chance.one_in(4);
        if !is_there {
            return Self {
                is_there,
                s: [0; 32],
                status: 0,
                is_used: false,
                access: 0,
                is_marked: false,
                first: 0,
            };
        }
        Self {
            is_there,
            s: std::array::from_fn(|_| chance.number()),
            status: chance.next() & 0xF7C0_009F,
            is_used: chance.one_in(2),
            access: if chance.one_in(6) {
                chance.next() % 4
            } else {
                3
            },
            is_marked: !chance.one_in(4),
            first: chance.next() & 0x07C0_0000,
        }
    }

    pub(super) fn put_into(&self, cpu: &mut Processor) {
        if !self.is_there {
            return;
        }
        cpu.set_float_register(0xD88, self.access * 0x0050_0000);
        cpu.set_float_register(0xF34, u32::from(self.is_marked) << 31);
        cpu.set_float_register(0xF3C, self.first);
        cpu.set_fpscr(self.status);
        (cpu.float.s, cpu.float.active) = (self.s, self.is_used);
    }

    pub(super) fn out_of(registers: &Registers, like: &Self) -> Self {
        Self {
            s: registers.s,
            status: registers.status,
            is_used: registers.active,
            ..like.clone()
        }
    }

    pub(super) fn is_used(&self) -> bool {
        self.is_used
    }

    /// A program writes the mark itself (CONTROL.FPCA), if there is a unit.
    pub(super) fn mark(&mut self, is_used: bool) {
        self.is_used = is_used && self.is_there;
    }

    /// A failed access leaves everything as it was, but the program has begun to use the unit.
    pub(super) fn begun_as(&mut self, reading: &Self) {
        (self.status, self.is_used) = (reading.status, reading.is_used);
    }
}

impl Chance {
    /// A number of single precision: any, or a zero, one, an infinity, a NaN that signals, a very small one, two halves.
    fn number(&mut self) -> u32 {
        let any = self.next();
        let special = [
            0,
            0x3F80_0000,
            0x7F80_0000,
            0x7FA0_0000,
            0x0000_1234,
            0x4900_0000,
            0x3C00_7C01,
            0x4F00_0000,
        ];
        if any.is_multiple_of(2) {
            special[self.next() as usize % 8] | any & 0x8000_0000
        } else {
            self.next()
        }
    }
}

/// Table A6-4: a number of five bits, whose lowest bit stands apart.
fn single(four: u32, lowest: u32) -> usize {
    (2 * four + lowest) as usize
}

const MINUS: u32 = 1 << 31;

impl Reading {
    /// Table A5-30 and the note below it, then the tables of chapter A6. The unit is the coprocessors 10 and 11.
    pub(super) fn coprocessor(&mut self, first: u32, second: u32) -> Done {
        let is_ours = part(second, 9, 3) == 0b101;
        let is_open = match self.s.unit.access {
            0 => false,
            1 => !self.s.without_privilege,
            3 => true,
            _ if is_ours && self.s.unit.is_there => return MEANINGLESS,
            _ => false,
        };
        if !is_ours || !self.s.unit.is_there || !is_open {
            return Err(fault(Fault::NoCoprocessor));
        }
        let opcode = part(first, 4, 5);
        match (part(first, 12, 1), part(first, 8, 4)) {
            (0, 0b1110) if part(second, 4, 1) == 0 => self.float_arithmetic(first, second),
            (0, 0b1110) => self.move_one_word(first, second),
            (0, 0b1100) if part(opcode, 1, 4) == 0b0010 => self.move_two_words(first, second),
            (0, 0b1100 | 0b1101) => self.float_load_or_store(opcode, first, second),
            _ => UNDEFINED,
        }
    }

    /// "ExecuteFPCheck": the first instruction for the unit marks its program, and takes the ways to work from FPDSCR.
    fn use_unit(&mut self) {
        let unit = &mut self.s.unit;
        if unit.is_marked && !unit.is_used {
            unit.is_used = true;
            let ways = 0b11111 << 22;
            unit.status = unit.status - (unit.status & ways) + unit.first;
        }
    }

    /// Table A6-5, for single precision.
    fn float_arithmetic(&mut self, first: u32, second: u32) -> Done {
        if part(second, 8, 1) == 1 {
            return UNDEFINED; // double precision
        }
        let d = single(part(second, 12, 4), part(first, 6, 1));
        let n = single(part(first, 0, 4), part(second, 7, 1));
        let m = single(part(second, 0, 4), part(second, 5, 1));
        let op = part(second, 6, 1) == 1;
        let before = self.s.unit.clone();
        self.use_unit();
        let unit = &mut self.s.unit;
        let [of_d, of_n, of_m] = [d, n, m].map(|register| unit.s[register]);
        let status = &mut unit.status;
        let turned = |value: u32, turns: bool| if turns { value ^ MINUS } else { value };
        let mut cycles = 1;
        let opcode = part(first, 7, 1) * 4 + part(first, 4, 2);
        let result = match (opcode, op) {
            // VMLA, VMLS: d + n × m, d − n × m. VNMLS, VNMLA: the same with −d.
            (0b000 | 0b001, _) => {
                cycles = 3;
                let product = float::mul(of_n, of_m, status);
                float::add(turned(of_d, opcode == 1), turned(product, op), status)
            }
            // VMUL, VNMUL
            (0b010, _) => turned(float::mul(of_n, of_m, status), op),
            (0b011, false) => float::add(of_n, of_m, status),
            (0b011, true) => float::sub(of_n, of_m, status),
            (0b100, false) => {
                cycles = 14;
                float::div(of_n, of_m, status)
            }
            // VFNMS, VFNMA with −d; VFMA, VFMS with d. The second of each pair has −n.
            (0b101 | 0b110, _) => {
                cycles = 3;
                float::mul_add(
                    turned(of_d, opcode == 0b101),
                    turned(of_n, op),
                    of_m,
                    status,
                )
            }
            (0b111, _) => match self.float_with_one(first, second, [of_d, of_m]) {
                Ok((value, time)) => {
                    cycles = time;
                    value
                }
                Err(stop) => {
                    self.s.unit = before;
                    return Err(stop);
                }
            },
            _ => {
                self.s.unit = before;
                return UNDEFINED;
            }
        };
        self.s.unit.s[d] = result;
        self.cycles = cycles;
        Ok(())
    }

    /// The rest of table A6-5: instructions with one operand. The result, and the cycles.
    fn float_with_one(
        &mut self,
        first: u32,
        second: u32,
        [of_d, of_m]: [u32; 2],
    ) -> Result<(u32, u32), Stop> {
        let status = &mut self.s.unit.status;
        let (opc2, opc3) = (part(first, 0, 4), part(second, 6, 2));
        if opc3.is_multiple_of(2) {
            // VMOV (immediate): (-1)^S × 2^exp × mantissa, by the note of table A6-6.
            if part(second, 5, 1) + part(second, 7, 1) != 0 {
                return Err(Stop::Unpredictable);
            }
            let exponent = (part(opc2, 2, 1) ^ 1) * 4 + part(opc2, 0, 2);
            let mantissa = f64::from(16 + part(second, 0, 4)) / 16.0;
            let value = 2.0_f64.powi(exponent as i32 - 3) * mantissa;
            let value = if part(opc2, 3, 1) == 1 { -value } else { value };
            return Ok(((value as f32).to_bits(), 1));
        }
        let upper = part(opc3, 1, 1) == 1;
        Ok(match (opc2, upper) {
            (0b0000, false) => (of_m, 1),
            (0b0000, true) => (of_m % MINUS, 1),
            (0b0001, false) => (of_m ^ MINUS, 1),
            (0b0001, true) => (float::sqrt(of_m, status), 14),
            // VCVTB, VCVTT
            (0b0010, _) => (
                float::from_half(part(of_m, 16 * part(opc3, 1, 1), 16), status),
                1,
            ),
            (0b0011, _) => {
                let half = float::to_half(of_m, status);
                let halves = if upper {
                    [part(of_d, 0, 16), half]
                } else {
                    [half, of_d >> 16]
                };
                (halves[1] * 0x1_0000 + halves[0], 1)
            }
            // VCMP, VCMPE, with a register or with 0
            (0b0100 | 0b0101, _) => {
                let mut other = of_m;
                if opc2 == 0b0101 {
                    other = 0;
                    if part(second, 5, 1) + part(second, 0, 4) != 0 {
                        return Err(Stop::Unpredictable);
                    }
                }
                let flags = float::compare(of_d, other, upper, status);
                *status = *status % (1 << 28) + flags;
                (of_d, 1)
            }
            // VCVT, VCVTR between a number and an integer
            (0b1000, _) => (float::from_fixed(of_m, 32, 0, !upper, false, status), 1),
            (0b1100 | 0b1101, _) => (
                float::to_fixed(of_m, 32, 0, opc2 == 0b1100, upper, status),
                1,
            ),
            // VCVT with a fixed point: the operand is the target, and the number tells how many bits stand before the point.
            (0b1010 | 0b1011 | 0b1110 | 0b1111, _) => {
                let size = if upper { 32 } else { 16 };
                let before_the_point = 2 * part(second, 0, 4) + part(second, 5, 1);
                if before_the_point > size {
                    return Err(Stop::Unpredictable);
                }
                let places = size - before_the_point;
                let is_unsigned = part(opc2, 0, 1) == 1;
                if part(opc2, 2, 1) == 1 {
                    (
                        float::to_fixed(of_d, size, places, is_unsigned, true, status),
                        1,
                    )
                } else {
                    (
                        float::from_fixed(of_d, size, places, is_unsigned, true, status),
                        1,
                    )
                }
            }
            _ => return Err(Stop::Undefined),
        })
    }

    /// Table A6-8.
    fn move_one_word(&mut self, first: u32, second: u32) -> Done {
        let t = register(second, 12);
        let (a, b) = (part(first, 5, 3), part(second, 5, 2));
        let is_load = part(first, 4, 1) == 1;
        let mut d = single(part(first, 0, 4), part(second, 7, 1));
        let zeros = part(second, 0, 4);
        match (part(second, 8, 1), a, b) {
            (0, 0b000, _) if zeros + b != 0 || bad(&[t]) => return MEANINGLESS,
            (0, 0b000, _) => {}
            // FPSCR, whose number is 1. To "Rt" 15, the flags go to the APSR.
            (0, 0b111, _) => {
                let number = part(first, 0, 4);
                let is_wrong = if is_load { t == SP } else { bad(&[t]) };
                if is_wrong || number != 1 || part(second, 0, 4) + part(second, 5, 3) != 0 {
                    return MEANINGLESS;
                }
                self.use_unit();
                let status = self.s.unit.status;
                match (is_load, t) {
                    (true, PC) => {
                        let [n, z, c, v] = [31, 30, 29, 28].map(|at| part(status, at, 1) == 1);
                        (self.s.n, self.s.z, self.s.c, self.s.v) = (n, z, c, v);
                    }
                    (true, _) => self.write(t, status),
                    // Bits 27, 21 to 8, and 6 and 5 are reserved.
                    (false, _) => self.s.unit.status = self.s.r[t] & !(1 << 27 | 0x3F_FF00 | 0x60),
                }
                return Ok(());
            }
            (1, 0b000 | 0b001, 0) => {
                // Bit 7 is the highest one of the number of a double register, and there are sixteen of these.
                if part(second, 7, 1) == 1 {
                    return UNDEFINED;
                }
                if zeros != 0 || bad(&[t]) {
                    return MEANINGLESS;
                }
                d = single(part(first, 0, 4), a);
            }
            _ => return UNDEFINED,
        }
        self.use_unit();
        if is_load {
            self.write(t, self.s.unit.s[d]);
        } else {
            self.s.unit.s[d] = self.s.r[t];
        }
        Ok(())
    }

    /// Table A6-9.
    fn move_two_words(&mut self, first: u32, second: u32) -> Done {
        if part(second, 6, 2) != 0 || part(second, 4, 1) == 0 {
            return UNDEFINED;
        }
        let is_double = part(second, 8, 1) == 1;
        let m = single(part(second, 0, 4), part(second, 5, 1));
        let m = match (is_double, part(second, 5, 1)) {
            (true, 1) => return UNDEFINED,
            (true, _) => 2 * register(second, 0),
            _ => m,
        };
        let (t, t2) = (register(second, 12), register(first, 0));
        let is_load = part(first, 4, 1) == 1;
        if bad(&[t, t2]) || m == 31 || is_load && t == t2 {
            return MEANINGLESS;
        }
        self.use_unit();
        self.cycles = 2;
        if is_load {
            self.write(t, self.s.unit.s[m]);
            self.write(t2, self.s.unit.s[m + 1]);
        } else {
            (self.s.unit.s[m], self.s.unit.s[m + 1]) = (self.s.r[t], self.s.r[t2]);
        }
        Ok(())
    }

    /// Table A6-7: PUW, D and L are the five bits of `opcode`.
    fn float_load_or_store(&mut self, opcode: u32, first: u32, second: u32) -> Done {
        let n = register(first, 0);
        let is_load = part(opcode, 0, 1) == 1;
        let [is_above, moves] = [part(opcode, 3, 1) == 1, part(opcode, 1, 1) == 1];
        let is_double = part(second, 8, 1) == 1;
        let (vd, high, length) = (part(second, 12, 4), part(opcode, 2, 1), part(second, 0, 8));
        let is_one = match (part(opcode, 4, 1) == 1, is_above, moves) {
            (true, _, false) => true,
            (true, false, true) | (false, true, _) => false,
            _ => return UNDEFINED,
        };
        // The words, from register d on.
        let (d, words) = match (is_double, is_one) {
            (false, true) => (single(vd, high), 1),
            (false, false) => (single(vd, high), length),
            (true, true) if high == 1 => return UNDEFINED,
            (true, true) => (2 * vd as usize, 2),
            (true, false) => (2 * (16 * high + vd) as usize, length / 2 * 2),
        };
        let is_empty = words == 0 || d + words as usize > 32;
        if is_empty || n == PC && !(is_one && is_load) {
            return MEANINGLESS;
        }
        self.use_unit();
        self.cycles = 1 + words;
        let base = self.s.r[n] - if n == PC { self.s.r[PC] % 4 } else { 0 };
        let distance = 4 * length;
        let start = if is_above && is_one {
            base.wrapping_add(distance)
        } else if is_above {
            base
        } else {
            base.wrapping_sub(distance)
        };
        if is_load {
            let values = self.load_all(start, words as usize)?;
            self.s.unit.s[d..d + words as usize].copy_from_slice(&values);
        } else {
            Self::must_fit(start, 4)?;
            for (i, value) in (0..words).zip(self.s.unit.s.into_iter().skip(d)) {
                self.store(start.wrapping_add(4 * i), 4, value)?;
            }
        }
        if !is_one && moves {
            self.write(
                n,
                if is_above {
                    base.wrapping_add(distance)
                } else {
                    start
                },
            );
        }
        Ok(())
    }
}
