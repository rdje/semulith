//! A second account of the lines, for the tests of both kinds of ports: each is a row of levels, one for each cycle.
use super::Heard;

/// A format: the cycles of a bit, whether there is a parity, whether it is odd, and the bits of a byte.
pub type Form = (usize, bool, bool, usize);

/// What `BAUDRATE` and `CONFIG` say.
pub fn form(baud: u32, config: u32) -> Form {
    let has_parity = config >> 1 & 7 == 7;
    let bits = 10 + usize::from(has_parity) + usize::from(config & 0x10 != 0);
    let bit = 0x1_0000_0000_u64 / u64::from(baud);
    (bit as usize, has_parity, config & 0x100 != 0, bits)
}

/// The levels of a byte.
pub fn row(byte: u8, (bit, has_parity, is_odd, bits): Form) -> impl Iterator<Item = bool> {
    let ones = byte.count_ones() + u32::from(is_odd);
    (0..bits * bit).map(move |cycle| match cycle / bit {
        0 => false,
        n @ 1..=8 => byte >> (n - 1) & 1 != 0,
        9 if has_parity => !ones.is_multiple_of(2),
        _ => true,
    })
}

/// What a receiver remembers of the levels that it has heard.
#[derive(Default)]
pub struct Listener {
    has_been_high: bool,
    /// The levels of a byte from its first cycle on, with its format.
    heard: Option<(Vec<bool>, Form)>,
    /// After a wrong stop bit: for how many cycles the line has to be 0.
    broken: Option<u64>,
    low: u64,
}

impl Listener {
    /// What it knows before the next cycle.
    pub fn prepares(&mut self, level: bool, form: Form) {
        if level {
            (self.has_been_high, self.low) = (true, 0);
            self.broken = None;
        } else if self.has_been_high && self.heard.is_none() {
            self.heard = Some((Vec::new(), form));
        }
    }

    /// A cycle has passed with this level.
    pub fn hears(&mut self, level: bool) -> Option<Heard> {
        self.low = if level { 0 } else { self.low + 1 };
        if let Some((mut levels, form)) = self.heard.take() {
            levels.push(level);
            let (bit, has_parity, is_odd, bits) = form;
            let half = (bit / 2).max(1);
            let read = |n: usize| levels.get(half - 1 + n * bit).copied();
            let stop = 9 + usize::from(has_parity);
            if read(0) == Some(true) {
                // It was no beginning of a byte.
            } else if let Some(is_right) = read(stop) {
                if !is_right {
                    self.broken = Some((bit * bits) as u64);
                    self.has_been_high = false;
                    return Some(Heard::Framing);
                }
                let byte = (0..8).fold(0, |byte, n| byte | u8::from(read(n + 1).unwrap()) << n);
                let ones = (1..stop).filter(|n| read(*n).unwrap()).count();
                return Some(Heard::Byte(
                    byte,
                    has_parity && ones.is_multiple_of(2) == is_odd,
                ));
            } else {
                self.heard = Some((levels, form));
            }
        }
        if self.broken.is_some_and(|all| self.low > all) {
            self.broken = None;
            return Some(Heard::Break);
        }
        None
    }
}

/// What the other end sends, as levels for some cycles each: mostly a byte in the format, sometimes with a wrong bit.
pub fn letter(next: &mut impl FnMut(u32) -> u32, form: Form) -> Vec<(bool, u64)> {
    let (bit, has_parity, is_odd, bits) = form;
    let byte = next(256);
    let is_wrong = next(9) == 0;
    let parity = (byte.count_ones() + u32::from(is_odd) + u32::from(is_wrong)) % 2;
    let stop = if has_parity { 10 } else { 9 };
    let levels = byte << 1
        | if has_parity { parity << 9 } else { 0 }
        | if next(12) == 0 { 0 } else { u32::MAX << stop };
    let row = (0..bits).map(|n| (levels >> n & 1 != 0, bit as u64));
    row.chain([(true, [0, 1, 31][next(3) as usize])]).collect()
}

/// A byte in no format, a break, or a disturbance.
pub fn noise(next: &mut impl FnMut(u32) -> u32) -> Vec<(bool, u64)> {
    let mut levels: Vec<_> = (0..next(12))
        .map(|_| (next(2) == 0, 1 + u64::from(next(40))))
        .collect();
    levels.extend([(next(4) != 0, 200), (true, 1)]);
    levels
}
