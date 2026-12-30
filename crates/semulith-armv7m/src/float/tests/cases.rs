//! The operations with operands by chance, the same ones in each run. The tests use them, and so does `examples/judge_float.rs`.

use crate::float as f;

/// An operation on up to three numbers and FPSCR.
pub type Operation = fn(u32, u32, u32, &mut u32) -> u32;

/// Every operation, with the ways in which the instructions ask for it.
pub const OPERATIONS: [(&str, Operation); 25] = [
    ("add", |a, b, _, s| f::add(a, b, s)),
    ("sub", |a, b, _, s| f::sub(a, b, s)),
    ("mul", |a, b, _, s| f::mul(a, b, s)),
    ("div", |a, b, _, s| f::div(a, b, s)),
    ("sqrt", |a, _, _, s| f::sqrt(a, s)),
    ("mul_add", |a, b, c, s| f::mul_add(c, a, b, s)),
    ("compare", |a, b, _, s| f::compare(a, b, false, s)),
    ("compare strictly", |a, b, _, s| f::compare(a, b, true, s)),
    ("to i32", |a, _, _, s| f::to_fixed(a, 32, 0, false, true, s)),
    ("to u32", |a, _, _, s| f::to_fixed(a, 32, 0, true, true, s)),
    ("to i32, rounded", |a, _, _, s| {
        f::to_fixed(a, 32, 0, false, false, s)
    }),
    ("to u32, rounded", |a, _, _, s| {
        f::to_fixed(a, 32, 0, true, false, s)
    }),
    ("to i32, 7 places", |a, _, _, s| {
        f::to_fixed(a, 32, 7, false, true, s)
    }),
    ("to u32, 32 places", |a, _, _, s| {
        f::to_fixed(a, 32, 32, true, true, s)
    }),
    ("to i16, 9 places", |a, _, _, s| {
        f::to_fixed(a, 16, 9, false, true, s)
    }),
    ("to u16, 16 places", |a, _, _, s| {
        f::to_fixed(a, 16, 16, true, true, s)
    }),
    ("from i32", |a, _, _, s| {
        f::from_fixed(a, 32, 0, false, false, s)
    }),
    ("from u32", |a, _, _, s| {
        f::from_fixed(a, 32, 0, true, false, s)
    }),
    ("from i32, 32 places", |a, _, _, s| {
        f::from_fixed(a, 32, 32, false, true, s)
    }),
    ("from u32, 5 places", |a, _, _, s| {
        f::from_fixed(a, 32, 5, true, true, s)
    }),
    ("from i16, 3 places", |a, _, _, s| {
        f::from_fixed(a, 16, 3, false, true, s)
    }),
    ("from u16, 16 places", |a, _, _, s| {
        f::from_fixed(a, 16, 16, true, true, s)
    }),
    ("from half", |a, _, _, s| f::from_half(a & 0xFFFF, s)),
    ("to half", |a, _, _, s| f::to_half(a, s)),
    ("product, then sum", |a, b, c, s| {
        let product = f::mul(a, b, s);
        f::add(c, product, s)
    }),
];

/// Cases for one operation.
pub struct Cases {
    state: u64,
    is_fused: bool,
}

/// How to work, and three operands.
pub type Case = (u32, [u32; 3]);

impl Cases {
    /// The cases for operation `which` from a seed.
    pub fn new(which: usize, seed: u64) -> Self {
        Self {
            state: (which as u64) << 40 | seed << 48,
            is_fused: OPERATIONS[which].0.starts_with("mul_add"),
        }
    }

    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ z >> 30).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ z >> 27).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ z >> 31
    }

    fn below(&mut self, n: u32) -> u32 {
        (self.next() % u64::from(n)) as u32
    }

    /// A number that is often an edge, or near another one.
    fn number(&mut self, near: u32) -> u32 {
        const EDGES: [u32; 28] = [
            0,
            1,
            2,
            0x7F_FFFF,
            0x80_0000,
            0x80_0001,
            0x3F80_0000,
            0x3F7F_FFFF,
            0x3F80_0001,
            0x7F7F_FFFF,
            0x7F80_0000,
            0x7F80_0001,
            0x7FC0_0000,
            0x7FFF_FFFF,
            0x4F00_0000,
            0x4EFF_FFFF,
            0x4F80_0000,
            0x4F7F_FFFF,
            0x3F00_0000,
            0x3380_0000,
            0x3300_0000,
            0x477F_E000,
            0x477F_F000,
            0x477F_EFFF,
            0x3880_0000,
            0x387F_C000,
            0x3300_0001,
            0x4780_0000,
        ];
        let any = self.next() as u32;
        let (sign, fraction) = (any & 0x8000_0000, any & 0x007F_FFFF);
        match self.below(12) {
            0..=2 => any,
            3 | 4 => EDGES[self.below(28) as usize] | sign,
            5 => sign | fraction, // without a leading 1
            6 => sign | any & 0xFF,
            7 => near ^ (sign | any & 7),
            8 => near.wrapping_add(self.below(5) << 23) ^ sign,
            9 => sign | fraction | (100 + self.below(56)) << 23, // near 1
            10 => sign | self.below(255) << 23 | (any >> 8 & 3) << 21, // few bits
            _ => sign | fraction | (1 + self.below(30)) << 23,   // nearly without a leading 1
        }
    }
}

impl Iterator for Cases {
    type Item = Case;

    fn next(&mut self) -> Option<Case> {
        // Mostly only the way of rounding changes.
        let ways = if self.below(3) == 0 {
            0x07C0_0000
        } else {
            0x00C0_0000
        };
        let how = Cases::next(self) as u32 & ways;
        let a = self.number(0x3F80_0000);
        let b = self.number(a);
        let mut c = self.number(b);
        if self.is_fused && self.below(3) == 0 {
            // An addend near the product, so that much of it goes.
            c = f::mul(a, b, &mut 0) ^ 0x8000_0000 ^ self.below(4);
        }
        Some((how, [a, b, c]))
    }
}

/// A fingerprint of results and of what they left in FPSCR.
pub fn mix(all: u64, result: u32, flags: u32) -> u64 {
    let word = u64::from(result) << 8 | u64::from(flags);
    (all ^ word)
        .wrapping_mul(0x0000_0100_0000_01B3)
        .rotate_left(23)
}
