//! The output registers for three directions, which both halves of the sensor have: two bytes for each, what is new, and what was lost.

/// The bit for all three directions together, beside one for each.
const ALL: u8 = 1 << 3;

/// X, Y and Z.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Axes {
    pub(super) values: [i16; 3],
    /// The bytes of a value that were read since it came: bit 0 the lower one, bit 1 the upper one.
    read: [u8; 3],
    /// A value that waits until both bytes of the one before are read.
    later: [Option<i16>; 3],
    pub(super) fresh: u8,
    pub(super) lost: u8,
}

impl Axes {
    /// The status register: what is new in the lower half, and what was overwritten in the upper one.
    #[must_use]
    pub const fn status(&self) -> u8 {
        self.lost << 4 | self.fresh
    }

    /// Whether a set is there that nobody has read to its end.
    #[must_use]
    pub const fn is_ready(&self) -> bool {
        self.fresh & ALL != 0
    }

    /// A new set. A direction that is switched off has no value. With `waits`, a value that was read by half stays until it is read.
    pub fn put(&mut self, set: [Option<i16>; 3], waits: bool) {
        let mut on = 0;
        for (axis, value) in set.into_iter().enumerate() {
            let Some(value) = value else { continue };
            on |= 1 << axis;
            if waits && self.read[axis] != 0 {
                self.later[axis] = Some(value);
            } else {
                (self.values[axis], self.later[axis]) = (value, None);
                self.read[axis] = 0;
            }
        }
        self.tell(on);
    }

    /// Something is new in these directions, a bit for each.
    pub fn tell(&mut self, on: u8) {
        let new = on | ALL;
        self.lost |= self.fresh & new;
        self.fresh |= new;
    }

    /// The values, with nothing new about them: a buffer shows its oldest set.
    pub fn show(&mut self, values: [i16; 3]) {
        self.values = values;
    }

    /// A read of the byte at `place`, 0 to 5: the lower and the upper byte of X, of Y and of Z. `is_turned` exchanges the two.
    pub fn read(&mut self, place: usize, is_turned: bool) -> u8 {
        let (axis, half) = (place / 2, place % 2);
        let byte = self.values[axis].to_le_bytes()[half ^ usize::from(is_turned)];
        self.read[axis] |= 1 << half;
        if half == 1 {
            self.fresh &= !(1 << axis);
            self.lost &= !(1 << axis);
            if self.fresh & 7 == 0 {
                (self.fresh, self.lost) = (0, 0);
            }
        }
        if self.read[axis] == 3 {
            self.read[axis] = 0;
            if let Some(value) = self.later[axis].take() {
                self.values[axis] = value;
            }
        }
        byte
    }
}
