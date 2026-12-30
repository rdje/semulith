//! What the devices of the nRF52833 have in common that reach the memory by themselves (product specification, §4.6):
//! a buffer in the data RAM, by its address and its size.
//!
//! Such a device has three registers for each buffer. `PTR` has its address, `MAXCNT` has its size, and `AMOUNT` says how many
//! bytes the last one has taken. The device takes over the first two when it begins with a buffer, so a program can prepare
//! the next one in the meantime.
//!
//! The specification says of a buffer outside the data RAM only that it "may result in a HardFault or RAM corruption". Here a
//! byte that goes there is lost, one that comes from there is 0, and [`Buffer::strays`] counts both.

/// Offset of the address of a buffer from the first of its registers.
pub const PTR: u64 = 0;
/// Of its size.
pub const MAXCNT: u64 = 4;
/// Of the number of bytes that the last one has taken.
pub const AMOUNT: u64 = 8;

/// The memory as a device sees it.
pub trait Ram {
    /// The byte at an address, if the data RAM is there.
    fn get(&mut self, address: u32) -> Option<u8>;

    /// Stores a byte. `None` if there is no data RAM.
    fn put(&mut self, address: u32, byte: u8) -> Option<()>;
}

/// A buffer with which a device works.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Open {
    address: u32,
    size: u16,
    done: u16,
}

/// The registers of a buffer, and the one that is in use.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Buffer {
    pointer: u32,
    size: u16,
    amount: u16,
    open: Option<Open>,
    strays: u64,
}

impl Buffer {
    /// The registers after a reset.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            pointer: 0,
            size: 0,
            amount: 0,
            open: None,
            strays: 0,
        }
    }

    /// What a register reads, by its offset from the first one.
    #[must_use]
    pub fn read(&self, offset: u64) -> Option<u32> {
        match offset {
            PTR => Some(self.pointer),
            MAXCNT => Some(self.size.into()),
            AMOUNT => Some(self.amount.into()),
            _ => None,
        }
    }

    /// A store to a register.
    pub fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        match offset {
            PTR => self.pointer = data,
            MAXCNT => self.size = data as u16,
            _ => return None,
        }
        Some(())
    }

    /// The device begins with the buffer that the registers name.
    pub fn begin(&mut self) {
        self.open = Some(Open {
            address: self.pointer,
            size: self.size,
            done: 0,
        });
    }

    /// Whether a buffer is in use.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Whether every byte of it is.
    #[must_use]
    pub fn is_done(&self) -> bool {
        self.open.is_some_and(|open| open.done == open.size)
    }

    /// Its next byte. Asked only while there is one.
    pub fn get(&mut self, ram: &mut dyn Ram) -> u8 {
        let byte = self.peek(ram);
        self.next();
        byte
    }

    /// Its next byte, which stays the next one. A device that has asked in this way says with [`Buffer::skip`] that it has used it.
    pub fn peek(&mut self, ram: &mut dyn Ram) -> u8 {
        let address = self.place();
        address
            .and_then(|address| ram.get(address))
            .unwrap_or_else(|| {
                self.strays += 1;
                0
            })
    }

    /// The next byte is used without a look at the memory.
    pub fn skip(&mut self) {
        self.next();
    }

    /// Its next byte becomes `byte`. Asked only while there is room.
    pub fn put(&mut self, ram: &mut dyn Ram, byte: u8) {
        let address = self.next();
        if address.and_then(|address| ram.put(address, byte)).is_none() {
            self.strays += 1;
        }
    }

    /// Where the next byte is.
    fn place(&self) -> Option<u32> {
        self.open
            .map(|open| open.address.wrapping_add(open.done.into()))
    }

    fn next(&mut self) -> Option<u32> {
        let address = self.place();
        self.open.as_mut()?.done += 1;
        address
    }

    /// The device is done with the buffer, and `AMOUNT` says how much of it was used.
    pub fn end(&mut self) {
        if let Some(open) = self.open.take() {
            self.amount = open.done;
        }
    }

    /// The device is turned off, and the buffer is forgotten.
    pub fn forget(&mut self) {
        self.open = None;
    }

    /// How many bytes went to or came from a place without data RAM. A guest cannot see it.
    #[must_use]
    pub const fn strays(&self) -> u64 {
        self.strays
    }
}
