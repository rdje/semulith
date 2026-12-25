//! The `TL16C550C` serial port (data sheet SLLS177I), unit `tl16c550c-lab-v0`: the part that boards
//! and drivers call a 16550.
//!
//! Twelve registers behind eight byte addresses, two FIFOs of 16 places and one shift register each
//! way, which is all that a register read can show (the dossier's hidden-state census). The model
//! has no clock of its own. Whoever composes it hands its baud generator the cycles of the input clock
//! ([`Tl16c550c::clock`]), says when a character time has passed ([`Tl16c550c::character_time`]), what arrives on the line ([`Tl16c550c::arrive`]) and how the
//! modem inputs stand ([`Tl16c550c::drive`]). The line carries whole characters, each with the levels
//! that its sender's format gives it ([`Frame`]).
//!
//! The data sheet leaves 16 points open. A board that composes the part answers each in its
//! `board.sexp`; until one does, the model does this, and [`Notes`] counts what a guest cannot see:
//!
//! - `BUS`: only the three address lines of the part count. The board maps registers and widths.
//! - `RESET-KEEPS`: SCR, the divisor and RBR hold 0 when power is applied.
//! - `FCR-RESERVED`, `LSR-WRITE`, `MSR-WRITE`: the write does nothing, and is noted.
//! - `FCR-ERRORS`: a cleared receiver FIFO leaves the errors that LSR already shows.
//! - `RBR-EMPTY`: a read with no character waiting returns the last one again, and is noted.
//! - `RBR-UPPER`: the bits above a short character read 0.
//! - `THR-FULL`: a character written with no place free is lost, and is noted.
//! - `TIMEOUT`: the time-out comes when the fourth quiet character time has passed.
//! - `TIMEOUT-ENABLE`: IER bit 0 enables it, as it does the received data interrupt.
//! - `TIMEOUT-TIE`: IIR names the received data interrupt first. The time-out is there for the
//!   characters that do not reach the trigger level.
//! - `THRE-DELAY`: the transmitter interrupt comes at once.
//! - `AUTOFLOW-NO-FIFO`: auto-CTS works without the FIFOs; auto-RTS does not, having no level.
//! - `INPUTS`: the modem inputs rest inactive until the board drives them.
//! - `DIVISOR-ZERO`: characters move all the same, as with a divisor of 1, and each is noted.
mod frame;
pub use frame::{half_bits, Frame};

use std::collections::VecDeque;

/// Address 0: RBR on a read, THR on a write; the divisor's low byte (DLL) while DLAB is set.
pub const DATA: u8 = 0;
/// Address 1: the interrupt enable register; the divisor's high byte (DLM) while DLAB is set.
pub const IER: u8 = 1;
/// Address 2 on a read: the interrupt identification register.
pub const IIR: u8 = 2;
/// Address 2 on a write: the FIFO control register.
pub const FCR: u8 = 2;
/// Address 3: the line control register.
pub const LCR: u8 = 3;
/// Address 4: the modem control register.
pub const MCR: u8 = 4;
/// Address 5: the line status register.
pub const LSR: u8 = 5;
/// Address 6: the modem status register.
pub const MSR: u8 = 6;
/// Address 7: the scratch register.
pub const SCR: u8 = 7;

/// Places in each FIFO.
pub const FIFO_DEPTH: usize = 16;

/// IER bit 0: the received data available and the time-out interrupts.
const ERBI: u8 = 1;
/// IER bit 1: the transmitter interrupt.
const ETBEI: u8 = 1 << 1;
/// IER bit 2: the receiver line status interrupt.
const ELSI: u8 = 1 << 2;
/// IER bit 3: the modem status interrupt.
const EDSSI: u8 = 1 << 3;

/// IIR bits 3 to 0 when nothing is pending, and for each interrupt (Table 7-5).
const NONE: u8 = 0x1;
const LINE_STATUS: u8 = 0x6;
const RECEIVED: u8 = 0x4;
const TIMED_OUT: u8 = 0xC;
const EMPTY: u8 = 0x2;
const MODEM_STATUS: u8 = 0x0;
/// IIR bits 7 and 6: the FIFOs are enabled.
const FIFOS_ON: u8 = 0xC0;

/// FCR bit 0: both FIFOs are enabled.
const FIFO_ENABLE: u8 = 1;
/// FCR bit 1: clear the receiver FIFO.
const CLEAR_RECEIVER: u8 = 1 << 1;
/// FCR bit 2: clear the transmitter FIFO.
const CLEAR_TRANSMITTER: u8 = 1 << 2;
/// FCR bits 5 and 4: reserved.
const FCR_RESERVED: u8 = 0x30;
/// The bits of FCR that stay: the trigger level, the DMA mode and the enable.
const FCR_KEPT: u8 = 0xC9;

/// LCR bit 2: more than one stop bit.
const STOP: u8 = 1 << 2;
/// LCR bit 3: a parity bit.
const PARITY: u8 = 1 << 3;
/// LCR bit 6: hold SOUT at the spacing level.
const BREAK: u8 = 1 << 6;
/// LCR bit 7: addresses 0 and 1 are the divisor.
const DLAB: u8 = 1 << 7;

/// MCR bit 0, and the output DTR.
pub const DTR: u8 = 1;
/// MCR bit 1, and the output RTS.
pub const RTS: u8 = 1 << 1;
/// MCR bit 2, and the output OUT1.
pub const OUT1: u8 = 1 << 2;
/// MCR bit 3, and the output OUT2.
pub const OUT2: u8 = 1 << 3;
/// MCR bit 4: the loop-back.
const LOOP: u8 = 1 << 4;
/// MCR bit 5: autoflow control.
const AUTOFLOW: u8 = 1 << 5;
/// The bits of MCR that exist; bits 6 and 7 are always 0.
const MCR_FIELDS: u8 = 0x3F;

/// LSR bit 0: a character waits.
const DR: u8 = 1;
/// LSR bit 1: an overrun.
const OE: u8 = 1 << 1;
/// LSR bit 2: the character arrived with a parity error.
pub const PE: u8 = 1 << 2;
/// LSR bit 3: the character arrived without a stop bit.
pub const FE: u8 = 1 << 3;
/// LSR bit 4: a break arrived.
pub const BI: u8 = 1 << 4;
/// The errors that belong to one character.
const CHARACTER_ERRORS: u8 = PE | FE | BI;
/// LSR bit 5: THR, or the transmitter FIFO, is empty.
const THRE: u8 = 1 << 5;
/// LSR bit 6: the shift register is empty too.
const TEMT: u8 = 1 << 6;
/// LSR bit 7: a character with an error is in the receiver FIFO.
const FIFO_ERROR: u8 = 1 << 7;

/// MSR bit 0: CTS has changed. The other changes follow: DSR in bit 1, the end of RI in bit 2 and
/// DCD in bit 3, each four places under its level.
const CTS_CHANGED: u8 = 1;
/// MSR bit 4, and the input CTS.
pub const CTS: u8 = 1 << 4;
/// MSR bit 5, and the input DSR.
pub const DSR: u8 = 1 << 5;
/// MSR bit 6, and the input RI.
pub const RI: u8 = 1 << 6;
/// MSR bit 7, and the input DCD.
pub const DCD: u8 = 1 << 7;

/// Quiet character times that make a time-out.
const TIMEOUT: u8 = 4;

/// What a guest did that it cannot observe going wrong. No register reports these.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Notes {
    /// Characters written to THR with no place free (`REQ-D-16550-THR-FULL`).
    pub lost_characters: u64,
    /// Reads of RBR with no character waiting (`REQ-D-16550-RBR-EMPTY`).
    pub empty_reads: u64,
    /// Writes to LSR or MSR (`REQ-D-16550-LSR-WRITE`, `REQ-D-16550-MSR-WRITE`).
    pub status_writes: u64,
    /// Writes that set FCR bit 4 or 5 (`REQ-D-16550-FCR-RESERVED`).
    pub reserved_bits: u64,
    /// Characters sent with a divisor of 0 (`REQ-D-16550-DIVISOR-ZERO`).
    pub without_a_divisor: u64,
}

/// A received character, and those of its errors that LSR does not show yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Received {
    character: u8,
    errors: u8,
}

/// One serial port: the registers a guest reaches, and the pins a board connects.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tl16c550c {
    receiver: VecDeque<Received>,
    transmitter: VecDeque<u8>,
    /// The transmitter shift register: the character that is leaving.
    leaving: Option<u8>,
    /// The character a read of RBR returned last.
    last_read: u8,
    ier: u8,
    fcr: u8,
    lcr: u8,
    mcr: u8,
    scr: u8,
    divisor: u16,
    /// The baud counter, from the front: the cycles of the input clock since its period began.
    counted: u16,
    /// LSR bits 1 to 4: what a read of LSR shows, and clears.
    errors: u8,
    /// MSR bits 0 to 3: what a read of MSR shows, and clears.
    changes: u8,
    /// The modem inputs that are active, in the bits MSR shows them in.
    inputs: u8,
    /// The transmitter interrupt waits to be reported.
    empty_pending: bool,
    /// Character times since the last arrival or read, counted up to [`TIMEOUT`].
    quiet: u8,
    /// Auto-RTS holds RTS inactive.
    rts_withheld: bool,
    /// Character times until the receiver, after a break, takes the line to mark again.
    spacing: u8,
    notes: Notes,
}

impl Tl16c550c {
    /// The part after power is applied and a master reset.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A master reset (Table 7-2). SCR, the divisor with its counter and RBR keep what they hold,
    /// and so do the modem inputs, which are the board's.
    pub fn master_reset(&mut self) {
        *self = Self {
            last_read: self.last_read,
            scr: self.scr,
            divisor: self.divisor,
            counted: self.counted,
            inputs: self.inputs,
            notes: self.notes,
            ..Self::default()
        };
    }

    /// A guest read of one register. Only the low three bits of `address` reach the part.
    pub fn load(&mut self, address: u8) -> u8 {
        let [low, high] = self.divisor.to_le_bytes();
        match address & 7 {
            DATA if self.divisor_access() => low,
            IER if self.divisor_access() => high,
            DATA => self.take(),
            IER => self.ier,
            IIR => self.identify(),
            LCR => self.lcr,
            MCR => self.mcr,
            LSR => {
                let status = self.line_status();
                self.errors = 0;
                status
            }
            MSR => self.levels() | std::mem::take(&mut self.changes),
            _ => self.scr,
        }
    }

    /// A guest write of one register. Only the low three bits of `address` reach the part.
    pub fn store(&mut self, address: u8, data: u8) {
        let [low, high] = self.divisor.to_le_bytes();
        match address & 7 {
            DATA if self.divisor_access() => self.load_divisor([data, high]),
            IER if self.divisor_access() => self.load_divisor([low, data]),
            DATA => self.give(data),
            IER => self.enable(data),
            FCR => self.control_fifos(data),
            LCR => self.lcr = data,
            MCR => {
                let before = self.levels();
                self.mcr = data & MCR_FIELDS;
                self.levels_moved(before);
            }
            LSR | MSR => self.notes.status_writes += 1,
            _ => self.scr = data,
        }
    }

    /// One character time passes: the character in the shift register has left, and the next one
    /// takes its place. Returns what SOUT showed: a character, a space for the whole time during a
    /// break, and `None` where it only marked, as it does in loop-back. There the part receives the
    /// character itself.
    pub fn character_time(&mut self) -> Option<Frame> {
        self.spacing = self.spacing.saturating_sub(1);
        if self.fifos_on() && !self.receiver.is_empty() && self.quiet < TIMEOUT {
            self.quiet += 1;
        }
        let frame = self
            .leaving
            .take()
            .map(|character| Frame::new(character, self.lcr));
        if frame.is_some() {
            self.notes.without_a_divisor += u64::from(self.divisor == 0);
            self.next_character();
        }
        if self.mcr & LOOP != 0 {
            if let Some(frame) = frame {
                self.receive(frame);
            }
            return None;
        }
        if self.lcr & BREAK != 0 {
            return Some(Frame::space(self.lcr));
        }
        frame
    }

    /// A character arrives on SIN, in its sender's format. The part reads it in its own, and finds
    /// the errors itself. In loop-back SIN is disconnected, and nothing happens.
    ///
    /// After a break the receiver waits for the line to mark: more of the same break is not another
    /// one. A character time in which nothing arrives is one in which the line marks.
    pub fn arrive(&mut self, frame: Frame) {
        if self.mcr & LOOP != 0 {
            return;
        }
        let space = frame.received(self.lcr).1 & BI != 0;
        let more_of_it = space && self.spacing > 0;
        self.spacing = if space { 2 } else { 0 };
        if !more_of_it {
            self.receive(frame);
        }
    }

    /// The board drives the modem inputs: `active` has the bits of the active ones ([`CTS`],
    /// [`DSR`], [`RI`], [`DCD`]).
    pub fn drive(&mut self, active: u8) {
        let before = self.levels();
        self.inputs = active & (CTS | DSR | RI | DCD);
        self.levels_moved(before);
    }

    /// The modem outputs that are active ([`DTR`], [`RTS`], [`OUT1`], [`OUT2`]).
    #[must_use]
    pub fn outputs(&self) -> u8 {
        if self.mcr & LOOP != 0 {
            return 0;
        }
        let withheld = self.mcr & AUTOFLOW != 0 && self.rts_withheld;
        self.mcr & (DTR | OUT1 | OUT2 | if withheld { 0 } else { RTS })
    }

    /// The pin INTRPT: an enabled interrupt is pending.
    #[must_use]
    pub fn interrupt(&self) -> bool {
        self.pending().is_some()
    }

    /// The divisor of the input clock, which is 16 times the baud rate after it.
    #[must_use]
    pub fn divisor(&self) -> u16 {
        self.divisor
    }

    /// `cycles` of the input clock pass. Returns how many periods of the baud generator's output
    /// end in them: 16 are one bit time (§7.7.11).
    pub fn clock(&mut self, cycles: u64) -> u64 {
        let counted = u64::from(self.counted) + cycles;
        self.counted = (counted % self.period()) as u16;
        counted / self.period()
    }

    /// The cycles of the input clock until `periods` of the generator's output have ended, one or
    /// more, if nothing loads the divisor before.
    #[must_use]
    pub fn cycles_to(&self, periods: u64) -> u64 {
        periods * self.period() - u64::from(self.counted)
    }

    /// The format of a character, for [`Frame::new`] and [`Frame::received`]: LCR.
    #[must_use]
    pub fn format(&self) -> u8 {
        self.lcr
    }

    /// Whether a character that arrives now is kept: the receiver has a free place, and SIN is
    /// connected.
    #[must_use]
    pub fn has_a_place(&self) -> bool {
        self.mcr & LOOP == 0 && self.receiver.len() < self.places()
    }

    /// What the guest did that no register reports.
    #[must_use]
    pub fn notes(&self) -> Notes {
        self.notes
    }

    /// Either latch is loaded, and the baud counter begins anew "to prevent long counts" (§7.7.11).
    fn load_divisor(&mut self, latches: [u8; 2]) {
        self.divisor = u16::from_le_bytes(latches);
        self.counted = 0;
    }

    /// The input clock cycles in one period of the baud generator's output.
    fn period(&self) -> u64 {
        self.divisor.max(1).into()
    }

    fn divisor_access(&self) -> bool {
        self.lcr & DLAB != 0
    }

    fn fifos_on(&self) -> bool {
        self.fcr & FIFO_ENABLE != 0
    }

    /// The characters each side can hold: its FIFO, or its one register.
    fn places(&self) -> usize {
        if self.fifos_on() {
            FIFO_DEPTH
        } else {
            1
        }
    }

    /// The receiver FIFO's trigger level (Table 7-4).
    fn trigger(&self) -> usize {
        [1, 4, 8, 14][usize::from(self.fcr >> 6)]
    }

    /// A read of RBR.
    fn take(&mut self) -> u8 {
        let Some(oldest) = self.receiver.pop_front() else {
            self.notes.empty_reads += 1;
            return self.last_read;
        };
        self.last_read = oldest.character;
        self.quiet = 0;
        if let Some(next) = self.receiver.front_mut() {
            self.errors |= std::mem::take(&mut next.errors);
        }
        self.withhold_rts();
        self.last_read
    }

    /// A write to THR.
    fn give(&mut self, character: u8) {
        if self.transmitter.len() == self.places() {
            self.notes.lost_characters += 1;
            return;
        }
        self.transmitter.push_back(character);
        self.empty_pending = false;
        self.next_character();
    }

    /// The oldest character moves to the shift register, if that is idle and auto-CTS allows it.
    fn next_character(&mut self) {
        let held = self.mcr & AUTOFLOW != 0 && self.levels() & CTS == 0;
        if held || self.leaving.is_some() {
            return;
        }
        self.leaving = self.transmitter.pop_front();
        if self.leaving.is_some() && self.transmitter.is_empty() {
            self.transmitter_emptied();
        }
    }

    fn transmitter_emptied(&mut self) {
        self.empty_pending = self.ier & ETBEI != 0;
    }

    /// A character has been received in the shift register.
    fn receive(&mut self, frame: Frame) {
        let (character, errors) = frame.received(self.lcr);
        if self.quiet < TIMEOUT {
            self.quiet = 0;
        }
        if self.receiver.len() == self.places() {
            self.errors |= OE;
            if self.fifos_on() {
                return;
            }
            self.receiver.clear();
        }
        let mut arrived = Received { character, errors };
        if self.receiver.is_empty() {
            self.errors |= std::mem::take(&mut arrived.errors);
        }
        self.receiver.push_back(arrived);
        self.withhold_rts();
    }

    /// Auto-RTS (§7.2): inactive from the trigger level until the FIFO is empty, or, at level 14,
    /// while the FIFO is full. A character arrives whole here, so the sixteenth has no beginning.
    fn withhold_rts(&mut self) {
        let waiting = self.receiver.len();
        let (stop, resume) = match self.trigger() {
            14 => (FIFO_DEPTH, FIFO_DEPTH - 1),
            level => (level, 0),
        };
        if !self.fifos_on() || waiting <= resume {
            self.rts_withheld = false;
        } else if waiting >= stop {
            self.rts_withheld = true;
        }
    }

    /// A write to IER. Enabling the transmitter interrupt while the transmitter is empty raises it.
    fn enable(&mut self, data: u8) {
        let enabled = data & (ERBI | ETBEI | ELSI | EDSSI);
        if enabled & ETBEI == 0 {
            self.empty_pending = false;
        } else if self.ier & ETBEI == 0 {
            self.empty_pending = self.transmitter.is_empty();
        }
        self.ier = enabled;
    }

    /// A write to FCR. A change of bit 0 clears both FIFOs; the other bits count only with bit 0 set.
    fn control_fifos(&mut self, data: u8) {
        let on = data & FIFO_ENABLE != 0;
        let changed = on != self.fifos_on();
        if on {
            self.fcr = data & FCR_KEPT;
            self.notes.reserved_bits += u64::from(data & FCR_RESERVED != 0);
        } else {
            self.fcr &= !FIFO_ENABLE;
        }
        if changed || (on && data & CLEAR_RECEIVER != 0) {
            self.receiver.clear();
            self.quiet = 0;
        }
        if (changed || (on && data & CLEAR_TRANSMITTER != 0)) && !self.transmitter.is_empty() {
            self.transmitter.clear();
            self.transmitter_emptied();
        }
        self.withhold_rts();
    }

    fn line_status(&self) -> u8 {
        let when = |holds: bool, bit: u8| if holds { bit } else { 0 };
        let empty = self.transmitter.is_empty();
        let marked = self.errors & CHARACTER_ERRORS != 0
            || self.receiver.iter().any(|waiting| waiting.errors != 0);
        self.errors
            | when(!self.receiver.is_empty(), DR)
            | when(empty, THRE)
            | when(empty && self.leaving.is_none(), TEMT)
            | when(self.fifos_on() && marked, FIFO_ERROR)
    }

    /// MSR bits 4 to 7: the modem inputs, or in loop-back the outputs RTS, DTR, OUT1 and OUT2.
    fn levels(&self) -> u8 {
        if self.mcr & LOOP == 0 {
            return self.inputs;
        }
        let output = |bit: u8, input: u8| if self.mcr & bit != 0 { input } else { 0 };
        output(RTS, CTS) | output(DTR, DSR) | output(OUT1, RI) | output(OUT2, DCD)
    }

    /// The levels were `before` and may have moved: note the changes, and let auto-CTS look again.
    fn levels_moved(&mut self, before: u8) {
        let now = self.levels();
        let moved = ((before ^ now) & (CTS | DSR | DCD)) | (before & !now & RI);
        self.changes |= moved >> 4;
        if self.mcr & AUTOFLOW != 0 {
            self.changes &= !CTS_CHANGED;
        }
        self.next_character();
    }

    /// The enabled interrupt of the highest priority whose condition holds, as IIR names it.
    fn pending(&self) -> Option<u8> {
        let waiting = self.receiver.len();
        let level = if self.fifos_on() { self.trigger() } else { 1 };
        [
            (ELSI, self.errors != 0, LINE_STATUS),
            (ERBI, waiting >= level, RECEIVED),
            (ERBI, self.quiet == TIMEOUT, TIMED_OUT),
            (ETBEI, self.empty_pending, EMPTY),
            (EDSSI, self.changes != 0, MODEM_STATUS),
        ]
        .into_iter()
        .find_map(|(enable, holds, name)| (holds && self.ier & enable != 0).then_some(name))
    }

    /// A read of IIR, which clears the transmitter interrupt if that is what it reports.
    fn identify(&mut self) -> u8 {
        let name = self.pending();
        if name == Some(EMPTY) {
            self.empty_pending = false;
        }
        name.unwrap_or(NONE) | if self.fifos_on() { FIFOS_ON } else { 0 }
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
