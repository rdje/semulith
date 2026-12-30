//! The block that both processors share against its dossier's expected reads, against the numbers that the data
//! sheet prints below its programs, against its table of registers, and against slower ways to compute the same.
use super::checks::{lane, WHOLE};
use super::interpolator::{
    ACCUM0, ACCUM1, ADD0, ADD1, BASE0, BASE1, BASE2, BOTH, CTRL0, CTRL1, PEEK, POP,
};
use super::*;
use crate::expectations::{pins, steps};
use crate::registers::tests::of_part;
use crate::registers::Access;
use AccessWidth::{B, D, H, W};

const CORES: &str =
    include_str!("../../../../profiles/rp2040-sio-lab-v0/expectations/cores.expected.sexp");
const PRINTED: &str =
    include_str!("../../../../profiles/rp2040-sio-lab-v0/expectations/printed.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/rp2040-sio-lab-v0/registers.sexp");

const SIGNED: u32 = 1 << 15;
const CROSS_INPUT: u32 = 1 << 16;
const CROSS_RESULT: u32 = 1 << 17;
const ADD_RAW: u32 = 1 << 18;
const BLEND: u32 = 1 << 21;
const CLAMP: u32 = 1 << 22;

fn put(sio: &mut Sio, processor: usize, offset: u64, data: u32) {
    sio.store(processor, offset, W, data.into()).unwrap();
}

fn get(sio: &mut Sio, processor: usize, offset: u64) -> u32 {
    sio.load(processor, offset, W).unwrap() as u32
}

/// The register that a name of the expectation files means, and whose.
fn named(name: &str) -> (usize, u64) {
    let (processor, register) = name.split_once('_').unwrap();
    let offset = match register {
        "cpuid" => CPUID,
        "gpio_out" => GPIO_OUT,
        "gpio_oe" => GPIO_OE,
        "fifo_st" => FIFO_ST,
        "fifo_rd" => FIFO_RD,
        "spinlock_st" => SPINLOCK_ST,
        "spinlock3" => SPINLOCK0 + 12,
        "div_quotient" => DIV + 0x10,
        "div_remainder" => DIV + 0x14,
        "div_csr" => DIV + 0x18,
        other => panic!("no such name: {other}"),
    };
    (usize::from(processor == "p1"), offset)
}

#[test]
fn two_processors() {
    let stimulus: [&dyn Fn(&mut Sio); 13] = [
        &|_| {},
        &|sio| put(sio, 0, FIFO_WR, 0x100),
        &|_| {},
        &|sio| assert_eq!(get(sio, 1, FIFO_RD), 0),
        &|sio| put(sio, 1, FIFO_ST, 8),
        &|sio| (1..=9).for_each(|word| put(sio, 0, FIFO_WR, word)),
        &|_| {},
        &|sio| put(sio, 1, SPINLOCK0 + 12, 0),
        &|sio| {
            put(sio, 0, GPIO_OUT + 4, 1 << 25);
            put(sio, 0, GPIO_OE + 4, 1 << 25);
        },
        &|sio| put(sio, 1, GPIO_OUT + 12, 1 << 25),
        &|sio| {
            put(sio, 0, DIV + 8, 7_u32.wrapping_neg());
            put(sio, 0, DIV + 12, 2);
        },
        &|sio| sio.advance(9),
        &|_| {},
    ];
    let mut sio = Sio::new();
    let steps = steps(CORES);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        act(&mut sio);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let (processor, offset) = named(name);
            let (mask, bits) = pins(value);
            let found = get(&mut sio, processor, offset);
            assert_eq!(
                found & mask,
                bits,
                "step {}: {name} is {found:#x}",
                index + 1
            );
        }
    }
}

/// Both control words, and the bases and accumulators that a program sets.
fn set(sio: &mut Sio, at: u64, ctrl: [u32; 2], others: &[(u64, u32)]) {
    put(sio, 0, at + CTRL0, ctrl[0]);
    put(sio, 0, at + CTRL1, ctrl[1]);
    for (register, data) in others {
        put(sio, 0, at + register, *data);
    }
}

/// `peek[1]` for the seven fractions of the two programs that blend.
fn seven(sio: &mut Sio) -> Vec<u32> {
    let fractions = (0..=6).map(|i| 255 * i / 6);
    fractions
        .map(|fraction| {
            put(sio, 0, INTERP0 + ACCUM1, fraction);
            get(sio, 0, INTERP0 + PEEK + 4)
        })
        .collect()
}

/// What one program prints.
type Program<'a> = dyn Fn(&mut Sio) -> Vec<u32> + 'a;

/// The programs of the data sheet, §2.3.1.6, and what it prints below each.
#[test]
fn what_the_data_sheet_prints() {
    let minus = |number: u32| number.wrapping_neg();
    let nibbles = |sio: &mut Sio, flags: u32| -> Vec<u32> {
        put(sio, 0, INTERP0 + ACCUM0, 0x1234_ABCD);
        let masks = (0..8).map(|i| lane(0, i * 4, i * 4 + 3) | flags);
        masks
            .map(|ctrl| {
                put(sio, 0, INTERP0 + CTRL0, ctrl);
                get(sio, 0, INTERP0 + ADD0)
            })
            .collect()
    };
    let programs: [&Program<'_>; 9] = [
        &|sio| nibbles(sio, 0),
        &|sio| nibbles(sio, SIGNED),
        // cross_lanes
        &|sio| {
            let others = [(ACCUM0, 123), (ACCUM1, 456), (BASE0, 1), (BASE1, 0)];
            set(sio, INTERP0, [WHOLE | CROSS_RESULT; 2], &others);
            (0..10)
                .flat_map(|_| [PEEK, POP + 4].map(|at| get(sio, 0, INTERP0 + at)))
                .collect()
        },
        // simple_blend1
        &|sio| {
            set(
                sio,
                INTERP0,
                [WHOLE | BLEND, WHOLE],
                &[(BASE0, 500), (BASE1, 1_000)],
            );
            seven(sio)
        },
        // simple_blend2
        &|sio| {
            let bases = [(BASE0, minus(1_000)), (BASE1, 1_000)];
            set(sio, INTERP0, [WHOLE | BLEND, WHOLE | SIGNED], &bases);
            let mut printed = seven(sio);
            put(sio, 0, INTERP0 + CTRL1, WHOLE);
            printed.extend(seven(sio));
            printed
        },
        // simple_blend3
        &|sio| {
            let mut printed = Vec::new();
            set(sio, INTERP0, [WHOLE | BLEND, WHOLE], &[(ACCUM1, 128)]);
            for (ctrl, both) in [
                (WHOLE, 0x3000_5000),
                (WHOLE, 0xE000_F000),
                (WHOLE | SIGNED, 0xE000_F000),
            ] {
                put(sio, 0, INTERP0 + CTRL1, ctrl);
                put(sio, 0, INTERP0 + BOTH, both);
                printed.push(get(sio, 0, INTERP0 + PEEK + 4));
            }
            printed
        },
        // clamp
        &|sio| {
            let ctrl = [lane(2, 0, 29) | SIGNED | CLAMP, WHOLE];
            set(sio, INTERP1, ctrl, &[(BASE0, 0), (BASE1, 255)]);
            (0..9)
                .map(|i| {
                    put(sio, 0, INTERP1 + ACCUM0, (i * 256_u32).wrapping_sub(1_024));
                    get(sio, 0, INTERP1 + PEEK)
                })
                .collect()
        },
        // linear_interpolation, with the samples somewhere in memory
        &|sio| {
            let (samples, memory) = ([0, 10, -20, -1_000, 500_i32], 0x2000_1000);
            let ctrl = [
                lane(11, 1, 20) | BLEND,
                lane(4, 0, 31) | SIGNED | CROSS_INPUT,
            ];
            set(sio, INTERP0, ctrl, &[(ACCUM0, 0), (BASE2, memory)]);
            (0..16)
                .map(|_| {
                    let at = (get(sio, 0, INTERP0 + PEEK + 8) - memory) as usize / 2;
                    put(sio, 0, INTERP0 + BASE0, samples[at] as u32);
                    put(sio, 0, INTERP0 + BASE1, samples[at + 1] as u32);
                    let printed = get(sio, 0, INTERP0 + PEEK + 4);
                    put(sio, 0, INTERP0 + ADD0, (1 << 12) / 4);
                    printed
                })
                .collect()
        },
        // texture_mapping, with the texture somewhere in memory
        &|sio| {
            let memory = 0x2000_2000;
            let ctrl = [lane(16, 0, 1) | ADD_RAW, lane(14, 2, 3) | ADD_RAW];
            let steps = [(BASE0, 65_536 / 2), (BASE1, 65_536 / 3), (BASE2, memory)];
            set(sio, INTERP0, ctrl, &steps);
            put(sio, 0, INTERP0 + ACCUM0, 0);
            put(sio, 0, INTERP0 + ACCUM1, 0);
            let texture = |at: u32| ((at / 4) << 4) | (at % 4);
            (0..12)
                .map(|_| texture(get(sio, 0, INTERP0 + POP + 8) - memory))
                .collect()
        },
    ];
    let steps = steps(PRINTED);
    assert_eq!(steps.len(), programs.len());
    for (index, (step, program)) in steps.iter().zip(programs).enumerate() {
        let found = program(&mut Sio::new());
        assert_eq!(found.len(), step.len(), "program {}", index + 1);
        for ((name, value), found) in step.iter().zip(found) {
            let (mask, bits) = pins(value);
            assert_eq!(
                (mask, found),
                (u32::MAX, bits),
                "program {}: {name}",
                index + 1
            );
        }
    }
}

/// Every offset around the registers, both ways and in every width, against the table in the dossier.
#[test]
fn the_registers_are_where_the_dossier_has_them() {
    let words = REGISTERS.replace(
        "(access_bits 8) (access_bits 16) (access_bits 32)",
        "(access_bits 32)",
    );
    assert_ne!(
        words, REGISTERS,
        "a register of this chip is reached by every width"
    );
    let registers = of_part(&words);
    assert_eq!(registers.len(), 94);
    let offsets = (0..0x1000).chain(0x0FFF_FF00..0x1000_0000);
    for offset in offsets {
        for (way, against) in [(Access::Read, Access::Write), (Access::Write, Access::Read)] {
            for width in [B, H, W, D] {
                let is_there = registers
                    .iter()
                    .any(|r| r.has(offset & !3) && r.access != against);
                let wanted = match width {
                    _ if !offset.is_multiple_of(width.bytes()) => Err(Failure::Misaligned),
                    D => Err(Failure::AccessFault),
                    _ => Ok(is_there),
                };
                let mut sio = Sio::new();
                let answer = match way {
                    Access::Write => sio.store(1, offset, width, 0),
                    _ => sio.load(1, offset, width).map(|_| ()),
                };
                let answer = answer.map(|()| sio.off_map() == 0);
                assert_eq!(answer, wanted, "{way:?} {width:?} at {offset:#x}");
            }
        }
    }
}

/// Numbers without a pattern, the same ones each time (the generator of Marsaglia, 2003, with 13, 17 and 5).
struct Numbers(u32);

impl Numbers {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }

    /// One that is often small, or near an end.
    fn odd(&mut self) -> u32 {
        let number = self.next();
        match number % 4 {
            0 => number,
            1 => number >> 24,
            2 => (number >> 24).wrapping_neg(),
            _ => 1 << (number >> 27),
        }
    }
}

#[test]
fn the_divider_against_long_division() {
    let mut numbers = Numbers(0x02F6_E2B1);
    for round in 0..4_000 {
        let (dividend, divisor) = (numbers.odd(), numbers.odd());
        if divisor == 0 {
            continue;
        }
        let mut sio = Sio::new();
        let is_signed = round % 2 == 1;
        let operands = DIV + if is_signed { 8 } else { 0 };
        put(&mut sio, 0, operands, dividend);
        put(&mut sio, 0, operands + 4, divisor);
        sio.advance(100);
        // The quotient and the remainder are the only pair that adds up, with the remainder nearer to 0 than
        // the divisor, and on the side of the dividend.
        let wide = |number: u32| {
            if is_signed {
                i64::from(number as i32)
            } else {
                i64::from(number)
            }
        };
        let quotient = get(&mut sio, 0, DIV + 0x10);
        let remainder = wide(get(&mut sio, 0, DIV + 0x14));
        let (dividend, divisor) = (wide(dividend), wide(divisor));
        let whole = dividend - remainder;
        assert_eq!(whole % divisor, 0, "{dividend} by {divisor}");
        assert_eq!(
            (whole / divisor) as u32,
            quotient,
            "{dividend} by {divisor}"
        );
        assert!(remainder.abs() < divisor.abs(), "{dividend} by {divisor}");
        assert!(
            remainder == 0 || (remainder < 0) == (dividend < 0),
            "{dividend} by {divisor}"
        );
    }
}

/// One bit at a time, as the data sheet describes a lane.
fn lane_by_bits(input: u32, ctrl: u32) -> u32 {
    let (shift, first, last) = (ctrl & 31, ctrl >> 5 & 31, ctrl >> 10 & 31);
    let bit = |at: u32| at + shift < 32 && input >> (at + shift) & 1 != 0;
    (0..32)
        .filter(|at| {
            let passes = (first..=last).contains(at) && bit(*at);
            passes || ctrl & SIGNED != 0 && first <= last && *at > last && bit(last)
        })
        .fold(0, |value, at| value | 1 << at)
}

#[test]
fn the_interpolators_against_one_bit_at_a_time() {
    let mut numbers = Numbers(0x1357_9BDF);
    for round in 0..20_000 {
        let at = if round % 2 == 0 { INTERP0 } else { INTERP1 };
        let ctrl = [numbers.next() & 0x7F_FFFF, numbers.next() & 0x7F_FFFF];
        let (accum, base) = (
            [(); 2].map(|()| numbers.odd()),
            [(); 3].map(|()| numbers.odd()),
        );
        let mut sio = Sio::new();
        let others = [
            (ACCUM0, accum[0]),
            (ACCUM1, accum[1]),
            (BASE0, base[0]),
            (BASE1, base[1]),
            (BASE2, base[2]),
        ];
        set(&mut sio, at, ctrl, &others);
        let has = |lane: usize, flag: u32| ctrl[lane] & flag != 0;
        let input = [0, 1].map(|lane| {
            accum[if has(lane, CROSS_INPUT) {
                1 - lane
            } else {
                lane
            }]
        });
        let value = [0, 1].map(|lane| lane_by_bits(input[lane], ctrl[lane]));
        let mut results = [0, 1].map(|lane| {
            u64::from(base[lane])
                + u64::from(if has(lane, ADD_RAW) {
                    input[lane]
                } else {
                    value[lane]
                })
        });
        let mut full = u64::from(base[2]) + u64::from(value[0]) + u64::from(value[1]);
        let number = |word: u32, is_signed: bool| {
            if is_signed {
                i128::from(word as i32)
            } else {
                i128::from(word)
            }
        };
        if at == INTERP0 && has(0, BLEND) {
            let alpha = i128::from(value[1] & 0xFF);
            let [from, to] = [base[0], base[1]].map(|base| number(base, has(1, SIGNED)));
            let blended = (from * (256 - alpha) + to * alpha).div_euclid(256);
            results = [alpha as u64, blended as u64];
            full = u64::from(base[2]) + u64::from(value[0]);
        }
        if at == INTERP1 && has(0, CLAMP) {
            let [value, low, high] =
                [value[0], base[0], base[1]].map(|word| number(word, has(0, SIGNED)));
            results[0] = if value > high { high } else { value.max(low) } as u64;
        }
        let forced = [0, 1].map(|lane| (ctrl[lane] >> 19 & 3) << 28);
        let seen = [
            results[0] as u32 | forced[0],
            results[1] as u32 | forced[1],
            full as u32,
        ];
        for (which, seen) in seen.into_iter().enumerate() {
            let which = 4 * which as u64;
            assert_eq!(
                get(&mut sio, 0, at + PEEK + which),
                seen,
                "round {round}, {which}"
            );
        }
        for (lane, offset) in [ADD0, ADD1].into_iter().enumerate() {
            assert_eq!(
                get(&mut sio, 0, at + offset),
                value[lane],
                "round {round}, lane {lane}"
            );
        }
        let which = u64::from(numbers.next() % 3);
        assert_eq!(
            get(&mut sio, 0, at + POP + 4 * which),
            seen[which as usize],
            "round {round}"
        );
        for (lane, offset) in [ACCUM0, ACCUM1].into_iter().enumerate() {
            let back = results[if has(lane, CROSS_RESULT) {
                1 - lane
            } else {
                lane
            }] as u32;
            assert_eq!(
                get(&mut sio, 0, at + offset),
                back,
                "round {round}, accumulator {lane}"
            );
        }
    }
}

#[test]
fn time_in_one_piece_or_in_many() {
    let run = |pieces: &[u64]| {
        let mut sio = Sio::new();
        put(&mut sio, 0, DIV, 1_000);
        put(&mut sio, 0, DIV + 4, 7);
        put(&mut sio, 1, DIV + 8, 1_000);
        pieces.iter().for_each(|cycles| sio.advance(*cycles));
        sio
    };
    let whole = run(&[20]);
    for pieces in [&[1; 20][..], &[8, 1, 11], &[9, 11], &[0, 20], &[3, 7, 10]] {
        assert_eq!(run(pieces), whole, "{pieces:?}");
    }
}

#[test]
fn a_narrow_read_takes_too() {
    let mut sio = Sio::new();
    put(&mut sio, 1, FIFO_WR, 0x1122_3344);
    assert_eq!(sio.load(0, FIFO_RD + 1, B), Ok(0x33));
    assert_eq!(get(&mut sio, 0, FIFO_ST), RDY, "the word is gone");
    assert_eq!(
        sio.load(0, SPINLOCK0 + 0x44, H),
        Ok(0),
        "lock 17 is in the upper half"
    );
    assert_eq!(
        get(&mut sio, 1, SPINLOCK_ST),
        1 << 17,
        "it is taken all the same"
    );
}

#[test]
fn a_reset_leaves_what_comes_from_outside() {
    let mut sio = Sio::new();
    sio.set_inputs(0x0123_4567, 0x2A);
    assert_eq!(get(&mut sio, 0, 0x7C), 0, "no register is there");
    sio.reset();
    assert_eq!(
        [GPIO_IN, GPIO_HI_IN].map(|at| get(&mut sio, 0, at)),
        [0x0123_4567, 0x2A]
    );
    assert_eq!(sio.off_map(), 1);
}

/// Registers of the pins that both processors change, and pins that the chip does not have.
#[test]
fn the_pins_that_are_not_there() {
    let mut sio = Sio::new();
    sio.set_inputs(u32::MAX, u32::MAX);
    assert_eq!(get(&mut sio, 0, GPIO_IN), 0x3FFF_FFFF);
    assert_eq!(get(&mut sio, 1, GPIO_HI_IN), 0x3F);
    for change in [0, 4, 12] {
        let mut sio = Sio::new();
        for at in [GPIO_OUT, GPIO_OE, GPIO_HI_OUT, GPIO_HI_OE] {
            put(&mut sio, 1, at + change, u32::MAX);
        }
        assert_eq!(sio.outputs(), [[0x3FFF_FFFF; 2], [0x3F; 2]]);
    }
}
