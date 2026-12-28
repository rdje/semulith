//! The `TL16C550C` serial port (data sheet SLLS177I), unit `tl16c550c-lab-v0`: the part that boards
//! and drivers call a 16550.
//!
//! Twelve registers behind eight byte addresses, two FIFOs of 16 places and one shift register each
//! way, which is all that a register read can show (the dossier's hidden-state census). The model
//! has no clock of its own: whoever composes it hands over the cycles of the input clock
//! ([`Tl16c550c::clock`]), and the part does the rest. It sends and receives bit by bit, and counts
//! the time-out and the transmitter interrupt's delay from the event that began them. The pins are
//! levels: SOUT ([`Tl16c550c::line_out`]), SIN ([`Tl16c550c::line_in`]) and the modem's
//! ([`Tl16c550c::outputs`], [`Tl16c550c::drive`]). RCLK is joined to BAUDOUT, so both directions
//! have one speed. [`Tl16c550c::next_change`] says how long nothing will happen by itself.
//!
//! The data sheet leaves 14 points open. A board that composes the part answers each in its
//! `board.sexp`; until one does, the model does this, and [`Notes`] counts what a guest cannot see:
//!
//! - `BUS`: only the three address lines of the part count. The board maps registers and widths.
//! - `RESET-KEEPS`: SCR, the divisor and RBR hold 0 when power is applied.
//! - `FCR-RESERVED`, `LSR-WRITE`, `MSR-WRITE`: the write does nothing, and is noted.
//! - `FCR-ERRORS`: a cleared receiver FIFO leaves the errors that LSR already shows.
//! - `RBR-EMPTY`: a read with no character waiting returns the last one again, and is noted.
//! - `RBR-UPPER`: the bits above a short character read 0.
//! - `THR-FULL`: a character written with no place free is lost, and is noted.
//! - `TIMEOUT-ENABLE`: IER bit 0 enables it, as it does the received data interrupt.
//! - `TIMEOUT-TIE`: IIR names the received data interrupt first. The time-out is there for the
//!   characters that do not reach the trigger level.
//! - `AUTOFLOW-NO-FIFO`: auto-CTS works without the FIFOs; auto-RTS does not, having no level.
//! - `INPUTS`: the modem inputs rest inactive until the board drives them.
//! - `DIVISOR-ZERO`: characters move all the same, as with a divisor of 1, and each is noted.
mod frame;
mod shift;
pub use frame::Frame;
use shift::{character_periods, BIT, HALF_BIT};
pub use shift::{Ear, Leaving};

use crate::carry::{Carrier, Carry, Damaged};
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
pub const DLAB: u8 = 1 << 7;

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

/// Periods from a write to THR to the start bit, with nothing leaving. The sheet has 8 to 24 (§5.11,
/// td15).
const START: u16 = BIT;
/// Periods from the start bit to the transmitter interrupt. The sheet has 8 to 10 (§5.11, td16).
const START_TO_INTERRUPT: u16 = HALF_BIT;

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

carried!(Notes {
    lost_characters,
    empty_reads,
    status_writes,
    reserved_bits,
    without_a_divisor
});

/// A received character, and those of its errors that LSR does not show yet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Received {
    character: u8,
    errors: u8,
}

carried!(Received { character, errors });

/// What the transmitter's shift register does. Times are in periods of BAUDOUT.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Sending {
    #[default]
    Nothing,
    /// The start bit of the next character comes after this time.
    Soon(u16),
    /// A character is leaving. In the middle of its last stop bit `another` has been decided:
    /// whether the next one follows it directly.
    Character { leaving: Leaving, another: bool },
}

impl Carry for Sending {
    fn carry(&mut self, by: &mut Carrier<'_>) -> Result<(), Damaged> {
        let (mut what, mut soon, mut character, mut next) = match *self {
            Self::Nothing => (0u8, 0, Leaving::default(), false),
            Self::Soon(periods) => (1, periods, Leaving::default(), false),
            Self::Character { leaving, another } => (2, 0, leaving, another),
        };
        what.carry(by)?;
        soon.carry(by)?;
        character.carry(by)?;
        next.carry(by)?;
        *self = match what {
            0 => Self::Nothing,
            1 => Self::Soon(soon),
            2 => Self::Character {
                leaving: character,
                another: next,
            },
            _ => return Err(Damaged("what the transmitter does")),
        };
        Ok(())
    }
}

/// One serial port: the registers a guest reaches, and the pins a board connects.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tl16c550c {
    receiver: VecDeque<Received>,
    transmitter: VecDeque<u8>,
    sending: Sending,
    /// The receiver's shift register.
    ear: Ear,
    /// SIN is at the spacing level.
    spaces: bool,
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
    /// The periods until it does, once the transmitter is empty.
    empty_in: Option<u16>,
    /// Two characters have been in the transmitter FIFO at once since it was last empty.
    two_at_once: bool,
    /// FCR bit 0 has changed, and no transmitter interrupt has come since.
    fifos_changed: bool,
    /// The periods since the last arrival or read, while a character waits and none has timed out.
    quiet: u16,
    /// The time-out has come, and RBR has not been read since.
    timed_out: bool,
    /// Auto-RTS holds RTS inactive.
    rts_withheld: bool,
    notes: Notes,
}

carried!(Tl16c550c {
    receiver,
    transmitter,
    sending,
    ear,
    spaces,
    last_read,
    ier,
    fcr,
    lcr,
    mcr,
    scr,
    divisor,
    counted,
    errors,
    changes,
    inputs,
    empty_pending,
    empty_in,
    two_at_once,
    fifos_changed,
    quiet,
    timed_out,
    rts_withheld,
    notes
});

impl Tl16c550c {
    /// The part after power is applied and a master reset.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A master reset (Table 7-2). SCR, the divisor with its counter and RBR keep what they hold,
    /// read or not, and so do the inputs, which are the board's.
    pub fn master_reset(&mut self) {
        *self = Self {
            last_read: self
                .receiver
                .front()
                .map_or(self.last_read, |oldest| oldest.character),
            spaces: self.spaces,
            scr: self.scr,
            divisor: self.divisor,
            counted: self.counted,
            inputs: self.inputs,
            notes: self.notes,
            ..Self::default()
        };
        self.listen();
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
        self.wake();
        self.listen();
    }

    /// The level of SOUT: `true` marks. In loop-back it only marks, and in a break it only spaces.
    #[must_use]
    pub fn line_out(&self) -> bool {
        self.mcr & LOOP != 0 || (self.lcr & BREAK == 0 && self.shifted_out())
    }

    /// The board gives SIN a level: `true` marks. In loop-back SIN is disconnected.
    pub fn line_in(&mut self, marks: bool) {
        self.spaces = !marks;
        self.listen();
    }

    /// The board drives the modem inputs: `active` has the bits of the active ones ([`CTS`],
    /// [`DSR`], [`RI`], [`DCD`]).
    pub fn drive(&mut self, active: u8) {
        let before = self.levels();
        self.inputs = active & (CTS | DSR | RI | DCD);
        self.levels_moved(before);
        self.wake();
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

    /// `cycles` of the input clock pass, with the inputs as they are. Returns how many periods of the
    /// baud generator's output end in them: 16 are one bit time (§7.7.11).
    pub fn clock(&mut self, cycles: u64) -> u64 {
        let counted = u64::from(self.counted) + cycles;
        self.counted = (counted % self.period()) as u16;
        let periods = counted / self.period();
        let mut left = periods;
        while let Some(next) = self.next_change().filter(|_| left > 0) {
            let step = left.min(next.into());
            self.pass(step as u16);
            left -= step;
        }
        periods
    }

    /// The cycles of the input clock until `periods` of the generator's output have ended, one or
    /// more, if nothing loads the divisor before.
    #[must_use]
    pub fn cycles_to(&self, periods: u64) -> u64 {
        periods * self.period() - u64::from(self.counted)
    }

    /// The periods of the generator's output until the part changes something by itself: a level, a
    /// register or an interrupt. `None` if only the guest or an input can.
    #[must_use]
    pub fn next_change(&self) -> Option<u16> {
        let sending = match self.sending {
            Sending::Nothing => None,
            Sending::Soon(left) => Some(left),
            Sending::Character { leaving, .. } => Some(leaving.next()),
        };
        let quiet = self
            .counts_quiet()
            .then(|| (self.timeout() - self.quiet.min(self.timeout())).max(1));
        [sending, self.ear.next(), quiet, self.empty_in]
            .into_iter()
            .flatten()
            .min()
    }

    /// The format of a character, for [`Frame::new`] and [`Ear::hear`]: LCR.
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

    /// Whether characters wait or leave, and CTS does not hold them.
    #[must_use]
    pub fn sends(&self) -> bool {
        self.sending != Sending::Nothing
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
        self.timed_out = false;
        if let Some(next) = self.receiver.front_mut() {
            self.errors |= std::mem::take(&mut next.errors);
        }
        self.withhold_rts();
        self.wake();
        self.last_read
    }

    /// A write to THR.
    fn give(&mut self, character: u8) {
        if self.transmitter.len() == self.places() {
            self.notes.lost_characters += 1;
            return;
        }
        self.transmitter.push_back(character);
        self.two_at_once |= self.transmitter.len() > 1;
        self.empty_pending = false;
        self.empty_in = None;
    }

    /// `periods` pass, no more than [`Tl16c550c::next_change`].
    fn pass(&mut self, periods: u16) {
        if self.counts_quiet() {
            self.quiet += periods;
            self.timed_out = self.quiet >= self.timeout();
        }
        let arrived = self.ear.pass(periods);
        if let Some((character, errors)) = arrived {
            self.receive(character, errors);
        }
        self.withhold_rts();
        if let Some(left) = self.empty_in {
            self.empty_in = Some(left - periods).filter(|left| *left > 0);
            if self.empty_in.is_none() {
                self.report_empty();
            }
        }
        self.send(periods);
        self.wake();
        self.listen();
    }

    /// The transmitter's shift register goes on.
    fn send(&mut self, periods: u16) {
        let may_send = self.may_send();
        match &mut self.sending {
            Sending::Nothing => {}
            Sending::Soon(left) => {
                *left -= periods;
                if *left == 0 {
                    self.begin(may_send);
                }
            }
            Sending::Character { leaving, another } => {
                leaving.pass(periods);
                match leaving.left() {
                    HALF_BIT => *another = may_send,
                    0 => {
                        let another = *another;
                        self.begin(another);
                    }
                    _ => {}
                }
            }
        }
    }

    /// The shift register is free. With `another` the oldest character moves to it, if it is still
    /// there, and its start bit begins.
    fn begin(&mut self, another: bool) {
        self.sending = Sending::Nothing;
        if !another {
            return;
        }
        let Some(character) = self.transmitter.pop_front() else {
            return;
        };
        self.notes.without_a_divisor += u64::from(self.divisor == 0);
        self.sending = Sending::Character {
            leaving: Leaving::new(Frame::new(character, self.lcr)),
            another: false,
        };
        if self.transmitter.is_empty() {
            self.transmitter_emptied();
        }
    }

    /// A character waits, and auto-CTS allows it to go (§7.3).
    fn may_send(&self) -> bool {
        let held = self.mcr & AUTOFLOW != 0 && !self.clear_to_send();
        !self.transmitter.is_empty() && !held
    }

    /// With nothing leaving, a character that may go will begin soon.
    fn wake(&mut self) {
        if self.sending == Sending::Nothing && self.may_send() {
            self.sending = Sending::Soon(START);
        }
    }

    /// CTS as the transmitter sees it. In loop-back that is the output RTS, with what auto-RTS does
    /// to it: "the four modem control outputs are internally connected to the four inputs" (§7.7.9).
    fn clear_to_send(&self) -> bool {
        if self.mcr & LOOP != 0 {
            return self.mcr & RTS != 0 && !self.rts_withheld;
        }
        self.inputs & CTS != 0
    }

    /// The level that leaves the transmitter's shift register, whatever SOUT shows.
    fn shifted_out(&self) -> bool {
        !matches!(self.sending, Sending::Character { leaving, .. } if !leaving.marks())
    }

    /// The receiver hears SIN, or in loop-back the transmitter's shift register.
    fn listen(&mut self) {
        let marks = if self.mcr & LOOP != 0 {
            self.shifted_out()
        } else {
            !self.spaces
        };
        self.ear.hear(marks, self.lcr);
    }

    /// The transmitter is empty, by a start bit or by a clear. The interrupt follows. In the FIFO mode
    /// it waits until the last stop bit of the one character that was there (§7.7.3, transmit item 2).
    fn transmitter_emptied(&mut self) {
        let alone = self.fifos_on() && !self.two_at_once && !self.fifos_changed;
        self.two_at_once = false;
        let delay = if alone {
            let last_stop_bit = match character_periods(self.lcr) % BIT {
                0 => BIT,
                half => half,
            };
            character_periods(self.lcr) - last_stop_bit
        } else {
            0
        };
        self.empty_in = Some(START_TO_INTERRUPT + delay);
    }

    /// The transmitter interrupt becomes pending, if it is enabled.
    fn report_empty(&mut self) {
        self.empty_pending = self.ier & ETBEI != 0;
        self.fifos_changed &= !self.empty_pending;
    }

    /// The quiet time is counted: a character waits in the FIFO, and has not timed out.
    fn counts_quiet(&self) -> bool {
        self.fifos_on() && !self.receiver.is_empty() && !self.timed_out
    }

    /// The periods that make a time-out: "more than four continuous character times" (§7.7.3). The
    /// first one ends less than a whole period after the event, so there is one more.
    fn timeout(&self) -> u16 {
        4 * character_periods(self.lcr) + 1
    }

    /// A character has been received in the shift register.
    fn receive(&mut self, character: u8, errors: u8) {
        self.quiet = 0;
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
    }

    /// Auto-RTS (§7.2): inactive from the trigger level until the FIFO is empty. At level 14 it is
    /// inactive from the first data bit of the sixteenth character until a place is free and no
    /// character is arriving, or two places are (§7.5, Figure 7-4).
    fn withhold_rts(&mut self) {
        let waiting = self.receiver.len();
        let last_place = waiting == FIFO_DEPTH - 1;
        let (stop, resume) = match self.trigger() {
            14 => (
                waiting == FIFO_DEPTH || (last_place && self.ear.has_a_data_bit()),
                waiting < FIFO_DEPTH - 1 || (last_place && !self.ear.hears()),
            ),
            level => (waiting >= level, waiting == 0),
        };
        if !self.fifos_on() || resume {
            self.rts_withheld = false;
        } else if stop {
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
            if self.empty_pending {
                self.empty_in = None;
                self.fifos_changed = false;
            }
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
        self.fifos_changed |= changed;
        if changed || (on && data & CLEAR_RECEIVER != 0) {
            self.receiver.clear();
            self.quiet = 0;
            self.timed_out = false;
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
            | when(
                empty && !matches!(self.sending, Sending::Character { .. }),
                TEMT,
            )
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

    /// The levels were `before` and may have moved: note the changes.
    fn levels_moved(&mut self, before: u8) {
        let now = self.levels();
        let moved = ((before ^ now) & (CTS | DSR | DCD)) | (before & !now & RI);
        self.changes |= moved >> 4;
        if self.mcr & AUTOFLOW != 0 {
            self.changes &= !CTS_CHANGED;
        }
    }

    /// The enabled interrupt of the highest priority whose condition holds, as IIR names it.
    fn pending(&self) -> Option<u8> {
        let waiting = self.receiver.len();
        let level = if self.fifos_on() { self.trigger() } else { 1 };
        [
            (ELSI, self.errors != 0, LINE_STATUS),
            (ERBI, waiting >= level, RECEIVED),
            (ERBI, self.timed_out, TIMED_OUT),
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
