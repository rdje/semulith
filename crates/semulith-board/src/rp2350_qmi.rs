//! The flash interface of the RP2350 (data sheet, §12.14), unit `rp2350-qmi-lab-v0`: it reads and writes two
//! memories behind the pins of the chip as if they were memory of the chip itself, and a program can send them
//! commands of its own.
//!
//! The memories hang on [`Wires`]. [`Qmi::fetch`] and [`Qmi::put`] are an access of the bus to one of the two
//! windows of 16 MiB; the time that they return has passed for the block when they come back. [`Qmi::advance`] is the
//! time in between, in which the direct mode works; with 0 cycles it brings the select pins up to date.
//!
//! The times of the pins within a transfer (`SELECT_SETUP`, `SELECT_HOLD`, `MIN_DESELECT` and both `RXDELAY`) are
//! held and change nothing: what hangs on the lines here has no delay.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`; until
//! one does, the model does this:
//!
//! - `ALIAS-READ`, `ACCESS-OTHER`, `RESERVED`: as [`crate::rp2040_bus`] says. [`Qmi::off_map`] counts.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `QUEUE-DEPTH`: each queue takes four pieces.
//! - `QUEUE-PLACE`: a write to `DIRECT_TX` at the place that clears bits sends 0, and at the other two what it brings.
//! - `WIDTH-INVALID`: the width 3 is four lines.
//! - `RX-EMPTY`: an empty queue gives 0.
//! - `DISABLE`: a byte on its way ends, and what waits in the queue stays there.
//! - `SUFFIX-LENGTH`: any length but 0 is 8 bits.
//! - `ACCESS-TIME`: an access takes the clocks of its phases, and nothing for the select pin.
//! - `CHAIN-ADDRESS`: a transfer goes on if the memory's own addresses follow each other.
//! - `DIRECT-COOLDOWN`: the direct mode ends a transfer that waits for its next address.
//! - `SIZE-LARGE`: a size above 4 MiB is 4 MiB.
//! - `FLAGS-RESET`: the flags say after a reset that both queues are empty.
use crate::rp2040_bus::{Block, Change};
use crate::spi::{Frame, Wires};
use std::collections::VecDeque;

/// Offset of the register that controls the direct mode.
pub const DIRECT_CSR: u64 = 0x00;
/// Of what the direct mode sends.
pub const DIRECT_TX: u64 = 0x04;
/// Of what it has heard.
pub const DIRECT_RX: u64 = 0x08;
/// Of the first window's five registers: the times, the shape and the command of a read, and those of a write.
pub const M0_TIMING: u64 = 0x0C;
/// Of the second window's.
pub const M1_TIMING: u64 = 0x20;
/// Of the first of eight registers that say where a pane of 4 MiB is in its memory.
pub const ATRANS0: u64 = 0x34;
const PANES_END: u64 = 0x54;

/// The registers of a window.
const TIMING: usize = 0;
const RFMT: usize = 1;
const RCMD: usize = 2;
const WFMT: usize = 3;
const WCMD: usize = 4;
/// What each can hold.
const HOLDS: [u32; 5] = [0xF3FF_F7FF, 0x1007_D3FF, 0xFFFF, 0x1007_D3FF, 0xFFFF];
/// What a pane can hold.
const PANE: u32 = 0x07FF_0FFF;

const EN: u32 = 1;
const BUSY: u32 = 1 << 1;
/// From here on a bit for each select pin that is low.
const ASSERT: u32 = 2;
/// From here on one for each that is low while the direct mode is busy.
const AUTO: u32 = 6;
const TXFULL: u32 = 1 << 10;
const TXEMPTY: u32 = 1 << 11;
const TXLEVEL: u32 = 12;
const RXEMPTY: u32 = 1 << 16;
const RXFULL: u32 = 1 << 17;
const RXLEVEL: u32 = 18;
const CLKDIV: u32 = 22;
/// What a program can write in `DIRECT_CSR`.
const CSR: u32 = 0xFFC0_00CD;

/// A piece of the queue has 16 bits, not 8.
const DWIDTH: u32 = 1 << 18;
const OE: u32 = 1 << 19;
const NOPUSH: u32 = 1 << 20;
/// What a piece of the queue holds.
const PIECE: u32 = 0x1F_FFFF;
/// How many pieces each queue takes.
const DEPTH: usize = 4;

/// A read or a write begins with a command.
const PREFIX: u32 = 1 << 12;
/// Both edges of the clock carry data.
const DTR: u32 = 1 << 28;
const COOLDOWN: u32 = 30;
const PAGEBREAK: u32 = 28;
const MAX_SELECT: u32 = 17;
/// The unit of the two times above, in cycles.
const UNIT: u64 = 64;

/// Bytes of a sector, in which panes are measured.
const SECTOR: u32 = 12;
const WINDOW: u32 = 0xFF_FFFF;

/// Why the bus gets an error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The direct mode is on.
    Direct,
    /// The pane does not reach so far.
    Unmapped,
}

/// A transfer whose select pin is still low, because the next access may go on with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Burst {
    window: usize,
    is_write: bool,
    next: u32,
    /// Cycles since the pin went low.
    held: u64,
    /// Cycles until it goes high.
    left: u64,
}

/// A piece of the queue that the direct mode is sending.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Shift {
    piece: u32,
    /// Bytes that have begun.
    bytes: u32,
    heard: u32,
    /// Cycles to the end of this byte.
    left: u64,
}

/// The interface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Qmi {
    csr: u32,
    tx: VecDeque<u32>,
    rx: VecDeque<u32>,
    shift: Option<Shift>,
    /// Cycles in which it is still busy after the last byte.
    tail: u64,
    windows: [[u32; 5]; 2],
    panes: [u32; 8],
    burst: Option<Burst>,
    /// The levels of the select pins.
    levels: u32,
    off_map: u64,
}

impl Default for Qmi {
    fn default() -> Self {
        Self::new()
    }
}

/// A divider holds 0 for 256.
const fn divider(field: u32) -> u64 {
    match field & 0xFF {
        0 => 256,
        divider => divider as u64,
    }
}

/// How many lines the code in the lowest bits stands for.
const fn lanes(code: u32) -> u32 {
    match code & 3 {
        0 => 1,
        1 => 2,
        _ => 4,
    }
}

/// Send and hear `bits`, in pieces of up to 8, and say how many clocks that takes.
fn exchange(wires: &mut dyn Wires, lanes: u32, bits: u32, sent: Option<u32>) -> (u32, u64) {
    let (mut left, mut heard) = (bits, 0);
    while left > 0 {
        let bits = left.min(8);
        left -= bits;
        let sent = sent.map(|sent| ((sent >> left) << (8 - bits)) as u8);
        let answer = wires.transfer(Frame {
            mode: 0,
            lanes,
            bits,
            sent,
        });
        heard = heard << bits | u32::from(answer) >> (8 - bits);
    }
    (heard, u64::from(bits.div_ceil(lanes)))
}

impl Qmi {
    /// The block after a power-up: both memories are read with the command 03h over one line.
    #[must_use]
    pub fn new() -> Self {
        let window = [0x4000_0004, 0x1000, 0xA003, 0x1000, 0xA002];
        Self {
            csr: 6 << CLKDIV,
            tx: VecDeque::new(),
            rx: VecDeque::new(),
            shift: None,
            tail: 0,
            windows: [window; 2],
            panes: std::array::from_fn(|pane| 0x400 << 16 | (pane as u32 % 4) << 10),
            burst: None,
            levels: 3,
            off_map: 0,
        }
    }

    /// The reset that the reset controller gives to this block. The pins follow with the next [`Qmi::advance`].
    pub fn reset(&mut self) {
        *self = Self {
            levels: self.levels,
            off_map: self.off_map,
            ..Self::new()
        };
    }

    /// Let `cycles` cycles of the system clock pass.
    pub fn advance(&mut self, mut cycles: u64, wires: &mut dyn Wires) {
        if let Some(burst) = &mut self.burst {
            if burst.left <= cycles || self.csr & EN != 0 {
                self.burst = None;
            } else {
                burst.left -= cycles;
                burst.held += cycles;
            }
        }
        self.choose(wires);
        loop {
            if let Some(mut shift) = self.shift {
                let step = shift.left.min(cycles);
                shift.left -= step;
                cycles -= step;
                self.shift = Some(shift);
                if shift.left > 0 {
                    break;
                }
                self.goes_on(shift, wires);
            } else if self.may_begin() {
                let piece = self.tx.pop_front().unwrap_or(0);
                self.goes_on(
                    Shift {
                        piece,
                        bytes: 0,
                        heard: 0,
                        left: 0,
                    },
                    wires,
                );
            } else {
                self.tail = self.tail.saturating_sub(cycles);
                break;
            }
        }
        self.choose(wires);
    }

    /// The next piece of the queue can go out.
    fn may_begin(&self) -> bool {
        self.csr & EN != 0 && !self.tx.is_empty() && self.rx.len() < DEPTH
    }

    /// The next byte of a piece, or its end.
    fn goes_on(&mut self, shift: Shift, wires: &mut dyn Wires) {
        let Shift {
            piece,
            bytes,
            heard,
            ..
        } = shift;
        let clock = divider(self.csr >> CLKDIV);
        if bytes > u32::from(piece & DWIDTH != 0) {
            self.shift = None;
            self.tail = clock.div_ceil(2);
            if piece & NOPUSH == 0 {
                self.rx.push_back(heard);
            }
            return;
        }
        let lanes = lanes(piece >> 16);
        let is_driven = lanes == 1 || piece & OE != 0;
        let sent = piece >> (8 * bytes) & 0xFF;
        let (answer, clocks) = exchange(wires, lanes, 8, is_driven.then_some(sent));
        self.shift = Some(Shift {
            piece,
            bytes: bytes + 1,
            heard: heard | answer << (8 * bytes),
            left: clocks * clock,
        });
    }

    /// `BUSY`: also while a full queue holds it up.
    fn is_busy(&self) -> bool {
        self.shift.is_some() || self.tail > 0 || self.csr & EN != 0 && !self.tx.is_empty()
    }

    /// Give the select pins their levels.
    fn choose(&mut self, wires: &mut dyn Wires) {
        let mut low = self.csr >> ASSERT & 3;
        if self.is_busy() {
            low |= self.csr >> AUTO & 3;
        }
        if let Some(burst) = self.burst {
            low |= 1 << burst.window;
        }
        let levels = !low & 3;
        if levels != self.levels {
            self.levels = levels;
            wires.select(levels);
        }
    }

    /// Where in which memory the bus reaches with `address`, an offset in the 32 MiB of both windows.
    fn place(&self, address: u32, is_translated: bool) -> Result<(usize, u32), Refusal> {
        if self.csr & EN != 0 {
            return Err(Refusal::Direct);
        }
        let window = (address >> 24 & 1) as usize;
        if !is_translated {
            return Ok((window, address & WINDOW));
        }
        let pane = self.panes[(address >> 22 & 7) as usize];
        let inside = address & 0x3F_FFFF;
        if inside >> SECTOR >= pane >> 16 {
            return Err(Refusal::Unmapped);
        }
        Ok((window, (pane << SECTOR).wrapping_add(inside) & WINDOW))
    }

    /// Read `bytes` bytes, 1 to 8, at `address`, an offset in the 32 MiB of both windows, and say how many cycles
    /// the bus waits. The first byte is the lowest.
    ///
    /// # Errors
    /// A [`Refusal`]: nothing goes over the lines.
    pub fn fetch(
        &mut self,
        address: u32,
        bytes: u32,
        is_translated: bool,
        wires: &mut dyn Wires,
    ) -> Result<(u64, u64), Refusal> {
        let (window, at) = self.place(address, is_translated)?;
        let mut clocks = self.begin(window, false, at, wires);
        let lanes = lanes(self.windows[window][RFMT] >> 8);
        let mut word = 0;
        for byte in 0..bytes {
            let (heard, more) = exchange(wires, lanes, 8, None);
            word |= u64::from(heard) << (8 * byte);
            clocks += more;
        }
        Ok((word, self.end(bytes, clocks, wires)))
    }

    /// Write `data`, the first byte at `address`, and say how many cycles that takes. Whether a window may be written
    /// is the cache's business.
    ///
    /// # Errors
    /// As [`Qmi::fetch`].
    pub fn put(
        &mut self,
        address: u32,
        data: &[u8],
        is_translated: bool,
        wires: &mut dyn Wires,
    ) -> Result<u64, Refusal> {
        let (window, at) = self.place(address, is_translated)?;
        let mut clocks = self.begin(window, true, at, wires);
        let lanes = lanes(self.windows[window][WFMT] >> 8);
        for byte in data {
            clocks += exchange(wires, lanes, 8, Some(u32::from(*byte))).1;
        }
        Ok(self.end(data.len() as u32, clocks, wires))
    }

    /// Everything before the data: nothing, if the transfer before goes on. The clocks that it takes.
    fn begin(&mut self, window: usize, is_write: bool, at: u32, wires: &mut dyn Wires) -> u64 {
        if let Some(burst) = self.burst {
            if (burst.window, burst.is_write, burst.next) == (window, is_write, at) {
                return 0;
            }
            self.burst = None;
            self.choose(wires);
        }
        self.burst = Some(Burst {
            window,
            is_write,
            next: at,
            held: 0,
            left: 0,
        });
        self.choose(wires);
        let registers = self.windows[window];
        let (shape, command) = if is_write {
            (registers[WFMT], registers[WCMD])
        } else {
            (registers[RFMT], registers[RCMD])
        };
        // The clock has half the rate then, and two parts of the transfer use one edge alone.
        let slow = if shape & DTR != 0 { 2 } else { 1 };
        let mut clocks = 0;
        if shape & PREFIX != 0 {
            clocks += slow * exchange(wires, lanes(shape), 8, Some(command & 0xFF)).1;
        }
        clocks += exchange(wires, lanes(shape >> 2), 24, Some(at)).1;
        if shape >> 14 & 3 != 0 {
            clocks += exchange(wires, lanes(shape >> 4), 8, Some(command >> 8)).1;
        }
        let pause = lanes(shape >> 6);
        let level = (pause == 1).then_some(0);
        clocks + slow * exchange(wires, pause, 4 * (shape >> 16 & 7), level).1
    }

    /// The data are over. The select pin stays low if another access may go on here.
    fn end(&mut self, bytes: u32, clocks: u64, wires: &mut dyn Wires) -> u64 {
        let mut burst = self.burst.take().expect("a transfer has begun");
        let timing = self.windows[burst.window][TIMING];
        let clock = divider(timing);
        let cycles = clocks * clock;
        burst.held += cycles;
        burst.next += bytes;
        let page = match timing >> PAGEBREAK & 3 {
            0 => 0,
            code => (64 << (2 * code)) - 1,
        };
        let is_at_a_page = page != 0 && burst.next & page == 0;
        let most = match timing >> MAX_SELECT & 0x3F {
            0 => u64::MAX,
            most => UNIT * u64::from(most),
        };
        let cooldown = UNIT * u64::from(timing >> COOLDOWN);
        if cooldown != 0 && !is_at_a_page && burst.held < most {
            burst.left = (cooldown + clock.div_ceil(2)).min(most - burst.held);
            self.burst = Some(burst);
        }
        self.choose(wires);
        cycles
    }

    /// How many accesses have reached no register. A guest cannot see it.
    #[must_use]
    pub const fn off_map(&self) -> u64 {
        self.off_map
    }

    /// The register of a window at `offset`.
    const fn window(offset: u64) -> (usize, usize) {
        let register = (offset - M0_TIMING) as usize / 4;
        (register / 5, register % 5)
    }
}

impl Block for Qmi {
    fn read(&mut self, offset: u64) -> Option<u32> {
        let flag = |is_set: bool, bits| if is_set { bits } else { 0 };
        Some(match offset {
            DIRECT_CSR => {
                self.csr
                    | flag(self.is_busy(), BUSY)
                    | flag(self.tx.len() == DEPTH, TXFULL)
                    | flag(self.tx.is_empty(), TXEMPTY)
                    | flag(self.rx.is_empty(), RXEMPTY)
                    | flag(self.rx.len() == DEPTH, RXFULL)
                    | (self.tx.len() as u32) << TXLEVEL
                    | (self.rx.len() as u32) << RXLEVEL
            }
            DIRECT_RX => self.rx.pop_front().unwrap_or(0),
            M0_TIMING..ATRANS0 => {
                let (window, register) = Self::window(offset);
                self.windows[window][register]
            }
            ATRANS0..PANES_END => self.panes[(offset - ATRANS0) as usize / 4],
            _ => return None,
        })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        match offset {
            DIRECT_CSR => self.csr = change.of(self.csr, data) & CSR,
            DIRECT_TX => {
                if self.tx.len() < DEPTH {
                    self.tx.push_back(change.of(0, data) & PIECE);
                }
            }
            M0_TIMING..ATRANS0 => {
                let (window, register) = Self::window(offset);
                let word = &mut self.windows[window][register];
                *word = change.of(*word, data) & HOLDS[register];
            }
            ATRANS0..PANES_END => {
                let pane = &mut self.panes[(offset - ATRANS0) as usize / 4];
                *pane = change.of(*pane, data) & PANE;
            }
            _ => return None,
        }
        Some(())
    }

    fn strays(&mut self) -> &mut u64 {
        &mut self.off_map
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
