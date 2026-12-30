//! The serial ports of the RP2040 (data sheet, §4.2), unit `rp2040-uart-lab-v0`: Arm's PrimeCell UART (PL011),
//! revision r1p5.
//!
//! The model works on levels. [`Uart::tx`] is the level that it gives its transmit pin, and [`Uart::set_rx`] tells
//! it that of its receive pin. [`Uart::advance`] lets cycles of its clock pass, `clk_peri`. From them a divider
//! makes a stream of pulses, 16 in each bit, and everything on the wires happens with one of them.
//!
//! The data sheet and Arm's manual leave these points open. A board that composes the block answers each in its
//! `board.sexp`; until one does, the model does this:
//!
//! - `ALIAS-READ`, `ACCESS-OTHER`, `RESERVED`: as [`crate::rp2040_bus`] says. [`Uart::off_map`] counts.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `BAUD-PATTERN`: the pulse `n` comes with the first cycle that is not earlier than `n` times the divisor.
//! - `BAUD-RANGE`: with a divisor below 1 there are no pulses. One above 65,535 counts as it is.
//! - `BAUD-BOTH`: a new divisor waits until no character is on its way in either direction.
//! - `CHANGE`: a character that is on its way keeps its format.
//! - `SEND-START`: a character begins with the next pulse.
//! - `FULL`: a character without room is lost. [`Uart::lost`] counts.
//! - `FLUSH-OTHER`: the receive queue is emptied too, and no interrupt changes.
//! - `BREAK-QUEUE`: while a break is sent the transmit queue waits.
//! - `RECEIVE-TIME`: a bit is judged with the ninth pulse after its beginning was seen, and with that of the first stop
//!   bit the character is there.
//! - `RECEIVE-AFTER`: after a stop bit of 0, and if it is 0 when the receiver is turned on, the line has to be 1
//!   before a character begins.
//! - `BREAK-OTHER`: a break has a framing error as well, and a parity error if its parity bit is wrong.
//! - `RECEIVE-EMPTY`: a read of an empty queue gives 0.
//! - `RECEIVE-AGAIN`: a character sets the receive interrupt only if it is the one that reaches the level.
//! - `LOST-ERRORS`: the errors of a character that is lost are lost with it.
//! - `OVERRUN-CLEAR`: a write to `UARTRSR` leaves what the next character is to tell of a loss.
//! - `LEVEL-RESERVED`: the three codes without a meaning are 7/8. `LEVEL-CHANGE`: a change of a level alone sets
//!   and clears nothing.
//! - `SINGLE-INTERRUPT`: a character that goes past the holding register sets the transmit interrupt.
//! - `TIMEOUT-AGAIN`: only a received character begins a new period.
//! - `TIMEOUT-LATE`: the period passes too while the interrupt is masked.
//! - `CLEAR-READ`: `UARTICR` reads 0.
//! - `WRITE-PLACE`: the data is taken as it is.
//! - `MODEM`, `IRDA`: these bits hold what is written, and do nothing.
//! - `RTS-SINGLE`: without queues the port is ready while its holding register is empty.
//! - `LOOPBACK-PIN`: the pin shows what is sent.
//! - `DMA-LEVEL`: a burst is asked for at the level itself.
use crate::rp2040_bus::{Block, Change};
use std::collections::VecDeque;

/// Offset of the data: a write sends a character, and a read takes one that was received.
pub const UARTDR: u64 = 0x00;
/// Of the errors of the character that was read last. A write clears them.
pub const UARTRSR: u64 = 0x04;
/// Of the flags.
pub const UARTFR: u64 = 0x18;
/// Of a divider for infrared light, which the chip does not have.
pub const UARTILPR: u64 = 0x20;
/// Of the whole part of the divisor.
pub const UARTIBRD: u64 = 0x24;
/// Of its 64ths.
pub const UARTFBRD: u64 = 0x28;
/// Of the format of a character.
pub const UARTLCR_H: u64 = 0x2C;
/// Of the controls.
pub const UARTCR: u64 = 0x30;
/// Of the levels at which the queues interrupt.
pub const UARTIFLS: u64 = 0x34;
/// Of the causes that interrupt.
pub const UARTIMSC: u64 = 0x38;
/// Of the causes that there are.
pub const UARTRIS: u64 = 0x3C;
/// Of those that are both.
pub const UARTMIS: u64 = 0x40;
/// Of what clears a cause.
pub const UARTICR: u64 = 0x44;
/// Of the requests to the DMA controller.
pub const UARTDMACR: u64 = 0x48;
/// Of the first of eight registers that say what the block is.
pub const UARTPERIPHID0: u64 = 0xFE0;
const UARTPCELLID3: u64 = 0xFFC;
const IDENTITY: [u32; 8] = [0x11, 0x10, 0x34, 0x00, 0x0D, 0xF0, 0x05, 0xB1];

// The errors, at their places in UARTRSR. UARTDR and the interrupts have them in the same order.
const FE: u32 = 1;
const PE: u32 = 1 << 1;
const BE: u32 = 1 << 2;
const OE: u32 = 1 << 3;
const ERRORS_IN_DR: u32 = 8;
const ERRORS_IN_RIS: u32 = 7;

// The interrupts, but for those of the errors.
const CTSM: u32 = 1 << 1;
const RX: u32 = 1 << 4;
const TX: u32 = 1 << 5;
const RT: u32 = 1 << 6;
const CAUSES: u32 = 0x7FF;

const TXFE: u32 = 1 << 7;
const RXFF: u32 = 1 << 6;
const TXFF: u32 = 1 << 5;
const RXFE: u32 = 1 << 4;
const BUSY: u32 = 1 << 3;
const CTS: u32 = 1;

const SPS: u32 = 1 << 7;
const WLEN: u32 = 5;
const FEN: u32 = 1 << 4;
const STP2: u32 = 1 << 3;
const EPS: u32 = 1 << 2;
const PEN: u32 = 1 << 1;
const BRK: u32 = 1;

const CTSEN: u32 = 1 << 15;
const RTSEN: u32 = 1 << 14;
const RTS: u32 = 1 << 11;
const RXE: u32 = 1 << 9;
const TXE: u32 = 1 << 8;
const LBE: u32 = 1 << 7;
const UARTEN: u32 = 1;
const CONTROLS: u32 = 0xFF87;

const DMAONERR: u32 = 1 << 2;
const TXDMAE: u32 = 1 << 1;
const RXDMAE: u32 = 1;

/// Room in each queue.
const DEPTH: usize = 32;
/// The levels of the queues, in eighths of them.
const EIGHTHS: [usize; 5] = [1, 2, 4, 6, 7];
/// Pulses in a bit.
const BIT: u32 = 16;
/// The pulse in the middle of one, and its neighbours, after that with which the line was seen low.
const MIDDLE: u32 = 8;
const MIDDLE_BEFORE: u32 = MIDDLE - 1;
const MIDDLE_AFTER: u32 = MIDDLE + 1;
/// Without another character for so many pulses the receiver interrupts: 32 bits.
const SILENCE: u32 = 32 * BIT;
/// A divisor of 1, in 64ths.
const ONE: u64 = 64;

/// How a character looks on the wire.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Format {
    /// Data bits.
    width: u32,
    has_parity: bool,
    is_even: bool,
    is_stick: bool,
    stops: u32,
}

impl Format {
    const fn of(line: u32) -> Self {
        Self {
            width: 5 + (line >> WLEN & 3),
            has_parity: line & PEN != 0,
            is_even: line & EPS != 0,
            is_stick: line & SPS != 0,
            stops: if line & STP2 != 0 { 2 } else { 1 },
        }
    }

    /// The parity bit that belongs to `data`.
    const fn parity(self, data: u32) -> bool {
        if self.is_stick {
            !self.is_even
        } else {
            (data.count_ones() % 2 == 1) == self.is_even
        }
    }

    /// The bits of a character in their order, the first one lowest, and how many there are.
    fn bits(self, data: u32) -> (u32, u32) {
        let data = data & ((1 << self.width) - 1);
        let parity = u32::from(self.has_parity);
        let behind = u32::MAX << parity | u32::from(self.has_parity && self.parity(data));
        let count = 1 + self.width + parity + self.stops;
        (data << 1 | behind << (1 + self.width), count)
    }
}

/// A character on its way out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Sending {
    bits: u32,
    count: u32,
    /// The pulses since it began, that of the beginning too. 0 while it waits.
    pulses: u32,
}

/// A character on its way in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Hearing {
    format: Format,
    /// The pulses since the line was seen low.
    pulses: u32,
    /// How many of the samples of this bit were high.
    votes: u32,
    bits: u32,
}

/// What the port asks the DMA controller for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Requests {
    /// To take one character.
    pub receive: bool,
    /// To take as many as the level of the receive queue has.
    pub receive_burst: bool,
    /// To give one character.
    pub transmit: bool,
    /// To give as many as have room above the level of the transmit queue.
    pub transmit_burst: bool,
}

/// A serial port.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Uart {
    whole: u32,
    part: u32,
    line: u32,
    control: u32,
    levels: u32,
    enabled: u32,
    raised: u32,
    dma: u32,
    infrared: u32,
    errors: u32,
    /// The divisor that counts, in 64ths, and how much of it has passed.
    divisor: u64,
    phase: u64,
    /// The one that will count when no character is on its way.
    next: Option<u64>,
    given: VecDeque<u8>,
    sending: Option<Sending>,
    /// What was received, with the errors behind the data as in `UARTDR`.
    taken: VecDeque<u32>,
    hearing: Option<Hearing>,
    /// The next character that has room is to tell that others were lost.
    has_overrun: bool,
    needs_a_mark: bool,
    /// The pulses since the last character came.
    silence: u32,
    /// The levels of the two input pins.
    rx: bool,
    cts: bool,
    /// The level of the input for flow control that the port has seen last.
    saw_cts: bool,
    lost: u64,
    off_map: u64,
}

impl Default for Uart {
    fn default() -> Self {
        Self::new()
    }
}

impl Uart {
    /// The port after a reset, with both input pins high.
    #[must_use]
    pub fn new() -> Self {
        Self {
            whole: 0,
            part: 0,
            line: 0,
            control: TXE | RXE,
            levels: 0x12,
            enabled: 0,
            raised: 0,
            dma: 0,
            infrared: 0,
            errors: 0,
            divisor: 0,
            phase: 0,
            next: None,
            given: VecDeque::new(),
            sending: None,
            taken: VecDeque::new(),
            hearing: None,
            has_overrun: false,
            needs_a_mark: false,
            silence: 0,
            rx: true,
            cts: true,
            saw_cts: true,
            lost: 0,
            off_map: 0,
        }
    }

    /// A reset of the block. The levels at its pins stay.
    pub fn reset(&mut self) {
        *self = Self {
            rx: self.rx,
            cts: self.cts,
            saw_cts: self.cts,
            lost: self.lost,
            off_map: self.off_map,
            ..Self::new()
        };
    }

    /// Let `cycles` cycles of `clk_peri` pass.
    pub fn advance(&mut self, cycles: u64) {
        self.phase += ONE * cycles;
        while self.divisor >= ONE && self.phase >= self.divisor {
            if self.is_quiet() {
                self.phase %= self.divisor;
                return;
            }
            self.phase -= self.divisor;
            self.pulse();
        }
    }

    /// The level of the pin `UARTRXD`.
    pub fn set_rx(&mut self, level: bool) {
        self.rx = level;
    }

    /// The level of the pin `nUARTCTS`: low if the other side can take a character.
    pub fn set_cts(&mut self, level: bool) {
        self.cts = level;
        self.look_at_cts();
    }

    /// The level that the port gives `UARTTXD`.
    #[must_use]
    pub fn tx(&self) -> bool {
        match self.sending {
            Some(sending) if sending.pulses > 0 => {
                sending.bits >> ((sending.pulses - 1) / BIT) & 1 != 0
            }
            _ => self.line & BRK == 0,
        }
    }

    /// The level that the port gives `nUARTRTS`: low if it can take a character.
    #[must_use]
    pub fn rts(&self) -> bool {
        if self.control & RTSEN != 0 {
            self.taken.len() >= self.receive_level()
        } else {
            self.control & RTS == 0
        }
    }

    /// Whether it takes the characters that come.
    #[must_use]
    pub const fn listens(&self) -> bool {
        self.may_hear()
    }

    /// Whether a character leaves, or will.
    #[must_use]
    pub fn is_sending(&self) -> bool {
        self.sending.is_some() || self.may_send() && !self.given.is_empty()
    }

    /// Whether a character that has come stays there, and the port has not said so yet.
    #[must_use]
    pub fn will_remind(&self) -> bool {
        !self.taken.is_empty() && self.silence < SILENCE
    }

    /// Whether the port requests its interrupt.
    #[must_use]
    pub const fn is_requested(&self) -> bool {
        self.raised & self.enabled != 0
    }

    /// What it asks the DMA controller for.
    #[must_use]
    pub fn requests(&self) -> Requests {
        let is_held = self.dma & DMAONERR != 0
            && self.raised & self.enabled & (FE | PE | BE | OE) << ERRORS_IN_RIS != 0;
        let is_on = self.control & UARTEN != 0;
        let receives = is_on && self.dma & RXDMAE != 0 && !is_held;
        let transmits = is_on && self.dma & TXDMAE != 0;
        let has_queues = self.line & FEN != 0;
        Requests {
            receive: receives && !self.taken.is_empty(),
            receive_burst: receives && has_queues && self.taken.len() >= self.receive_level(),
            transmit: transmits && self.given.len() < self.depth(),
            transmit_burst: transmits && has_queues && self.given.len() <= self.transmit_level(),
        }
    }

    /// How many characters were written without room for them. A guest cannot see it.
    #[must_use]
    pub const fn lost(&self) -> u64 {
        self.lost
    }

    /// How many accesses have reached no register. A guest cannot see it.
    #[must_use]
    pub const fn off_map(&self) -> u64 {
        self.off_map
    }

    const fn depth(&self) -> usize {
        if self.line & FEN != 0 {
            DEPTH
        } else {
            1
        }
    }

    fn level(&self, code: u32) -> usize {
        let last = EIGHTHS.len() - 1;
        EIGHTHS[(code as usize & 7).min(last)] * DEPTH / 8
    }

    /// The receive interrupt comes when so many characters wait.
    fn receive_level(&self) -> usize {
        match self.depth() {
            1 => 1,
            _ => self.level(self.levels >> 3),
        }
    }

    /// The transmit interrupt comes when no more than these are left.
    fn transmit_level(&self) -> usize {
        match self.depth() {
            1 => 0,
            _ => self.level(self.levels),
        }
    }

    /// The level that the port sees at `nUARTCTS`.
    fn hears_cts(&self) -> bool {
        if self.control & LBE != 0 {
            self.rts()
        } else {
            self.cts
        }
    }

    fn look_at_cts(&mut self) {
        let level = self.hears_cts();
        if level != self.saw_cts {
            self.saw_cts = level;
            self.raised |= CTSM;
        }
    }

    fn hears(&self) -> bool {
        if self.control & LBE != 0 {
            self.tx()
        } else {
            self.rx
        }
    }

    /// Whether another character can begin.
    fn may_send(&self) -> bool {
        self.control & (UARTEN | TXE) == UARTEN | TXE
            && self.line & BRK == 0
            && (self.control & CTSEN == 0 || !self.hears_cts())
    }

    const fn may_hear(&self) -> bool {
        self.control & (UARTEN | RXE) == UARTEN | RXE
    }

    /// Whether no character is on its way, in or out.
    fn is_between(&self) -> bool {
        self.hearing.is_none() && self.sending.is_none_or(|sending| sending.pulses == 0)
    }

    /// A new divisor counts as soon as it can.
    fn settle(&mut self) {
        if self.is_between() {
            if let Some(divisor) = self.next.take() {
                self.divisor = divisor;
                self.phase -= self.phase % ONE;
            }
        }
    }

    /// Whether a pulse would change nothing.
    fn is_quiet(&self) -> bool {
        let sends = (self.sending.is_some() || !self.given.is_empty()) && self.may_send();
        let level = self.hears();
        let hears = if self.needs_a_mark {
            level
        } else {
            !level && self.may_hear()
        };
        let waits = !self.taken.is_empty() && self.silence < SILENCE;
        self.is_between() && !sends && !hears && !waits
    }

    /// One of the 16 pulses of a bit.
    fn pulse(&mut self) {
        self.send();
        self.silence = (self.silence + 1).min(SILENCE + 1);
        if self.silence == SILENCE && !self.taken.is_empty() {
            self.raised |= RT;
        }
        self.hear();
        self.look_at_cts();
    }

    fn send(&mut self) {
        if let Some(mut sending) = self.sending {
            if sending.pulses > 0 || self.may_send() {
                sending.pulses += 1;
            }
            if sending.pulses <= sending.count * BIT {
                self.sending = Some(sending);
                return;
            }
            self.sending = None;
            self.settle();
        }
        if self.may_send() {
            if let Some(data) = self.given.pop_front() {
                self.begin(data, 1);
                if self.given.len() == self.transmit_level() {
                    self.raised |= TX;
                }
            }
        }
    }

    /// Put `data` in the shift register.
    fn begin(&mut self, data: u8, pulses: u32) {
        let (bits, count) = Format::of(self.line).bits(data.into());
        self.sending = Some(Sending {
            bits,
            count,
            pulses,
        });
    }

    fn hear(&mut self) {
        let level = self.hears();
        if let Some(mut hearing) = self.hearing {
            hearing.pulses += 1;
            match hearing.pulses % BIT {
                MIDDLE_BEFORE | MIDDLE => hearing.votes += u32::from(level),
                MIDDLE_AFTER => {
                    let bit = hearing.votes + u32::from(level) >= 2;
                    hearing.votes = 0;
                    return self.judge(hearing, bit);
                }
                _ => {}
            }
            self.hearing = Some(hearing);
        } else if self.needs_a_mark {
            self.needs_a_mark = !level;
        } else if !level && self.may_hear() {
            self.hearing = Some(Hearing {
                format: Format::of(self.line),
                pulses: 0,
                votes: 0,
                bits: 0,
            });
        }
    }

    /// The three samples of a bit say that it is `bit`.
    fn judge(&mut self, mut hearing: Hearing, bit: bool) {
        let format = hearing.format;
        let number = hearing.pulses / BIT;
        let stop = 1 + format.width + u32::from(format.has_parity);
        self.hearing = None;
        if number == 0 && bit {
            // the line was low for a moment only
            self.settle();
        } else if number < stop {
            hearing.bits |= u32::from(bit) << number;
            self.hearing = Some(hearing);
        } else {
            let bits = hearing.bits >> 1;
            let data = bits & ((1 << format.width) - 1);
            let parity = bits >> format.width & 1 != 0;
            let mut errors = 0;
            if format.has_parity && parity != format.parity(data) {
                errors |= PE;
            }
            if !bit {
                errors |= if bits == 0 { FE | BE } else { FE };
            }
            self.needs_a_mark = !bit;
            self.arrive(data, errors);
            self.settle();
        }
    }

    /// A character is complete.
    fn arrive(&mut self, data: u32, mut errors: u32) {
        self.silence = 0;
        if self.taken.len() >= self.depth() {
            self.errors |= OE;
            self.raised |= OE << ERRORS_IN_RIS;
            self.has_overrun = true;
            return;
        }
        self.raised |= errors << ERRORS_IN_RIS;
        if self.has_overrun {
            errors |= OE;
        }
        self.has_overrun = false;
        self.taken.push_back(data | errors << ERRORS_IN_DR);
        if self.taken.len() == self.receive_level() {
            self.raised |= RX;
        }
    }

    /// A program takes the character that has waited longest.
    fn take(&mut self) -> u32 {
        let Some(word) = self.taken.pop_front() else {
            return 0;
        };
        self.errors = self.errors & OE | word >> ERRORS_IN_DR & (FE | PE | BE);
        if self.taken.len() < self.receive_level() {
            self.raised &= !RX;
        }
        if self.taken.is_empty() {
            self.raised &= !RT;
        }
        word
    }

    /// It gives one.
    fn give(&mut self, data: u8) {
        if self.line & FEN == 0 && self.sending.is_none() {
            self.begin(data, 0);
            self.raised |= TX;
        } else if self.given.len() < self.depth() {
            self.given.push_back(data);
            if self.given.len() > self.transmit_level() {
                self.raised &= !TX;
            }
        } else {
            self.lost += 1;
        }
    }

    /// It writes `UARTLCR_H`, and with it the divisor.
    fn set_line(&mut self, line: u32) {
        if self.line & !line & FEN != 0 {
            self.given.clear();
            self.taken.clear();
        }
        self.line = line;
        self.next = Some(u64::from(self.whole) * ONE + u64::from(self.part));
        if self.is_between() {
            self.phase = 0;
        }
        self.settle();
    }

    fn set_control(&mut self, control: u32) {
        let heard = self.may_hear();
        self.control = control;
        if !heard && self.may_hear() {
            self.needs_a_mark = !self.hears();
        }
    }

    fn flags(&self) -> u32 {
        let flag = |is_set: bool, bit: u32| if is_set { bit } else { 0 };
        flag(self.given.is_empty(), TXFE)
            | flag(self.taken.len() >= self.depth(), RXFF)
            | flag(self.given.len() >= self.depth(), TXFF)
            | flag(self.taken.is_empty(), RXFE)
            | flag(self.sending.is_some() || !self.given.is_empty(), BUSY)
            | flag(!self.hears_cts(), CTS)
    }

    /// The causes that there are. That of the time-out shows only while its mask is set.
    const fn causes(&self) -> u32 {
        self.raised & (!RT | self.enabled)
    }
}

impl Block for Uart {
    fn read(&mut self, offset: u64) -> Option<u32> {
        let word = match offset {
            UARTDR => self.take(),
            UARTRSR => self.errors,
            UARTFR => self.flags(),
            UARTILPR => self.infrared,
            UARTIBRD => self.whole,
            UARTFBRD => self.part,
            UARTLCR_H => self.line,
            UARTCR => self.control,
            UARTIFLS => self.levels,
            UARTIMSC => self.enabled,
            UARTRIS => self.causes(),
            UARTMIS => self.causes() & self.enabled,
            UARTICR => 0,
            UARTDMACR => self.dma,
            UARTPERIPHID0..=UARTPCELLID3 => IDENTITY[(offset - UARTPERIPHID0) as usize / 4],
            _ => return None,
        };
        self.look_at_cts();
        Some(word)
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        match offset {
            UARTDR => self.give(data as u8),
            UARTRSR => self.errors = 0,
            UARTILPR => self.infrared = change.of(self.infrared, data) & 0xFF,
            UARTIBRD => self.whole = change.of(self.whole, data) & 0xFFFF,
            UARTFBRD => self.part = change.of(self.part, data) & 0x3F,
            UARTLCR_H => self.set_line(change.of(self.line, data) & 0xFF),
            UARTCR => self.set_control(change.of(self.control, data) & CONTROLS),
            UARTIFLS => self.levels = change.of(self.levels, data) & 0x3F,
            UARTIMSC => self.enabled = change.of(self.enabled, data) & CAUSES,
            UARTICR => self.raised &= !data,
            UARTDMACR => self.dma = change.of(self.dma, data) & 7,
            _ => return None,
        }
        self.look_at_cts();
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
