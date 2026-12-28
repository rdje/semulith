//! A machine's state on its way into a snapshot and out of one (`P7-COMPUTER.6`).
//!
//! Each part has one function for both ways, [`Carry::carry`], so nothing is saved in one order and put
//! back in another. The macro `carried!` writes that function from a list of all the part's fields. A
//! field that is not in the list does not compile, so one that somebody adds later cannot be forgotten.
//!
//! What the bytes mean depends on the code that wrote them. Whoever keeps them says which that was, and
//! that they are whole: here a wrong value is found only where the part could not hold it.
use semulith_core::privilege::{PrivilegeMode, PrivilegedHart};
use semulith_core::reservation::Reservation;
use semulith_core::state_rv64gc::{ArchitecturalState, CSR_COUNT};
use semulith_core::translation::{Tlb, TlbEntry};
use std::collections::{BTreeSet, VecDeque};

/// Where the values go, or where they come from.
#[derive(Debug)]
pub struct Carrier<'a>(Way<'a>);

#[derive(Debug)]
enum Way<'a> {
    Out(Vec<u8>),
    Back(&'a [u8]),
}

/// These bytes are no state of the machine. The word says what does not fit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Damaged(pub &'static str);

/// Something whose state can be saved and put back.
pub trait Carry {
    /// Write every value of the state to `by`, or take every value from there, in the same order.
    ///
    /// # Errors
    /// [`Damaged`], only on the way back. The state is then neither the old one nor the new one.
    fn carry(&mut self, by: &mut Carrier<'_>) -> Result<(), Damaged>;

    /// [`Carry::carry`] for each of `items`.
    ///
    /// # Errors
    /// As there.
    fn carry_all(items: &mut [Self], by: &mut Carrier<'_>) -> Result<(), Damaged>
    where
        Self: Sized,
    {
        items.iter_mut().try_for_each(|item| item.carry(by))
    }
}

impl<'a> Carrier<'a> {
    /// The state of `part`, as bytes.
    ///
    /// # Panics
    /// Never: nothing is damaged on the way out.
    pub fn out(part: &mut impl Carry) -> Vec<u8> {
        let mut by = Self(Way::Out(Vec::new()));
        part.carry(&mut by)
            .expect("nothing is damaged on the way out");
        match by.0 {
            Way::Out(bytes) => bytes,
            Way::Back(_) => unreachable!("the way does not change"),
        }
    }

    /// Give `part` the state in `bytes`, which is all that they hold.
    ///
    /// # Errors
    /// [`Damaged`]. The part is then of no use.
    pub fn back(bytes: &'a [u8], part: &mut impl Carry) -> Result<(), Damaged> {
        let mut by = Self(Way::Back(bytes));
        part.carry(&mut by)?;
        match by.0 {
            Way::Back([]) => Ok(()),
            _ => Err(Damaged("something after the end")),
        }
    }

    /// `held` goes out as it is, or is replaced by the next bytes.
    pub(crate) fn bytes(&mut self, held: &mut [u8]) -> Result<(), Damaged> {
        match &mut self.0 {
            Way::Out(out) => out.extend_from_slice(held),
            Way::Back(from) => {
                let (now, later) = from
                    .split_at_checked(held.len())
                    .ok_or(Damaged("an early end"))?;
                held.copy_from_slice(now);
                *from = later;
            }
        }
        Ok(())
    }

    /// How many items a part has. On the way back they need at least a byte each, so a wrong number cannot
    /// ask for more memory than there are bytes.
    pub(crate) fn count(&mut self, items: usize) -> Result<usize, Damaged> {
        let mut count = items as u64;
        count.carry(self)?;
        match &self.0 {
            Way::Back(from) if count > from.len() as u64 => Err(Damaged("a number of items")),
            _ => Ok(count as usize),
        }
    }
}

/// `carried!(Part { every, field, of, it });`, and `carried!(Part<N> { … });` for one with `N` of something.
#[macro_export]
macro_rules! carried {
    ($part:ident $(<$n:ident>)? { $($field:ident),* $(,)? }) => {
        impl $(<const $n: usize>)? $crate::carry::Carry for $part $(<$n>)? {
            fn carry(
                &mut self,
                by: &mut $crate::carry::Carrier<'_>,
            ) -> Result<(), $crate::carry::Damaged> {
                let Self { $($field),* } = self;
                $($crate::carry::Carry::carry($field, by)?;)*
                Ok(())
            }
        }
    };
}

macro_rules! numbers {
    ($($number:ty),*) => {$(
        impl Carry for $number {
            fn carry(&mut self, by: &mut Carrier<'_>) -> Result<(), Damaged> {
                let mut bytes = self.to_le_bytes();
                by.bytes(&mut bytes)?;
                *self = Self::from_le_bytes(bytes);
                Ok(())
            }
        }
    )*};
}
numbers!(u16, u32, u64, i64);

impl Carry for u8 {
    fn carry(&mut self, by: &mut Carrier<'_>) -> Result<(), Damaged> {
        by.bytes(std::slice::from_mut(self))
    }

    fn carry_all(items: &mut [Self], by: &mut Carrier<'_>) -> Result<(), Damaged> {
        by.bytes(items)
    }
}

impl Carry for bool {
    fn carry(&mut self, by: &mut Carrier<'_>) -> Result<(), Damaged> {
        let mut byte = u8::from(*self);
        byte.carry(by)?;
        *self = match byte {
            0 => false,
            1 => true,
            _ => return Err(Damaged("a bit")),
        };
        Ok(())
    }
}

impl Carry for usize {
    fn carry(&mut self, by: &mut Carrier<'_>) -> Result<(), Damaged> {
        let mut number = *self as u64;
        number.carry(by)?;
        *self = Self::try_from(number).map_err(|_| Damaged("a number of this host"))?;
        Ok(())
    }
}

impl Carry for String {
    fn carry(&mut self, by: &mut Carrier<'_>) -> Result<(), Damaged> {
        let mut bytes = std::mem::take(self).into_bytes();
        bytes.carry(by)?;
        *self = Self::from_utf8(bytes).map_err(|_| Damaged("a text"))?;
        Ok(())
    }
}

impl<T: Carry, const N: usize> Carry for [T; N] {
    fn carry(&mut self, by: &mut Carrier<'_>) -> Result<(), Damaged> {
        T::carry_all(self, by)
    }
}

impl<T: Carry + Default> Carry for Option<T> {
    fn carry(&mut self, by: &mut Carrier<'_>) -> Result<(), Damaged> {
        let mut some = self.is_some();
        some.carry(by)?;
        if some {
            self.get_or_insert_default().carry(by)
        } else {
            *self = None;
            Ok(())
        }
    }
}

impl<T: Carry + Default> Carry for Vec<T> {
    fn carry(&mut self, by: &mut Carrier<'_>) -> Result<(), Damaged> {
        let count = by.count(self.len())?;
        self.resize_with(count, T::default);
        T::carry_all(self, by)
    }
}

impl<T: Carry + Default> Carry for VecDeque<T> {
    fn carry(&mut self, by: &mut Carrier<'_>) -> Result<(), Damaged> {
        let count = by.count(self.len())?;
        self.resize_with(count, T::default);
        T::carry_all(self.make_contiguous(), by)
    }
}

/// In their order, so there is one form of each set. One that comes twice or out of order is damaged.
impl Carry for BTreeSet<u32> {
    fn carry(&mut self, by: &mut Carrier<'_>) -> Result<(), Damaged> {
        let mut inside: Vec<u32> = self.iter().copied().collect();
        inside.carry(by)?;
        if !inside.is_sorted_by(|one, next| one < next) {
            return Err(Damaged("a set of numbers"));
        }
        *self = inside.into_iter().collect();
        Ok(())
    }
}

carried!(TlbEntry {
    valid,
    global,
    asid,
    vpn,
    pa_base,
    r,
    w,
    x,
    u,
    a,
    d,
    level
});

/// The hart, but for what the board drives: that is the board's, and comes before the next step.
impl Carry for ArchitecturalState {
    fn carry(&mut self, by: &mut Carrier<'_>) -> Result<(), Damaged> {
        for register in 0..32 {
            let mut values = [self.read_x(register), self.read_f(register)];
            values.carry(by)?;
            self.write_x(register, values[0]);
            self.write_f(register, values[1]);
        }
        for index in 0..CSR_COUNT {
            let mut value = self.csr_raw(index);
            value.carry(by)?;
            self.csr_write_raw(index, value);
        }
        let mut pc = self.pc();
        pc.carry(by)?;
        self.set_pc(pc);
        let mut mode = self.mode() as u8;
        mode.carry(by)?;
        self.set_mode(match mode {
            0 => PrivilegeMode::U,
            1 => PrivilegeMode::S,
            3 => PrivilegeMode::M,
            _ => return Err(Damaged("a mode")),
        });
        let (mut entries, mut cursor) = self.tlb().snapshot();
        entries.carry(by)?;
        cursor.carry(by)?;
        *self.tlb() = Tlb::restore(entries, cursor).map_err(Damaged)?;
        let (mut address, mut width, mut valid) = self.reservation().snapshot();
        address.carry(by)?;
        width.carry(by)?;
        valid.carry(by)?;
        *self.reservation() = Reservation::restore(address, width, valid).map_err(Damaged)?;
        let mut waiting = self.hart_state().is_waiting();
        waiting.carry(by)?;
        if waiting {
            self.hart_state().enter();
        } else {
            self.hart_state().wake();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
