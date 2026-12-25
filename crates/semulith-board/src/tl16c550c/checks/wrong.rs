//! Serial ports that each break one of the contract's 46 obligations, for its negative checks.
use super::super::*;

/// A serial port that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// LCR and MCR are at each other's address.
    Swapped,
    /// Address 1 reads IER while DLAB is set.
    IgnoresTheDivisorBit,
    /// An address above 7 reaches nothing.
    SeesMoreAddressLines,
    /// A master reset leaves IER alone.
    KeepsTheEnables,
    /// A master reset clears the scratch register.
    ClearsTheScratch,
    /// IER bits 4 to 7 read back what was written.
    KeepsHighEnables,
    /// IIR does not say that the FIFOs are enabled.
    HidesTheFifos,
    /// Any read of IIR clears the transmitter interrupt.
    AnyReadClears,
    /// INTRPT follows the conditions, enabled or not.
    PinIgnoresTheEnables,
    /// The receiver FIFO keeps its characters when FCR bit 0 changes.
    KeepsCharactersOnChange,
    /// The highest trigger level is 16.
    TriggersAtSixteen,
    /// FCR bit 5 reads back in IIR, as on a part with 64 places.
    ClaimsSixtyFourPlaces,
    /// Clearing the receiver FIFO clears the errors that LSR shows.
    ClearDropsErrors,
    /// RBR gives the newest character first.
    ReadsNewestFirst,
    /// An empty receiver reads all ones.
    OnesWhenEmpty,
    /// The bits above a short character read 1.
    OnesAboveTheCharacter,
    /// The transmitter sends the newest character first.
    SendsNewestFirst,
    /// A character written to a full transmitter replaces the last one.
    ReplacesWhenFull,
    /// Every character is sent with eight data bits.
    AlwaysEightBits,
    /// The transmitter stops during a break.
    BreakStopsTheTransmitter,
    /// DR stays set after the last character is read, until a read of LSR.
    ReadyUntilStatusIsRead,
    /// The character that overruns the FIFO replaces the last one in it.
    PutsTheOverrunIn,
    /// LSR shows an error when its character arrives.
    ShowsErrorsAtOnce,
    /// An overrun raises no interrupt.
    SilentOverrun,
    /// THRE says that a place is free.
    EmptyWithAPlaceFree,
    /// LSR bit 7 is always 0.
    NoFifoError,
    /// LSR takes the errors that are written to it.
    StatusTakesWrites,
    /// Any character raises the received data interrupt.
    InterruptsAtOne,
    /// A new character does not restart the time-out's count.
    ArrivalKeepsCounting,
    /// The line status enable is the time-out's.
    TimeoutByLineStatus,
    /// IIR names the time-out before the received data interrupt.
    TimeoutFirst,
    /// Enabling the transmitter interrupt raises nothing.
    SilentWhenEnabled,
    /// The transmitter interrupt comes with the start bit, for a single character too.
    NeverDelays,
    /// IIR names a waiting character with IER clear.
    PolledStillNames,
    /// MCR bits 6 and 7 read back what was written.
    KeepsHighModemBits,
    /// SOUT carries the characters of the loop-back.
    LeaksInLoopBack,
    /// CTS holds the transmitter without autoflow control.
    HoldsWithoutAutoflow,
    /// Auto-CTS works with the FIFOs alone.
    AutoflowNeedsFifos,
    /// Auto-RTS gives RTS back as soon as the FIFO is under its level.
    ReturnsRtsEarly,
    /// A change of CTS is reported under auto-CTS.
    ReportsCtsUnderAutoflow,
    /// The start of a ring is reported, as its end is.
    ReportsBothRingEdges,
    /// MSR takes the changes that are written to it.
    ModemStatusTakesWrites,
    /// Open modem inputs are active.
    InputsRestActive,
    /// The scratch register has seven bits.
    SevenBitScratch,
    /// The divisor has twelve bits.
    TwelveBitDivisor,
    /// Nothing is sent with a divisor of 0.
    StopsWithoutADivisor,
}

/// The port under examination: the model, or the model with one thing wrong.
pub struct Port {
    pub part: Tl16c550c,
    wrong: Option<Wrong>,
    /// What a wrong device remembers and the model does not.
    memory: u8,
}

impl Port {
    pub fn new(wrong: Option<Wrong>) -> Self {
        let mut part = Tl16c550c::new();
        if wrong == Some(Wrong::InputsRestActive) {
            part.inputs = CTS | DSR | RI | DCD;
        }
        Self {
            part,
            wrong,
            memory: 0,
        }
    }

    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    /// The register an address reaches, if any.
    fn place(&self, address: u8) -> Option<u8> {
        match address {
            _ if address > 7 && self.is(Wrong::SeesMoreAddressLines) => None,
            LCR if self.is(Wrong::Swapped) => Some(MCR),
            MCR if self.is(Wrong::Swapped) => Some(LCR),
            other => Some(other & 7),
        }
    }

    pub fn load(&mut self, address: u8) -> u8 {
        if self.wrong.is_none() {
            return self.part.load(address);
        }
        let Some(address) = self.place(address) else {
            return 0;
        };
        if address == IIR {
            return self.identify();
        }
        let part = &mut self.part;
        let divisor = part.divisor_access() && address <= IER;
        let empty = part.receiver.is_empty();
        if self.wrong == Some(Wrong::ReadsNewestFirst) && address == DATA && !divisor && !empty {
            part.receiver.rotate_right(1);
        }
        let mut value = part.load(address);
        match (self.wrong, address) {
            (Some(Wrong::IgnoresTheDivisorBit), IER) => value = part.ier,
            (Some(Wrong::KeepsHighEnables), IER) if !divisor => value |= self.memory,
            (Some(Wrong::OnesWhenEmpty), DATA) if empty && !divisor => value = 0xFF,
            (Some(Wrong::OnesAboveTheCharacter), DATA) if !divisor => {
                value |= 0xE0 << (part.lcr & 3);
            }
            (Some(Wrong::KeepsHighModemBits), MCR) => value |= self.memory,
            (Some(Wrong::ReadyUntilStatusIsRead), LSR) => {
                value |= std::mem::take(&mut self.memory);
            }
            (Some(Wrong::EmptyWithAPlaceFree), LSR) if part.transmitter.len() < part.places() => {
                value |= THRE;
            }
            (Some(Wrong::NoFifoError), LSR) => value &= !FIFO_ERROR,
            _ => {}
        }
        value
    }

    /// What the interrupt logic of this port finds.
    fn pending(&self) -> Option<u8> {
        let mut part = self.part.clone();
        let timed_out = part.timed_out;
        match self.wrong {
            // Under 16 characters its interrupt logic finds none.
            Some(Wrong::TriggersAtSixteen)
                if part.trigger() == 14 && part.receiver.len() < FIFO_DEPTH =>
            {
                part.receiver.clear();
            }
            Some(Wrong::SilentOverrun) => part.errors &= !OE,
            Some(Wrong::InterruptsAtOne) => part.fcr &= !0xC0,
            Some(Wrong::TimeoutByLineStatus) if timed_out => {
                part.timed_out = false;
                if part.pending().is_none() && part.ier & ELSI != 0 {
                    return Some(TIMED_OUT);
                }
            }
            Some(Wrong::TimeoutFirst) if timed_out && part.pending() == Some(RECEIVED) => {
                return Some(TIMED_OUT);
            }
            Some(Wrong::PolledStillNames) => part.ier |= ERBI,
            _ => {}
        }
        part.pending()
    }

    /// A read of IIR on a wrong device. The model answers its own.
    fn identify(&mut self) -> u8 {
        let name = self.pending();
        if name == Some(EMPTY) || self.is(Wrong::AnyReadClears) {
            self.part.empty_pending = false;
        }
        let mut value = name.unwrap_or(NONE);
        if self.part.fifos_on() && !self.is(Wrong::HidesTheFifos) {
            value |= FIFOS_ON;
        }
        if self.is(Wrong::ClaimsSixtyFourPlaces) {
            value |= self.memory;
        }
        value
    }

    pub fn interrupt(&self) -> bool {
        if self.wrong.is_none() {
            return self.part.interrupt();
        }
        if self.is(Wrong::PinIgnoresTheEnables) {
            let mut part = self.part.clone();
            part.ier = ERBI | ETBEI | ELSI | EDSSI;
            return part.interrupt();
        }
        self.pending().is_some()
    }

    pub fn store(&mut self, address: u8, data: u8) {
        if self.wrong.is_none() {
            self.part.store(address, data);
            return;
        }
        let Some(address) = self.place(address) else {
            return;
        };
        let part = &mut self.part;
        let divisor = part.divisor_access() && address <= IER;
        let waiting = part.receiver.clone();
        let pending = part.empty_pending;
        let mut data = data;
        match (self.wrong, address) {
            (Some(Wrong::KeepsHighEnables), IER) if !divisor => self.memory = data & 0xF0,
            (Some(Wrong::KeepsHighModemBits), MCR) => self.memory = data & !MCR_FIELDS,
            (Some(Wrong::ClaimsSixtyFourPlaces), FCR) => self.memory = data & 0x20,
            (Some(Wrong::ReplacesWhenFull), DATA) if part.transmitter.len() == part.places() => {
                part.transmitter.pop_back();
            }
            (Some(Wrong::StatusTakesWrites), LSR) => part.errors = data & 0x1E,
            (Some(Wrong::ModemStatusTakesWrites), MSR) => part.changes = data & 0x0F,
            (Some(Wrong::SevenBitScratch), SCR) => data &= 0x7F,
            (Some(Wrong::TwelveBitDivisor), IER) if divisor => data &= 0x0F,
            _ => {}
        }
        if address == DATA {
            self.with_its_autoflow(|part| part.store(address, data));
        } else {
            part.store(address, data);
        }
        let part = &mut self.part;
        match (self.wrong, address) {
            (Some(Wrong::KeepsCharactersOnChange), FCR) => part.receiver = waiting,
            (Some(Wrong::ClearDropsErrors), FCR) if data & CLEAR_RECEIVER != 0 => part.errors = 0,
            (Some(Wrong::SilentWhenEnabled), IER) if !divisor => part.empty_pending = pending,
            (Some(Wrong::SendsNewestFirst), DATA) if !divisor && !part.transmitter.is_empty() => {
                part.transmitter.rotate_right(1);
            }
            (Some(Wrong::NeverDelays), DATA) if !divisor => part.two_at_once = true,
            _ => {}
        }
    }

    /// Let the transmitter act with the autoflow control this port has.
    fn with_its_autoflow<T>(&mut self, act: impl FnOnce(&mut Tl16c550c) -> T) -> T {
        let own = self.part.mcr;
        match self.wrong {
            Some(Wrong::HoldsWithoutAutoflow) => self.part.mcr |= AUTOFLOW,
            Some(Wrong::AutoflowNeedsFifos) if !self.part.fifos_on() => self.part.mcr &= !AUTOFLOW,
            _ => {}
        }
        let result = act(&mut self.part);
        self.part.mcr = own;
        result
    }

    /// One period of the baud generator's output passes.
    pub fn period(&mut self) {
        let part = &mut self.part;
        let (format, quiet, timed_out) = (part.lcr, part.quiet, part.timed_out);
        let (waiting, full) = (part.receiver.len(), part.receiver.len() == part.places());
        let (newest, overrun) = (part.receiver.back().copied(), part.errors & OE);
        match self.wrong {
            Some(Wrong::StopsWithoutADivisor) if part.divisor == 0 => return,
            Some(Wrong::BreakStopsTheTransmitter) if part.lcr & BREAK != 0 => return,
            Some(Wrong::AlwaysEightBits) => part.lcr |= 3,
            Some(Wrong::PutsTheOverrunIn) => part.errors &= !OE,
            _ => {}
        }
        let cycles = self.part.cycles_to(1);
        self.with_its_autoflow(|part| part.clock(cycles));
        let part = &mut self.part;
        part.lcr = format;
        let arrived = part.receiver.len() > waiting || (part.receiver.back().copied() != newest);
        match self.wrong {
            Some(Wrong::ReadyUntilStatusIsRead) if arrived => self.memory = DR,
            Some(Wrong::ArrivalKeepsCounting) if arrived && waiting > 0 && !timed_out => {
                part.quiet = quiet + 1;
            }
            Some(Wrong::PutsTheOverrunIn) => {
                if full && part.errors & OE != 0 {
                    part.receiver.back_mut().unwrap().character = b'X';
                }
                part.errors |= overrun;
            }
            Some(Wrong::ShowsErrorsAtOnce) => {
                for waiting in &mut part.receiver {
                    part.errors |= std::mem::take(&mut waiting.errors);
                }
            }
            _ => {}
        }
    }

    /// The level of SOUT.
    pub fn line_out(&self) -> bool {
        if self.is(Wrong::LeaksInLoopBack) {
            return self.part.shifted_out();
        }
        self.part.line_out()
    }

    pub fn drive(&mut self, active: u8) {
        let moved = self.part.inputs ^ active;
        self.part.drive(active);
        if self.is(Wrong::ReportsCtsUnderAutoflow) {
            self.part.changes |= (moved & CTS) >> 4;
        }
        if self.is(Wrong::ReportsBothRingEdges) {
            self.part.changes |= (moved & RI) >> 4;
        }
    }

    pub fn outputs(&self) -> u8 {
        let below = self.part.receiver.len() < self.part.trigger();
        if self.is(Wrong::ReturnsRtsEarly) && below {
            return self.part.mcr & (DTR | RTS | OUT1 | OUT2);
        }
        self.part.outputs()
    }

    pub fn master_reset(&mut self) {
        let enables = self.part.ier;
        self.part.master_reset();
        if self.is(Wrong::KeepsTheEnables) {
            self.part.ier = enables;
        }
        if self.is(Wrong::ClearsTheScratch) {
            self.part.scr = 0;
        }
    }
}
