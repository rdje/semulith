//! One interpolator of one processor (§2.3.1.6). Two lanes each shift an accumulator, mask it and may extend its
//! sign. Three sums with three bases are its results, and a read can put two of them back into the accumulators.

pub const ACCUM0: u64 = 0x00;
pub const ACCUM1: u64 = 0x04;
pub const BASE0: u64 = 0x08;
pub const BASE1: u64 = 0x0C;
pub const BASE2: u64 = 0x10;
/// Offset of the first of three registers that give a result and put the results of the lanes back.
pub const POP: u64 = 0x14;
/// Offset of the first of three that only give one.
pub const PEEK: u64 = 0x20;
pub const CTRL0: u64 = 0x2C;
pub const CTRL1: u64 = 0x30;
pub const ADD0: u64 = 0x34;
pub const ADD1: u64 = 0x38;
pub const BOTH: u64 = 0x3C;

const SIGNED: u32 = 1 << 15;
const CROSS_INPUT: u32 = 1 << 16;
const CROSS_RESULT: u32 = 1 << 17;
const ADD_RAW: u32 = 1 << 18;
/// The two bits that the processor sees in bits 28 and 29.
const FORCE_MSB: u32 = 3 << 19;
/// In the first lane of the first interpolator.
const BLEND: u32 = 1 << 21;
/// In the first lane of the second one.
const CLAMP: u32 = 1 << 22;
const LANE: u32 = (1 << 21) - 1;
/// What is added at once has 24 bits.
const ADDED: u32 = 0xFF_FFFF;

/// The registers of an interpolator.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Interpolator {
    accumulators: [u32; 2],
    bases: [u32; 3],
    ctrl: [u32; 2],
    /// Whether the bits that leave a lane below come back above, as in the RP2350.
    rotates: bool,
}

carried!(Interpolator {
    accumulators,
    bases,
    ctrl,
    rotates,
});

/// The sign of the lowest `bits` bits, all the way up.
const fn extended(value: u32, bits: u32) -> u32 {
    ((value << (32 - bits)) as i32 >> (32 - bits)) as u32
}

impl Interpolator {
    /// One whose lanes turn their input instead of shifting it.
    pub fn rotating() -> Self {
        Self {
            rotates: true,
            ..Self::default()
        }
    }

    fn has(&self, lane: usize, flag: u32) -> bool {
        self.ctrl[lane] & flag != 0
    }

    /// The accumulator that a lane works on.
    fn input(&self, lane: usize) -> u32 {
        self.accumulators[if self.has(lane, CROSS_INPUT) {
            1 - lane
        } else {
            lane
        }]
    }

    /// The first and the last bit that the mask of a lane lets pass.
    fn mask(&self, lane: usize) -> (u32, u32) {
        (self.ctrl[lane] >> 5 & 31, self.ctrl[lane] >> 10 & 31)
    }

    /// What a lane makes of its input: shifted, masked, and with its sign.
    fn value(&self, lane: usize) -> u32 {
        let (first, last) = self.mask(lane);
        if last < first {
            return 0;
        }
        let (input, by) = (self.input(lane), self.ctrl[lane] & 31);
        let shifted = if self.rotates {
            input.rotate_right(by)
        } else {
            input >> by
        };
        let value = shifted & (u32::MAX >> (31 - last)) & (u32::MAX << first);
        if self.has(lane, SIGNED) {
            extended(value, last + 1)
        } else {
            value
        }
    }

    /// The results of the two lanes, and the full one.
    fn results(&self) -> [u32; 3] {
        let values = [self.value(0), self.value(1)];
        let [mut first, mut second] = [0, 1].map(|lane| {
            let added = if self.has(lane, ADD_RAW) {
                self.input(lane)
            } else {
                values[lane]
            };
            self.bases[lane].wrapping_add(added)
        });
        let mut full = self.bases[2].wrapping_add(values[0]);
        if self.has(0, BLEND) {
            first = values[1] & 0xFF;
            second = self.blended(first);
        } else {
            full = full.wrapping_add(values[1]);
        }
        if self.has(0, CLAMP) {
            first = self.clamped(values[0]);
        }
        [first, second, full]
    }

    /// From the first base, `alpha` 256ths of the way to the second one.
    fn blended(&self, alpha: u32) -> u32 {
        let wide = |base: u32| {
            if self.has(1, SIGNED) {
                i64::from(base as i32)
            } else {
                i64::from(base)
            }
        };
        let (from, to) = (wide(self.bases[0]), wide(self.bases[1]));
        (from + (((to - from) * i64::from(alpha)) >> 8)) as u32
    }

    /// `value` within the first two bases.
    fn clamped(&self, value: u32) -> u32 {
        // With the top bit toggled, signed numbers are in the order of unsigned ones.
        let order = |number: u32| {
            if self.has(0, SIGNED) {
                number ^ 1 << 31
            } else {
                number
            }
        };
        if order(value) > order(self.bases[1]) {
            self.bases[1]
        } else if order(value) < order(self.bases[0]) {
            self.bases[0]
        } else {
            value
        }
    }

    /// The control register of a lane. In that of the first one are three flags for bits that a mask left out.
    fn control(&self, lane: usize) -> u32 {
        let is_over = |lane: usize| {
            let shifted = self.input(lane) >> (self.ctrl[lane] & 31);
            shifted & !(u32::MAX >> (31 - self.mask(lane).1)) != 0
        };
        let flags = match (lane, is_over(0), is_over(1)) {
            (1, ..) | (_, false, false) => 0,
            (_, true, false) => 1 << 25 | 1 << 23,
            (_, false, true) => 1 << 25 | 1 << 24,
            _ => 7 << 23,
        };
        self.ctrl[lane] | flags
    }

    pub fn read(&mut self, offset: u64) -> Option<u32> {
        Some(match offset {
            ACCUM0 | ACCUM1 => self.accumulators[(offset / 4) as usize],
            BASE0 | BASE1 | BASE2 => self.bases[((offset - BASE0) / 4) as usize],
            POP..CTRL0 => {
                let results = self.results();
                if offset < PEEK {
                    self.accumulators = [0, 1].map(|lane| {
                        results[if self.has(lane, CROSS_RESULT) {
                            1 - lane
                        } else {
                            lane
                        }]
                    });
                }
                let which = ((offset - POP) / 4 % 3) as usize;
                let forced = self
                    .ctrl
                    .get(which)
                    .map_or(0, |ctrl| (ctrl & FORCE_MSB) << 9);
                results[which] | forced
            }
            CTRL0 | CTRL1 => self.control(((offset - CTRL0) / 4) as usize),
            ADD0 | ADD1 => self.value(((offset - ADD0) / 4) as usize),
            _ => return None,
        })
    }

    /// `blends`: whether it is the interpolator that can blend, or else the one that can clamp.
    pub fn write(&mut self, offset: u64, data: u32, blends: bool) -> Option<()> {
        match offset {
            ACCUM0 | ACCUM1 => self.accumulators[(offset / 4) as usize] = data,
            BASE0 | BASE1 | BASE2 => self.bases[((offset - BASE0) / 4) as usize] = data,
            CTRL0 => self.ctrl[0] = data & (LANE | if blends { BLEND } else { CLAMP }),
            CTRL1 => self.ctrl[1] = data & LANE,
            ADD0 | ADD1 => {
                let accumulator = &mut self.accumulators[((offset - ADD0) / 4) as usize];
                *accumulator = accumulator.wrapping_add(data & ADDED);
            }
            BOTH => {
                for (lane, half) in [data & 0xFFFF, data >> 16].into_iter().enumerate() {
                    let decides = if self.has(0, BLEND) { 1 } else { lane };
                    self.bases[lane] = if self.has(decides, SIGNED) {
                        extended(half, 16)
                    } else {
                        half
                    };
                }
            }
            _ => return None,
        }
        Some(())
    }
}
