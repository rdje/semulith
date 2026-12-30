//! What the devices of the ATmega328P have in common (data sheet, §8.5): registers of eight bits, among the data.
//!
//! A program reaches them as it reaches the memory. The first 64 have an address of their own for IN and OUT, and of
//! the first 32 it can change single bits: SBI and CBI "will only operate on the specified bit". This matters for a
//! flag that goes away when a one is written to it. An instruction that read the register, changed a bit and wrote it
//! back would clear the other flags as well.
//!
//! So a store comes with the bits that it writes, [`ALL`] or one, and a device looks at no other bit of it.

/// The bits that every instruction but SBI and CBI writes.
pub const ALL: u8 = 0xFF;

/// The registers of a device.
pub trait Registers {
    /// What the register at `at` reads. `None` if the device has none there that can be read.
    fn read(&mut self, at: u16) -> Option<u8>;

    /// Write `bits` of the register at `at`, as they are in `data`. `None` if the device has none there that can be
    /// written.
    fn write(&mut self, at: u16, data: u8, bits: u8) -> Option<()>;
}

/// What a register holds afterwards that held `old` and keeps what is written.
#[must_use]
pub const fn kept(old: u8, data: u8, bits: u8) -> u8 {
    old & !bits | data & bits
}

/// The flags that are left of `flags`: one goes away when a one is written to it.
#[must_use]
pub const fn left(flags: u8, data: u8, bits: u8) -> u8 {
    flags & !(data & bits)
}

#[cfg(test)]
pub(crate) mod tests;
