//! Ports that each break one of the contract's obligations, for its negative checks.
use super::super::{self as model, *};
use super::SPEEDS;
use crate::nrf52_bus::tests::{Bent, Fault, Shape};
use crate::nrf52_dma::{AMOUNT, MAXCNT, PTR};
use crate::nrf52_line::Line;
use semulith_core::env::AccessWidth::W;

/// A port that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// One of the rules that all devices share is broken.
    Bus(Fault),
    /// The addresses of the two buffers are exchanged.
    RegistersExchanged,
    /// The pins are used while the port is off.
    PinsAreAlwaysUsed,
    /// Any value but 0 turns it on.
    AnyValueEnables,
    /// A task works while the port is off.
    TasksWorkAnyway,
    /// A port that is turned off stops its transmitter with its events.
    EndsBeforeItIsOff,
    /// Every pin is in the first port of pins.
    OnePortOfPins,
    /// The pins cannot be changed while the port is on.
    PinsStayWhileItIsOn,
    /// RXD without a pin is 0, and CTS is 1.
    NothingIsZero,
    /// The length of a bit is rounded to the nearest number.
    RoundsTheBit,
    /// A speed that is not in the table is that after a reset.
    TakesTheTableOnly,
    /// The highest bit of a byte comes first.
    HighestBitFirst,
    /// An odd parity is even.
    ParityIsAlwaysEven,
    /// Any value but 0 adds a bit.
    AnyValueIsParity,
    /// There is one stop bit.
    OneStopBit,
    /// A new speed counts for the byte that is on its way.
    NewFormatAtOnce,
    /// A start takes a cycle.
    StartsAtOnce,
    /// The bytes come from lower and lower addresses.
    SendsBackwards,
    /// All bytes are read from the memory at the start.
    FetchesAllAtOnce,
    /// `TXDRDY` happens at the beginning of a byte.
    ReadyWithTheFirstBit,
    /// `TXD.AMOUNT` is one less.
    AmountIsOneShort,
    /// A new address counts for the buffer that is in use.
    TheAddressIsLive,
    /// `AMOUNT` counts while a buffer is in use.
    AmountGrows,
    /// A start with a buffer of no bytes does nothing.
    EmptyOnesDoNothing,
    /// A second start breaks off the first one.
    SecondStartBeginsAnew,
    /// A stop makes no `ENDTX`.
    StopWithoutAnEnd,
    /// The byte that is being sent is broken off.
    StopCutsTheByte,
    /// A stop of what has stopped has no answer.
    StoppedOnesAreSilent,
    /// CTS does not matter to the transmitter.
    CtsIsIgnored,
    /// The two events of CTS are exchanged.
    CtsEventsExchanged,
    /// A CTS that is 1 at first makes no event.
    FirstLevelIsSilent,
    /// CTS matters without flow control too.
    CtsAlwaysCounts,
    /// Without flow control RTS is 1.
    RtsRestsAtOne,
    /// The bytes go to lower and lower addresses.
    StoresBackwards,
    /// `RXDRDY` happens for the last byte of a buffer alone.
    OnlyBuffersAreReady,
    /// A full buffer makes no `ENDRX`.
    FullBuffersAreSilent,
    /// A second `STARTRX` takes the place of the buffer.
    SecondBufferReplaces,
    /// A bit is read at its beginning.
    ReadsAtTheBeginning,
    /// A line that is 0 when the receiver starts begins a byte.
    LowLinesAreBytes,
    /// There is no queue.
    BytesWithoutABufferAreLost,
    /// The queue has room for five bytes.
    QueueOfFive,
    /// A byte is lost without an error.
    LossesAreSilent,
    /// RTS is 0 with a full queue.
    RtsIgnoresTheQueue,
    /// RTS is 0 as soon as there is room for five bytes.
    RtsReturnsEarly,
    /// The receiver stops at once.
    StopsAtOnce,
    /// A start takes a stop back.
    StartEndsTheStop,
    /// A `FLUSHRX` with an empty queue does nothing.
    EmptyFlushIsSilent,
    /// `FLUSHRX` works while the receiver runs.
    FlushesAtAnyTime,
    /// It makes `RXSTARTED`.
    FlushStarts,
    /// A byte with a wrong parity is not stored.
    BadParityIsLost,
    /// A byte with a wrong stop bit is stored.
    BadStopsAreStored,
    /// A byte that is not kept makes `RXDRDY`.
    LostOnesAreReady,
    /// A 0 in the second stop bit is an error.
    ReadsBothStops,
    /// A break makes no error of its own.
    BreaksAreSilent,
    /// The receiver stops after an error.
    ErrorsStop,
    /// A write sets the errors.
    WritesTheErrors,
    /// A byte from outside the memory is 0xff.
    OutsideReadsOnes,
    /// The speed outlives a reset.
    ResetKeepsTheSpeed,
}

/// The port behind the bus.
pub type Port = Bent<Odd>;

/// The first address of the data RAM.
pub const RAM: u32 = 0x2000_0000;

/// A small data RAM.
#[derive(Clone)]
pub struct Memory(pub [u8; 256]);

impl Memory {
    fn place(&mut self, address: u32) -> Option<&mut u8> {
        self.0.get_mut(address.checked_sub(RAM)? as usize)
    }
}

impl Ram for Memory {
    fn get(&mut self, address: u32) -> Option<u8> {
        self.place(address).map(|byte| *byte)
    }

    fn put(&mut self, address: u32, byte: u8) -> Option<()> {
        self.place(address).map(|place| *place = byte)
    }
}

/// The memory as a wrong port reaches it.
struct Way<'a> {
    memory: &'a mut Memory,
    wrong: Option<Wrong>,
    /// Where the buffers for sending and for receiving begin, by the registers.
    now: [u32; 2],
    /// Where they began.
    begun: [u32; 2],
    /// How many bytes of each have been used.
    counts: &'a mut [u32; 2],
    /// What the memory had when the transmitter was started.
    copy: &'a mut Memory,
}

impl Way<'_> {
    fn turn(&mut self, which: usize, address: u32) -> u32 {
        self.counts[which] += 1;
        match (self.wrong, which) {
            (Some(Wrong::SendsBackwards), 0) | (Some(Wrong::StoresBackwards), 1) => {
                (2 * self.now[which]).wrapping_sub(address)
            }
            (Some(Wrong::TheAddressIsLive), _) => address
                .wrapping_sub(self.begun[which])
                .wrapping_add(self.now[which]),
            _ => address,
        }
    }

    fn byte(&self, byte: u8) -> u8 {
        if self.wrong == Some(Wrong::HighestBitFirst) {
            byte.reverse_bits()
        } else {
            byte
        }
    }
}

impl Ram for Way<'_> {
    fn get(&mut self, address: u32) -> Option<u8> {
        let place = self.turn(0, address);
        if self.wrong == Some(Wrong::FetchesAllAtOnce) {
            return self.copy.get(place);
        }
        match self.memory.get(place) {
            None if self.wrong == Some(Wrong::OutsideReadsOnes) => Some(0xFF),
            byte => Some(self.byte(byte?)),
        }
    }

    fn put(&mut self, address: u32, byte: u8) -> Option<()> {
        let place = self.turn(1, address);
        self.memory.put(place, self.byte(byte))
    }
}

/// The model with one rule broken, and a memory.
pub struct Odd {
    pub port: model::Port,
    pub memory: Memory,
    wrong: Option<Wrong>,
    begun: [u32; 2],
    counts: [u32; 2],
    /// What the memory had when the transmitter was started.
    copy: Memory,
    /// Cycles until the second stop bit is read.
    second: Option<u64>,
}

impl Port {
    /// A port after a reset.
    pub fn fresh(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let shape = Shape {
            begins: (STARTTX, |odd: &mut Odd| odd.port.sender != Sender::Rests),
            written: &[
                (ERRORSRC, 0),
                (ENABLE, 0xF),
                (PSEL, u32::MAX),
                (0x50C, u32::MAX),
                (0x510, u32::MAX),
                (0x514, u32::MAX),
                (BAUDRATE, u32::MAX),
                (RXD_PTR, u32::MAX),
                (0x538, 0xFFFF),
                (TXD_PTR, u32::MAX),
                (0x548, 0xFFFF),
                (CONFIG, 0x11F),
            ],
            gaps: &[
                0x010, 0x01C, 0x028, 0x030, 0x07C, 0x10C, 0x154, 0x15C, 0x204, 0x30C, 0x47C, 0x484,
                0x4FC, 0x504, 0x518, 0x520, 0x528, 0x530, 0x540, 0x550, 0x568, 0x570, 0xFFC,
            ],
            read_only: &[(0x53C, 0xFFFF), (0x54C, 0xFFFF)],
        };
        let odd = Odd {
            port: model::Port::new(),
            memory: Memory([0; 256]),
            wrong,
            begun: [0; 2],
            counts: [0; 2],
            copy: Memory([0; 256]),
            second: None,
        };
        Self::new(odd, shape, fault)
    }

    /// One that is on, with the pins 0 for RTS, 1 for TXD, 2 for CTS and 3 for RXD.
    pub fn started(wrong: Option<Wrong>) -> Self {
        let mut port = Self::fresh(wrong);
        port.block.port.pins = [0, 1, 2, 3];
        port.block.port.enable = ON;
        port
    }
}

impl Odd {
    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    pub fn outputs(&self) -> [Option<(u32, bool)>; 2] {
        let port = self.pinned();
        let pin = |found: Option<(u32, bool)>, level| found.map(|(pin, _)| (self.of(pin), level));
        let [rts, tx] = port.outputs();
        [pin(rts, self.rts()), pin(tx, port.tx())]
    }

    pub fn inputs(&self) -> [Option<u32>; 2] {
        self.pinned()
            .inputs()
            .map(|pin| pin.map(|pin| self.of(pin)))
    }

    fn pinned(&self) -> model::Port {
        let mut port = self.port.clone();
        if self.is(Wrong::PinsAreAlwaysUsed) {
            port.enable = ON;
        }
        port
    }

    fn of(&self, pin: u32) -> u32 {
        if self.is(Wrong::OnePortOfPins) {
            pin % 32
        } else {
            pin
        }
    }

    pub fn tx(&self) -> bool {
        self.port.tx()
    }

    pub fn rts(&self) -> bool {
        let mut port = self.port.clone();
        match self.wrong {
            Some(Wrong::RtsRestsAtOne) if port.config & FLOW == 0 => return true,
            Some(Wrong::RtsIgnoresTheQueue) => port.is_crowded = false,
            Some(Wrong::RtsReturnsEarly) => port.is_crowded = QUEUE - port.waiting <= RESERVE,
            _ => {}
        }
        port.rts()
    }

    pub fn set_rx(&mut self, level: bool) {
        self.port.set_rx(level);
    }

    pub fn set_cts(&mut self, level: bool) {
        let before = self.port.signals.kept();
        self.port.set_cts(level);
        let new = self.port.signals.kept() & !before;
        for (event, other) in [(CTS, NCTS), (NCTS, CTS)] {
            if self.is(Wrong::CtsEventsExchanged) && new == 1 << event {
                self.clears(event);
                self.port.happen(other);
            }
        }
    }

    /// The register of an event is cleared.
    fn clears(&mut self, event: u32) {
        let place = crate::nrf52_bus::EVENTS + 4 * u64::from(event);
        self.port.store(place, W, 0).expect("it is a register");
    }

    pub fn reset(&mut self) {
        let baud = self.port.baud;
        self.port.reset();
        if self.is(Wrong::ResetKeepsTheSpeed) {
            self.port.baud = baud;
        }
    }

    /// One cycle after the other, so that a wrong port can do something in between.
    pub fn advance(&mut self, cycles: u64) {
        if self.wrong.is_none() {
            self.port.advance(cycles, &mut self.memory);
            return;
        }
        if cycles == 0 {
            self.cycle(0);
        }
        (0..cycles).for_each(|_| self.cycle(1));
    }

    fn cycle(&mut self, cycles: u64) {
        let before = self.port.clone();
        let memory = self.memory.clone();
        let port = &mut self.port;
        match self.wrong {
            Some(Wrong::NothingIsZero) => {
                if port.pins[RXD_PIN] >> 31 != 0 {
                    (port.pins[RXD_PIN], port.rx) = (0, false);
                }
                port.seen |= port.pins[CTS_PIN] >> 31 != 0 && port.config & FLOW != 0;
            }
            Some(Wrong::RoundsTheBit) => {
                let baud = u64::from(port.baud);
                port.baud = ((1 << 32) / (((1 << 32) + baud / 2) / baud)) as u32;
            }
            Some(Wrong::TakesTheTableOnly) if SPEEDS.iter().all(|(baud, _)| *baud != port.baud) => {
                port.baud = 0x0400_0000;
            }
            Some(Wrong::ParityIsAlwaysEven) => port.config &= !ODD,
            Some(Wrong::AnyValueIsParity) if port.config & PARITY != 0 => port.config |= PARITY,
            Some(Wrong::OneStopBit) => port.config &= !TWO_STOPS,
            Some(Wrong::CtsIsIgnored) => port.seen = false,
            Some(Wrong::CtsAlwaysCounts) => port.seen = port.cts,
            Some(Wrong::LowLinesAreBytes) if port.listens != Listens::No => {
                if let Line::Rests { is_fresh } = &mut port.ear.line {
                    *is_fresh = true;
                }
            }
            _ => {}
        }
        let mut way = Way {
            memory: &mut self.memory,
            wrong: self.wrong,
            now: [&port.outgoing, &port.incoming]
                .map(|buffer| buffer.read(PTR).expect("it is there")),
            begun: self.begun,
            counts: &mut self.counts,
            copy: &mut self.copy,
        };
        port.advance(cycles, &mut way);
        (port.pins, port.rx, port.baud) = (before.pins, before.rx, before.baud);
        (port.config, port.seen) = (before.config, before.seen);
        self.passed(cycles, &before, memory);
    }

    /// What a wrong port does otherwise after a cycle.
    fn passed(&mut self, cycles: u64, before: &model::Port, memory: Memory) {
        let new = self.port.signals.kept() & !before.signals.kept();
        let is_new = |event: u32| new >> event & 1 != 0;
        let errors = self.port.errors & !before.errors;
        match self.wrong {
            Some(Wrong::ReadyWithTheFirstBit) if matches!(self.port.sender, Sender::Sends(_)) => {
                self.port.happen(TXDRDY);
            }
            Some(Wrong::StopWithoutAnEnd) if is_new(TXSTOPPED) && is_new(ENDTX) => {
                self.clears(ENDTX);
            }
            Some(Wrong::OnlyBuffersAreReady) if is_new(RXDRDY) && !is_new(ENDRX) => {
                self.clears(RXDRDY);
            }
            Some(Wrong::FullBuffersAreSilent) if is_new(ENDRX) && !is_new(RXTO) => {
                self.clears(ENDRX);
            }
            Some(Wrong::ReadsAtTheBeginning) => {
                if let Line::Arrives { count: 0, left, .. } = &mut self.port.ear.line {
                    *left = 1;
                }
            }
            Some(Wrong::BytesWithoutABufferAreLost) if !self.port.incoming.is_open() => {
                self.port.waiting = 0;
            }
            Some(Wrong::QueueOfFive) => self.port.waiting = self.port.waiting.min(5),
            Some(Wrong::LossesAreSilent) if errors & OVERRUN != 0 => self.forgives(OVERRUN),
            Some(Wrong::BreaksAreSilent) if errors & BREAK != 0 => self.forgives(BREAK),
            Some(Wrong::BadParityIsLost) if errors & WRONG_PARITY != 0 => self.memory = memory,
            Some(Wrong::BadStopsAreStored) if errors & FRAMING != 0 => {
                if let Line::Arrives { bits, .. } = before.ear.line {
                    let byte = Heard::Byte((bits >> 1) as u8, false);
                    self.port.take(byte, &mut self.memory);
                }
            }
            Some(Wrong::LostOnesAreReady) if errors & (FRAMING | OVERRUN) != 0 => {
                self.port.happen(RXDRDY);
            }
            Some(Wrong::ErrorsStop) if errors != 0 => self.port.silence(),
            Some(Wrong::ReadsBothStops) => {
                let format = self.port.format();
                if is_new(RXDRDY) && format.stops == 2 {
                    self.second = Some(format.bit);
                } else if let Some(left) = &mut self.second {
                    *left -= cycles;
                    if *left == 0 {
                        self.second = None;
                        if !self.port.hears() {
                            self.port.fails(FRAMING);
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// An error is taken back.
    fn forgives(&mut self, error: u32) {
        self.port.errors &= !error;
        self.clears(ERROR);
    }
}

impl Block for Odd {
    fn kind(&self) -> &'static Kind {
        self.port.kind()
    }

    fn signals(&mut self) -> &mut Signals {
        self.port.signals()
    }

    fn start(&mut self, task: u32) {
        let port = &mut self.port;
        if self.wrong == Some(Wrong::TasksWorkAnyway) && !port.is_on() {
            let enable = std::mem::replace(&mut port.enable, ON);
            port.start(task);
            port.enable = enable;
            return;
        }
        for (which, buffer) in [&port.outgoing, &port.incoming].into_iter().enumerate() {
            if task == [STARTTX, STARTRX][which] && !buffer.is_open() {
                self.begun[which] = buffer.read(PTR).expect("it is there");
                self.counts[which] = 0;
                self.copy = self.memory.clone();
            }
        }
        let is_empty = |buffer: &Buffer| buffer.read(MAXCNT) == Some(0);
        match (self.wrong, task) {
            (Some(Wrong::EmptyOnesDoNothing), STARTTX) if is_empty(&port.outgoing) => return,
            (Some(Wrong::EmptyOnesDoNothing), STARTRX) if is_empty(&port.incoming) => return,
            (Some(Wrong::SecondStartBeginsAnew), STARTTX) => port.sender = Sender::Rests,
            (Some(Wrong::SecondBufferReplaces), STARTRX) => port.incoming.forget(),
            (Some(Wrong::StopCutsTheByte), STOPTX) => {
                port.stop_sending();
                return;
            }
            (Some(Wrong::StoppedOnesAreSilent), STOPTX) if port.sender == Sender::Rests => return,
            (Some(Wrong::StoppedOnesAreSilent), STOPRX) if port.listens == Listens::No => return,
            (Some(Wrong::StartEndsTheStop), STARTRX) if port.listens != Listens::No => {
                port.listens = Listens::Yes;
            }
            (Some(Wrong::EmptyFlushIsSilent), FLUSHRX) if port.waiting == 0 => return,
            (Some(Wrong::FlushesAtAnyTime), FLUSHRX) => port.flushes = true,
            (Some(Wrong::FlushStarts), FLUSHRX) => port.happen(RXSTARTED),
            _ => {}
        }
        port.start(task);
        match (
            self.wrong,
            &mut port.sender,
            &mut port.starts,
            &mut port.listens,
        ) {
            (Some(Wrong::StartsAtOnce), Sender::Starts(left), _, _)
            | (Some(Wrong::StartsAtOnce), _, Some(left), _)
            | (Some(Wrong::StopsAtOnce), _, _, Listens::For(left)) => *left = 1,
            _ => {}
        }
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        let answer = self.port.read(offset);
        let is_open = [&self.port.outgoing, &self.port.incoming].map(Buffer::is_open);
        const SENT: u64 = TXD_PTR + AMOUNT;
        const RECEIVED: u64 = RXD_PTR + AMOUNT;
        match (self.wrong, offset) {
            (Some(Wrong::RegistersExchanged), RXD_PTR) => self.port.read(TXD_PTR),
            (Some(Wrong::RegistersExchanged), TXD_PTR) => self.port.read(RXD_PTR),
            (Some(Wrong::AmountIsOneShort), SENT) => answer.map(|word| word.saturating_sub(1)),
            (Some(Wrong::AmountGrows), SENT) if is_open[0] => Some(self.counts[0]),
            (Some(Wrong::AmountGrows), RECEIVED) if is_open[1] => Some(self.counts[1]),
            _ => answer,
        }
    }

    fn write(&mut self, offset: u64, mut data: u32) -> Option<()> {
        let before = self.port.signals.kept();
        let port = &mut self.port;
        match (self.wrong, offset) {
            (Some(Wrong::AnyValueEnables), ENABLE) if data & 0xF != 0 => data = ON,
            (Some(Wrong::EndsBeforeItIsOff), ENABLE) if port.sender != Sender::Rests => {
                port.stop_sending();
            }
            (Some(Wrong::PinsStayWhileItIsOn), PSEL..=0x514) if port.is_on() => return Some(()),
            (Some(Wrong::WritesTheErrors), ERRORSRC) => {
                port.errors = data & 0xF;
                return Some(());
            }
            _ => {}
        }
        let answer = port.write(offset, data);
        let new = port.signals.kept() & !before;
        let format = port.format();
        match (self.wrong, &mut port.sender) {
            (Some(Wrong::NewFormatAtOnce), Sender::Sends(byte)) => {
                (byte.left, byte.bit) = (byte.left.min(format.bit), format.bit);
            }
            (Some(Wrong::FirstLevelIsSilent), _) if new == 1 << NCTS => self.clears(NCTS),
            _ => {}
        }
        answer
    }
}
