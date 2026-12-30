//! The divider of one processor (§2.3.1.5). A calculation starts with each write to an operand, and its results
//! can be read in the ninth cycle after it.

const UDIVIDEND: u64 = 0x0;
const UDIVISOR: u64 = 0x4;
const SDIVIDEND: u64 = 0x8;
const SDIVISOR: u64 = 0xC;
pub const QUOTIENT: u64 = 0x10;
pub const REMAINDER: u64 = 0x14;
const CSR: u64 = 0x18;

/// Something was written since the quotient was read.
const DIRTY: u32 = 1 << 1;
/// No calculation is under way.
const READY: u32 = 1 << 0;

/// From a write to an operand to the cycle in which the results can be read.
const TIME: u64 = 9;

/// The registers, and a calculation that is under way.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Divider {
    dividend: u32,
    divisor: u32,
    is_signed: bool,
    /// The quotient and the remainder.
    results: [u32; 2],
    /// Cycles until a calculation is complete.
    left: u64,
    is_dirty: bool,
}

carried!(Divider {
    dividend,
    divisor,
    is_signed,
    results,
    left,
    is_dirty,
});

impl Divider {
    pub fn read(&mut self, offset: u64) -> Option<u32> {
        Some(match offset {
            UDIVIDEND | SDIVIDEND => self.dividend,
            UDIVISOR | SDIVISOR => self.divisor,
            QUOTIENT => {
                self.is_dirty = false;
                self.results[0]
            }
            REMAINDER => self.results[1],
            CSR => {
                let dirty = if self.is_dirty { DIRTY } else { 0 };
                dirty | if self.left == 0 { READY } else { 0 }
            }
            _ => return None,
        })
    }

    pub fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        match offset {
            UDIVIDEND | SDIVIDEND => self.dividend = data,
            UDIVISOR | SDIVISOR => self.divisor = data,
            QUOTIENT => self.results[0] = data,
            REMAINDER => self.results[1] = data,
            _ => return None,
        }
        self.is_dirty = true;
        self.left = 0;
        if offset < QUOTIENT {
            self.is_signed = offset >= SDIVIDEND;
            self.left = TIME;
        }
        Some(())
    }

    pub fn advance(&mut self, cycles: u64) {
        if self.left > 0 && cycles >= self.left {
            self.results = self.divided();
        }
        self.left = self.left.saturating_sub(cycles);
    }

    /// The magnitudes are divided, and then get their signs.
    fn divided(&self) -> [u32; 2] {
        let is_negative = |operand: u32| self.is_signed && operand >> 31 != 0;
        let magnitude = |operand: u32| {
            if is_negative(operand) {
                operand.wrapping_neg()
            } else {
                operand
            }
        };
        let signed = |value: u32, is_negative| {
            if is_negative {
                value.wrapping_neg()
            } else {
                value
            }
        };
        let (dividend, divisor) = (magnitude(self.dividend), magnitude(self.divisor));
        let quotient = dividend.checked_div(divisor).unwrap_or(u32::MAX);
        let remainder = dividend.checked_rem(divisor).unwrap_or(dividend);
        let differ = is_negative(self.dividend) != is_negative(self.divisor);
        [
            signed(quotient, differ),
            signed(remainder, is_negative(self.dividend)),
        ]
    }
}
