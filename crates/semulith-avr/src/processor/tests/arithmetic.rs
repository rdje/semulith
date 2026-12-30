//! Every arithmetic instruction with every value of its operands, against plain arithmetic. The definition has the manual's Boolean formulas, and
//! here stand the sentences: a carry, a sign, a result that does not fit.

use crate::testing::{op, Machine};

const C: u8 = 1;
const Z: u8 = 2;
const N: u8 = 4;
const V: u8 = 8;
const S: u8 = 16;
const H: u8 = 32;
/// T and I, which no arithmetic changes.
const OTHERS: u8 = 0xC0;

/// The flags N, V, S and Z, from a number that would be right if it fitted.
fn signs(exact: i32, result: u8) -> u8 {
    let is_negative = result >= 0x80;
    let does_not_fit = exact != i32::from(result as i8);
    let zero = if result == 0 { Z } else { 0 };
    // S is the sign of the exact number.
    let sign = if is_negative != does_not_fit { S } else { 0 };
    zero | sign | if is_negative { N } else { 0 } | if does_not_fit { V } else { 0 }
}

fn when(condition: bool, flag: u8) -> u8 {
    if condition {
        flag
    } else {
        0
    }
}

/// Run one instruction with two registers and the status, and give back both registers and the status.
struct One(Machine);

impl One {
    fn new(instruction: Vec<u16>) -> Self {
        Self(Machine::new(&[&instruction]))
    }

    fn run(&mut self, a: u8, b: u8, status: u8) -> (u8, u8) {
        let cpu = &mut self.0.cpu;
        cpu.set_pc(0);
        cpu.registers_mut()[17] = b;
        cpu.registers_mut()[16] = a;
        cpu.set_sreg(status);
        self.0.run(1);
        (self.0.cpu.registers()[16], self.0.cpu.sreg())
    }
}

/// Every pair of operands with every status that the instruction may read.
fn each(mut check: impl FnMut(u8, u8, u8)) {
    for a in 0..=255 {
        for b in 0..=255 {
            for status in [0, C, Z, C | Z, 0xFF, !C, !Z] {
                check(a, b, status);
            }
        }
    }
}

#[test]
fn additions() {
    for (syntax, with_carry) in [("ADD Rd,Rr", false), ("ADC Rd,Rr", true)] {
        let mut one = One::new(op(syntax, &[('d', 16), ('r', 17)]));
        each(|a, b, status| {
            let carry = u8::from(with_carry && status & C != 0);
            let sum = u16::from(a) + u16::from(b) + u16::from(carry);
            let exact = i32::from(a as i8) + i32::from(b as i8) + i32::from(carry);
            let flags = signs(exact, sum as u8)
                | when(sum > 0xFF, C)
                | when((a & 15) + (b & 15) + carry > 15, H);
            let expected = (sum as u8, status & OTHERS | flags);
            assert_eq!(
                one.run(a, b, status),
                expected,
                "{syntax} {a} {b} {status:x}"
            );
        });
    }
}

#[test]
fn subtractions() {
    for (syntax, with_carry, keeps) in [
        ("SUB Rd,Rr", false, false),
        ("SBC Rd,Rr", true, false),
        ("CP Rd,Rr", false, true),
        ("CPC Rd,Rr", true, true),
    ] {
        let mut one = One::new(op(syntax, &[('d', 16), ('r', 17)]));
        each(|a, b, status| {
            let carry = u8::from(with_carry && status & C != 0);
            let result = a.wrapping_sub(b).wrapping_sub(carry);
            let exact = i32::from(a as i8) - i32::from(b as i8) - i32::from(carry);
            let mut flags = signs(exact, result)
                | when(u16::from(a) < u16::from(b) + u16::from(carry), C)
                | when((a & 15) < (b & 15) + carry, H);
            if with_carry && status & Z == 0 {
                flags &= !Z; // a longer number is 0 only if all its bytes are
            }
            let expected = (if keeps { a } else { result }, status & OTHERS | flags);
            assert_eq!(
                one.run(a, b, status),
                expected,
                "{syntax} {a} {b} {status:x}"
            );
        });
    }
}

#[test]
fn a_number_in_the_instruction_is_like_one_in_a_register() {
    for (syntax, like, d) in [
        ("SUBI Rd,K", "SUB Rd,Rr", 0),
        ("SBCI Rd,K", "SBC Rd,Rr", 0),
        ("CPI Rd,K", "CP Rd,Rr", 0),
        ("ANDI Rd,K", "AND Rd,Rr", 0),
        ("ORI Rd,K", "OR Rd,Rr", 0),
    ] {
        let mut register = One::new(op(like, &[('d', 16), ('r', 17)]));
        for b in 0..=255 {
            let mut number = One::new(op(syntax, &[('d', d), ('K', u32::from(b))]));
            for a in 0..=255 {
                for status in [0, 0xFF, C, Z] {
                    let expected = register.run(a, b, status);
                    assert_eq!(
                        number.run(a, b, status),
                        expected,
                        "{syntax} {a} {b} {status:x}"
                    );
                }
            }
        }
    }
}

#[test]
fn logic() {
    type Result = fn(u8, u8) -> u8;
    let operations: [(&str, Result); 3] = [
        ("AND Rd,Rr", |a, b| a & b),
        ("OR Rd,Rr", |a, b| a | b),
        ("EOR Rd,Rr", |a, b| a ^ b),
    ];
    for (syntax, result) in operations {
        let mut one = One::new(op(syntax, &[('d', 16), ('r', 17)]));
        each(|a, b, status| {
            let result = result(a, b);
            // V is 0; C and H stay.
            let flags = signs(i32::from(result as i8), result);
            let expected = (result, status & (OTHERS | C | H) | flags);
            assert_eq!(
                one.run(a, b, status),
                expected,
                "{syntax} {a} {b} {status:x}"
            );
        });
    }
}

#[test]
fn one_register() {
    // What the instruction makes, its flags, and those that stay.
    type Made = fn(u8, u8) -> (u8, u8, u8);
    let operations: [(&str, Made); 8] = [
        ("COM Rd", |a, _| {
            (!a, signs(i32::from(!a as i8), !a) | C, OTHERS | H)
        }),
        ("NEG Rd", |a, _| {
            let result = a.wrapping_neg();
            let borrows = when(a != 0, C) | when(a & 15 != 0, H);
            (result, signs(-i32::from(a as i8), result) | borrows, OTHERS)
        }),
        ("INC Rd", |a, _| {
            let result = a.wrapping_add(1);
            (
                result,
                signs(i32::from(a as i8) + 1, result),
                OTHERS | C | H,
            )
        }),
        ("DEC Rd", |a, _| {
            let result = a.wrapping_sub(1);
            (
                result,
                signs(i32::from(a as i8) - 1, result),
                OTHERS | C | H,
            )
        }),
        ("LSR Rd", |a, _| shifted(a, a >> 1)),
        ("ROR Rd", |a, status| shifted(a, a >> 1 | (status & C) << 7)),
        ("ASR Rd", |a, _| shifted(a, (a as i8 >> 1) as u8)),
        ("SWAP Rd", |a, _| (a.rotate_left(4), 0, 0xFF)),
    ];
    for (syntax, made) in operations {
        let mut one = One::new(op(syntax, &[('d', 16)]));
        for a in 0..=255 {
            for status in 0..=255 {
                let (result, flags, stay) = made(a, status);
                let expected = (result, status & stay | flags);
                assert_eq!(one.run(a, 0, status), expected, "{syntax} {a} {status:x}");
            }
        }
    }
}

/// A shift to the right: C is the bit that falls out, V is N xor C, and so S is C.
fn shifted(a: u8, result: u8) -> (u8, u8, u8) {
    let out = a & 1 != 0;
    let is_negative = result >= 0x80;
    let flags = when(out, C)
        | when(result == 0, Z)
        | when(is_negative, N)
        | when(is_negative != out, V)
        | when(out, S);
    (result, flags, OTHERS | H)
}

#[test]
fn pairs() {
    for (syntax, adds) in [("ADIW Rd,K", true), ("SBIW Rd,K", false)] {
        for (number, first) in [(0, 24), (1, 26), (2, 28), (3, 30)] {
            // Every value with some numbers, and some values with every number.
            for k in 0..64_u16 {
                let mut machine = Machine::new(&[&op(syntax, &[('d', number), ('K', k.into())])]);
                let all = matches!(k, 0 | 1 | 63) && number == 0;
                for a in (0..=u16::MAX).step_by(if all { 1 } else { 4_099 }) {
                    machine.cpu.set_pc(0);
                    machine.cpu.set_sreg(if a & 1 == 0 { 0xFF } else { 0 });
                    machine.pair(first, a).run(1);
                    let (result, carry, exact) = if adds {
                        let (result, carry) = a.overflowing_add(k);
                        (result, carry, i32::from(a as i16) + i32::from(k))
                    } else {
                        let (result, carry) = a.overflowing_sub(k);
                        (result, carry, i32::from(a as i16) - i32::from(k))
                    };
                    let does_not_fit = exact != i32::from(result as i16);
                    let flags = when(carry, C)
                        | when(result == 0, Z)
                        | when(result >= 0x8000, N)
                        | when(does_not_fit, V)
                        | when(exact < 0, S)
                        | if a & 1 == 0 { OTHERS | H } else { 0 };
                    let made = (machine.read_pair(first), machine.cpu.sreg());
                    assert_eq!(made, (result, flags), "{syntax} {a} {k}");
                }
            }
        }
    }
}

#[test]
fn products() {
    type Product = fn(u8, u8) -> i32;
    let products: [(&str, u32, Product); 6] = [
        ("MUL Rd,Rr", 16, |a, b| i32::from(a) * i32::from(b)),
        ("MULS Rd,Rr", 0, |a, b| {
            i32::from(a as i8) * i32::from(b as i8)
        }),
        ("MULSU Rd,Rr", 0, |a, b| i32::from(a as i8) * i32::from(b)),
        ("FMUL Rd,Rr", 0, |a, b| i32::from(a) * i32::from(b)),
        ("FMULS Rd,Rr", 0, |a, b| {
            i32::from(a as i8) * i32::from(b as i8)
        }),
        ("FMULSU Rd,Rr", 0, |a, b| i32::from(a as i8) * i32::from(b)),
    ];
    for (syntax, first, exact) in products {
        let instruction = op(syntax, &[('d', first), ('r', first + 1)]);
        let mut one = One::new(instruction);
        let is_fraction = syntax.starts_with('F');
        for a in 0..=255 {
            for b in 0..=255 {
                for status in [0, 0xFF] {
                    let (kept, flags) = one.run(a, b, status);
                    let product = exact(a, b) as u16;
                    let result = if is_fraction { product << 1 } else { product };
                    // C is bit 15 of the product, which a fraction loses.
                    let expected =
                        status & !(C | Z) | when(product >= 0x8000, C) | when(result == 0, Z);
                    let made = (one.0.read_pair(0), kept, one.0.cpu.registers()[17], flags);
                    assert_eq!(made, (result, a, b, expected), "{syntax} {a} {b}");
                }
            }
        }
    }
}
