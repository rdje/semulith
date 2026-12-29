//! The `SiFive` UART of the FU540-C000 (manual v1p5, §13), unit `sifive-uart-lab-v0`.
//!
//! Seven 32-bit registers and two eight-entry FIFOs, which is all the state a guest can reach
//! (the dossier's hidden-state census). The manual fixes most of the behaviour. Two board
//! decisions, in `profiles/netboard-lab-v0/board.sexp`, fix the rest:
//!
//! - `D-BOARD-UART-WIRE`: characters move when the guest polls. A read of `txdata`, `rxdata` or
//!   `ip` answers from the state it finds; then one character time passes, in which at most one
//!   character leaves and at most one arrives. Nothing in the contract relates the serial clock
//!   to instructions, so no other access moves the wire. A driver that ignores `full` therefore
//!   loses characters here, as it can on the hardware.
//! - `D-BOARD-UART-SILENCES`: where the manual says nothing. The FIFOs are empty at reset. A
//!   watermark bit is the plain level of its FIFO's occupancy. Undefined bits read zero and
//!   ignore writes, and so does an offset that holds no register. [`Notes`] counts each guest
//!   access that relied on one of the last two, since a guest cannot see that it did.
use semulith_core::env::{AccessWidth, Failure};
use std::collections::VecDeque;

/// Offset of `txdata`: a write queues a character, a read returns the full flag.
pub const TXDATA: u64 = 0x00;
/// Offset of `rxdata`: a read takes the next received character, or returns the empty flag.
pub const RXDATA: u64 = 0x04;
/// Offset of `txctrl`: transmit enable, stop bits and the transmit watermark.
pub const TXCTRL: u64 = 0x08;
/// Offset of `rxctrl`: receive enable and the receive watermark.
pub const RXCTRL: u64 = 0x0C;
/// Offset of `ie`: the two watermark interrupt enables.
pub const IE: u64 = 0x10;
/// Offset of `ip`: the two watermark conditions, read-only.
pub const IP: u64 = 0x14;
/// Offset of `div`: the baud-rate divisor.
pub const DIV: u64 = 0x18;

/// Entries in each FIFO (Table 58).
pub const FIFO_DEPTH: usize = 8;
/// The divisor at reset, `div_init` (Table 58).
pub const DIV_INIT: u32 = 289;

/// `txdata` bit 31 on a read: the transmit FIFO cannot accept a character.
const FULL: u32 = 1 << 31;
/// `rxdata` bit 31 on a read: the receive FIFO held no character.
const EMPTY: u32 = 1 << 31;
/// `txctrl` and `rxctrl` bit 0: the channel is active.
const ENABLE: u32 = 1;
/// `ie` and `ip` bit 0, the transmit watermark.
const TXWM: u32 = 1;
/// `ie` and `ip` bit 1, the receive watermark.
const RXWM: u32 = 1 << 1;

/// The fields a write to `txdata` may carry: the character, and the read-only full flag.
const TXDATA_FIELDS: u32 = FULL | 0xFF;
/// The fields of `txctrl`: `txen`, `nstop` and `txcnt`.
const TXCTRL_FIELDS: u32 = 0x0007_0003;
/// The fields of `rxctrl`: `rxen` and `rxcnt`.
const RXCTRL_FIELDS: u32 = 0x0007_0001;
/// The fields of `ie`.
const IE_FIELDS: u32 = TXWM | RXWM;
/// The 20 bits of `div` (`div_width`, Table 58).
const DIV_FIELDS: u32 = 0x000F_FFFF;

/// What a guest did that it cannot observe going wrong. A probe reads these to say why a run
/// went badly; no guest access returns them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Notes {
    /// Characters written to `txdata` while it was full, which the UART ignored (§13.4).
    pub lost_characters: u64,
    /// Accesses to an offset that holds no register (`REQ-D-UART-OFFMAP`).
    pub off_map: u64,
    /// Writes that set a bit no table defines (`REQ-D-UART-RESERVED`).
    pub undefined_bits: u64,
    /// Writes that leave the receiver on with a divide ratio under 16, too few samples to tell
    /// a bit from noise (§13.9).
    pub broken_rules: u64,
}

/// How a chip's instance is made (Table 58; for the FE310-G002, Table 54 of its manual v19p07).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shape {
    /// The bits of `div` that hold something, `div_width`.
    pub div_bits: u32,
    /// The divisor after a reset, `div_init`.
    pub div_init: u32,
}

/// One UART with its two ends: the registers a guest reaches, and the recorded wire.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Uart {
    tx: VecDeque<u8>,
    rx: VecDeque<u8>,
    txctrl: u32,
    rxctrl: u32,
    ie: u32,
    div: u32,
    div_fields: u32,
    /// Characters move when the guest polls. If not, the owner says when they do.
    moves_when_polled: bool,
    arriving: VecDeque<u8>,
    sent: Vec<u8>,
    notes: Notes,
}

impl Uart {
    /// The UART after a cold reset, with `input` recorded as what the other end of the wire
    /// will send. A character waits there until the receiver is on and has room for it.
    #[must_use]
    pub fn new(input: &[u8]) -> Self {
        Self {
            tx: VecDeque::with_capacity(FIFO_DEPTH),
            rx: VecDeque::with_capacity(FIFO_DEPTH),
            txctrl: 0,
            rxctrl: 0,
            ie: 0,
            div: DIV_INIT,
            div_fields: DIV_FIELDS,
            moves_when_polled: true,
            arriving: input.iter().copied().collect(),
            sent: Vec::new(),
            notes: Notes::default(),
        }
    }

    /// A UART after a reset whose owner has a clock: [`Uart::begin`] and [`Uart::arrives`] move the characters.
    ///
    /// # Panics
    /// If `div` has no bit, or more than 32.
    #[must_use]
    pub fn clocked(shape: Shape) -> Self {
        assert!((1..=32).contains(&shape.div_bits), "{shape:?}");
        Self {
            div: shape.div_init,
            div_fields: u32::MAX >> (32 - shape.div_bits),
            moves_when_polled: false,
            ..Self::new(&[])
        }
    }

    /// The next character begins to leave, if the transmitter is on and there is one: the character, and how many bits
    /// its frame has, with the start bit and the stop bits.
    pub fn begin(&mut self) -> Option<(u8, u64)> {
        let is_on = self.txctrl & ENABLE != 0;
        let character = is_on.then(|| self.tx.pop_front())??;
        Some((character, 10 + u64::from(self.txctrl >> 1 & 1)))
    }

    /// How many cycles of the input clock a bit takes (§13.9).
    #[must_use]
    pub fn bit(&self) -> u64 {
        u64::from(self.div) + 1
    }

    /// The receiver is on and has a place.
    #[must_use]
    pub fn listens(&self) -> bool {
        self.rxctrl & ENABLE != 0 && self.rx.len() < FIFO_DEPTH
    }

    /// `character` has arrived whole. It is lost if the receiver is off or has no place.
    pub fn arrives(&mut self, character: u8) {
        if self.listens() {
            self.rx.push_back(character);
        }
    }

    /// The block's interrupt: a watermark that is enabled.
    #[must_use]
    pub fn interrupt(&self) -> bool {
        self.watermarks() & self.ie != 0
    }

    /// A guest load of `width` at `offset`, in raw bits.
    ///
    /// # Errors
    /// [`Failure::AccessFault`] for a width other than 32 bits, [`Failure::Misaligned`] for an
    /// offset that is not a multiple of four. A refused load changes nothing.
    pub fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        check(offset, width)?;
        let value = match offset {
            TXDATA if self.tx.len() == FIFO_DEPTH => FULL,
            TXDATA => 0,
            RXDATA => self.rx.pop_front().map_or(EMPTY, u32::from),
            TXCTRL => self.txctrl,
            RXCTRL => self.rxctrl,
            IE => self.ie,
            IP => self.watermarks(),
            DIV => self.div,
            _ => {
                self.notes.off_map += 1;
                0
            }
        };
        if self.moves_when_polled && matches!(offset, TXDATA | RXDATA | IP) {
            self.character_time();
        }
        Ok(u64::from(value))
    }

    /// A guest store of the low `width` bits of `data` at `offset`.
    ///
    /// # Errors
    /// As [`Uart::load`]; a refused store changes nothing.
    pub fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        check(offset, width)?;
        let bytes = data.to_le_bytes();
        let word = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        match offset {
            TXDATA => {
                self.fields(word, TXDATA_FIELDS);
                if self.tx.len() < FIFO_DEPTH {
                    self.tx.push_back(bytes[0]);
                } else {
                    self.notes.lost_characters += 1;
                }
            }
            TXCTRL => self.txctrl = self.fields(word, TXCTRL_FIELDS),
            RXCTRL => self.rxctrl = self.fields(word, RXCTRL_FIELDS),
            IE => self.ie = self.fields(word, IE_FIELDS),
            DIV => self.div = self.fields(word, self.div_fields),
            // Read-only registers: the write does nothing, and is noted as any other is.
            RXDATA => {
                self.fields(word, EMPTY | 0xFF);
            }
            IP => {
                self.fields(word, IE_FIELDS);
            }
            _ => self.notes.off_map += 1,
        }
        if matches!(offset, RXCTRL | DIV) && self.rxctrl & ENABLE != 0 && self.div + 1 < 16 {
            self.notes.broken_rules += 1;
        }
        Ok(())
    }

    /// The characters that have left on the wire so far, in order.
    #[must_use]
    pub fn sent(&self) -> &[u8] {
        &self.sent
    }

    /// The run is over: time passes with no guest access, so every queued character leaves if
    /// the transmitter is on. Returns all that was sent.
    pub fn finish(&mut self) -> &[u8] {
        if self.txctrl & ENABLE != 0 {
            self.sent.extend(self.tx.drain(..));
        }
        &self.sent
    }

    /// The other end of the wire sends `characters` too, after what it is still sending.
    pub(crate) fn will_arrive(&mut self, characters: &[u8]) {
        self.arriving.extend(characters);
    }

    /// The characters that are left over: those queued to be sent, and those of the recorded
    /// input that no read of `rxdata` has taken.
    #[must_use]
    pub fn left_over(&self) -> (usize, usize) {
        (self.tx.len(), self.rx.len() + self.arriving.len())
    }

    /// What the guest did that no register reports.
    #[must_use]
    pub fn notes(&self) -> Notes {
        self.notes
    }

    /// `ip`: each bit is the level of its FIFO's occupancy against its threshold (§13.8).
    fn watermarks(&self) -> u32 {
        let threshold = |control: u32| ((control >> 16) & 7) as usize;
        let transmit = self.tx.len() < threshold(self.txctrl);
        let receive = self.rx.len() > threshold(self.rxctrl);
        (u32::from(transmit) * TXWM) | (u32::from(receive) * RXWM)
    }

    /// One character time on the wire, in both directions at once.
    fn character_time(&mut self) {
        if self.txctrl & ENABLE != 0 {
            self.sent.extend(self.tx.pop_front());
        }
        if self.rxctrl & ENABLE != 0 && self.rx.len() < FIFO_DEPTH {
            self.rx.extend(self.arriving.pop_front());
        }
    }

    /// The defined `fields` of a written `word`; a bit set outside them is noted.
    fn fields(&mut self, word: u32, fields: u32) -> u32 {
        self.notes.undefined_bits += u64::from(word & !fields != 0);
        word & fields
    }
}

/// The accesses §13.3 defines: 32 bits wide, naturally aligned.
fn check(offset: u64, width: AccessWidth) -> Result<(), Failure> {
    if width != AccessWidth::W {
        return Err(Failure::AccessFault);
    }
    if !offset.is_multiple_of(width.bytes()) {
        return Err(Failure::Misaligned);
    }
    Ok(())
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
