//! An SPI master of the nRF52833 (product specification, §6.23), unit `nrf52833-spim-lab-v0`. It sends bytes from the memory to another
//! device while it stores what that one answers.
//!
//! [`Master::advance`] lets cycles of 64 MHz pass, four for each of the chip's other devices, because this master counts some times with them.
//! [`Master::outputs`] says which pins it drives, and to which level, and [`Master::set_miso`] tells it the level of its input. The chip has
//! four of them, and one can do more than the others: see [`Can`].
//!
//! The product specification leaves these points open. A board that composes the block answers each in its
//! `board.sexp`; until one does, the model does this:
//!
//! - `TASK-OTHER`, `TASK-READ`, `EVENT-OTHER`, `INTERRUPT-END`, `ACCESS-OTHER`, `RESERVED`: as [`crate::nrf52_bus`] says.
//! - `RESERVED-BITS`: they read 0 and ignore writes, but those of the registers for the pins keep what is written.
//! - `LESS-REGISTERS`: a master that can do less has the registers for the rest too. They keep what is written, and do nothing.
//! - `SWITCH-OTHER`: with any other value than 7 in `ENABLE` the master is off. `SWITCH-TASKS`: a task does nothing then.
//! - `SWITCH-BUSY`: a master that is turned off lets its pins go at once, without an event.
//! - `PINS-WHEN`: another pin counts at once. `INPUT-NONE`: without a pin for MISO every bit is 0.
//! - `RATE-OTHER`: half a bit takes 2^33 / `FREQUENCY` cycles of 64 MHz, which gives the seven rates up to 8 Mbps, and never fewer than 4.
//!   The two higher rates have the values of the table. A master that cannot do them takes these for others.
//! - `CHANGE`: another speed counts from the next half of a bit on, and another mode at once.
//! - `STARTED-WHEN`: `STARTED` happens with the start, and the registers of the buffers are read then.
//! - `START-TIME`: the first bit comes 64 cycles after the start, the typical microsecond, or `CSNDUR` cycles if these are more.
//! - `GAP`: the next byte follows at once.
//! - `MOSI-REST`, `DCX-REST`: while no byte is on its way, MOSI is 0 and DCX is 1.
//! - `FETCH-WHEN`: a byte is read from the memory when its first bit begins. `STORE-WHEN`: one is stored when its last bit has been read.
//! - `END-WHEN`: `ENDTX` and `ENDRX` happen at the end of the last bit. `AMOUNT-WHEN`: `AMOUNT` changes with them.
//! - `EMPTY`: a buffer of no bytes is done when the first bit would begin.
//! - `CSNDUR-EXACT`: CSN goes back `CSNDUR` cycles after the last bit, and rests for as many. Without a pin for CSN, `END` happens at once.
//! - `START-AGAIN`: a start while a transaction goes on begins the next one after it.
//! - `STOP-END`: `END` happens with a `STOP` too, before `STOPPED`. `STOP-IDLE`: `STOPPED` happens at once if there is no transaction.
//! - `STOP-START`: a `STOP` takes back a start that waits. A start after it begins when the master has stopped.
//! - `STOP-SHORTCUT`: the shortcut begins nothing when the master stops.
//! - `SUSPEND-LAST`, `SUSPEND-IDLE`: a `SUSPEND` during the last byte does nothing, and neither does one without a transaction.
//! - `RESUME-OTHER`: `RESUME` takes back a `SUSPEND` that has had no effect yet, and does nothing else.
//! - `STOP-SUSPENDED`: a `STOP` ends a transaction that is suspended.
//! - `COMMAND-WHEN`: `DCXCNT` is read when a byte begins.
//! - `STALL`: the memory is always fast enough, so `STALLSTAT` keeps what a program writes.
//! - `LIST`, `LIST-WHEN`: `PTR` goes on by `MAXCNT` with the start. `LIST-OTHER`: only a 1 in `LIST` does this.
//! - `OUTSIDE`: as [`crate::nrf52_dma`] says.
use crate::nrf52_bus::{Block, Kind, Shortcut, Signals};
use crate::nrf52_dma::{self as dma, Buffer, Ram};

/// The task that begins a transaction.
pub const START: u32 = 4;
/// That ends it after the byte that is on its way.
pub const STOP: u32 = 5;
/// That holds it back after this byte.
pub const SUSPEND: u32 = 7;
/// That lets it go on.
pub const RESUME: u32 = 8;

/// The event of a master that has stopped.
pub const STOPPED: u32 = 1;
/// Of the end of the buffer for what comes in.
pub const ENDRX: u32 = 4;
/// Of the end of a transaction.
pub const END: u32 = 6;
/// Of the end of the buffer for what goes out.
pub const ENDTX: u32 = 8;
/// Of a transaction that begins.
pub const STARTED: u32 = 19;

/// Offset of the register that says whether the memory was too slow.
pub const STALLSTAT: u64 = 0x400;
/// Of the switch.
pub const ENABLE: u64 = 0x500;
/// Of the pin for SCK. Those for MOSI, MISO and CSN follow.
pub const PSEL: u64 = 0x508;
/// Of the speed.
pub const FREQUENCY: u64 = 0x524;
/// Of the address of the buffer for what comes in. Its size, the number of bytes and `LIST` follow.
pub const RXD_PTR: u64 = 0x534;
/// Of that for what goes out.
pub const TXD_PTR: u64 = 0x544;
/// Of the order of the bits, and of phase and polarity of the clock.
pub const CONFIG: u64 = 0x554;
/// Of the time from an edge of SCK until MISO is read.
pub const RXDELAY: u64 = 0x560;
/// Of the time between edges of CSN and SCK.
pub const CSNDUR: u64 = 0x564;
/// Of the polarity of CSN.
pub const CSNPOL: u64 = 0x568;
/// Of the pin for DCX.
pub const PSELDCX: u64 = 0x56C;
/// Of the number of bytes that are commands.
pub const DCXCNT: u64 = 0x570;
/// Of the byte that goes out when the buffer has no more.
pub const ORC: u64 = 0x5C0;

/// The value of `ENABLE` for this device. Others at the same address have other values.
const ON: u32 = 7;
/// Which register for a pin is whose, and which pin of [`Master::outputs`].
const SCK: usize = 0;
const MOSI: usize = 1;
const MISO: usize = 2;
const CSN: usize = 3;
const DCX: usize = 4;

/// Fields of `CONFIG`: the lowest bit goes first; the phase; the polarity.
const ORDER: u32 = 1;
const CPHA: u32 = 1 << 1;
const CPOL: u32 = 1 << 2;

/// Cycles from the start until the first bit.
const START_TIME: u32 = 64;
/// The two rates that have no value by the rule of the others, and the cycles of half a bit.
const M16: (u32, u32) = (0x0A00_0000, 2);
const M32: (u32, u32) = (0x1400_0000, 1);
/// Half a bit at 8 Mbps.
const SHORTEST: u32 = 4;
/// Every byte is a command.
const ALL_COMMANDS: u32 = 15;
/// Halves of bits in a byte.
const HALVES: u32 = 16;

static KIND: Kind = Kind {
    tasks: 1 << START | 1 << STOP | 1 << SUSPEND | 1 << RESUME,
    events: 1 << STOPPED | 1 << ENDRX | 1 << END | 1 << ENDTX | 1 << STARTED,
    shortcuts: &[Shortcut {
        bit: 17,
        event: END,
        task: START,
    }],
    has_inten: false,
};

/// What a master can do (Table 104).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Can {
    /// The first three: up to 8 Mbps, with a CSN that the program makes.
    Less,
    /// The fourth: up to 32 Mbps, with CSN and DCX, and a time until MISO is read.
    All,
}

/// How far a transaction is. The numbers are cycles that are left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Rests,
    /// CSN is active, and the first bit comes soon.
    Starts(u32),
    /// This half of a bit is on the lines, counted from the first one of the byte.
    Half(u32, u32),
    /// The byte before was the last one for now.
    Suspended,
    /// The bytes are done, and CSN is still active.
    Closes(u32),
}

/// An SPI master.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Master {
    signals: Signals,
    can: Can,
    stall: u32,
    enable: u32,
    /// `PSEL` for SCK, MOSI, MISO and CSN, and `PSELDCX`.
    pins: [u32; 5],
    frequency: u32,
    config: u32,
    delay: u32,
    gap: u32,
    csn_is_high: bool,
    commands: u32,
    filler: u8,
    incoming: Buffer,
    outgoing: Buffer,

    phase: Phase,
    /// The byte that goes out, and whether it is a command.
    byte: u8,
    is_command: bool,
    /// Bytes that have begun.
    begun: u32,
    /// The bits that have come in, and how many.
    bits: u8,
    taken: u32,
    /// A bit for each of the next cycles in which MISO is read.
    reads: u8,
    /// Cycles until CSN may be active again.
    free: u32,

    /// Another transaction follows.
    next: bool,
    is_stopping: bool,
    is_suspending: bool,
    miso: bool,
    /// No half of a bit has fewer cycles.
    shortest: u32,
}

impl Master {
    /// The master after a reset.
    #[must_use]
    pub const fn new(can: Can) -> Self {
        Self {
            signals: Signals::new(),
            can,
            stall: 0,
            enable: 0,
            pins: [u32::MAX; 5],
            frequency: 0x0400_0000,
            config: 0,
            delay: 2,
            gap: 2,
            csn_is_high: false,
            commands: 0,
            filler: 0,
            incoming: Buffer::new(),
            outgoing: Buffer::new(),
            phase: Phase::Rests,
            byte: 0,
            is_command: false,
            begun: 0,
            bits: 0,
            taken: 0,
            reads: 0,
            free: 0,
            next: false,
            is_stopping: false,
            is_suspending: false,
            miso: false,
            shortest: 1,
        }
    }

    /// The same for a chip whose pins change only once in so many cycles. No half of a bit is shorter there.
    #[must_use]
    pub const fn for_pins_every(mut self, cycles: u32) -> Self {
        self.shortest = cycles;
        self
    }

    /// The chip is reset.
    pub fn reset(&mut self) {
        *self = Self::new(self.can).for_pins_every(self.shortest);
    }

    /// Whether the master is on.
    #[must_use]
    pub const fn is_on(&self) -> bool {
        self.enable == ON
    }

    /// Whether a transaction goes on, or will.
    #[must_use]
    pub fn is_working(&self) -> bool {
        self.phase != Phase::Rests || self.next
    }

    fn pin(&self, which: usize) -> Option<u32> {
        let pin = self.pins[which];
        let is_there = self.can == Can::All || which < CSN;
        (is_there && self.is_on() && pin >> 31 == 0).then_some(pin & 0x3F)
    }

    /// The pins of SCK, MOSI, CSN and DCX, by their numbers in the chip: those of the second port follow 31. With each comes its level.
    #[must_use]
    pub fn outputs(&self) -> [Option<(u32, bool)>; 4] {
        let half = match self.phase {
            Phase::Half(half, _) => Some(half),
            _ => None,
        };
        let is_active = half.is_some_and(|half| (half % 2 == 1) != (self.config & CPHA != 0));
        let sck = is_active != (self.config & CPOL != 0);
        let mosi = half.is_some_and(|half| self.byte >> self.place(half / 2) & 1 == 1);
        let csn = (self.phase != Phase::Rests) == self.csn_is_high;
        let dcx = half.is_none() || !self.is_command;
        [(SCK, sck), (MOSI, mosi), (CSN, csn), (DCX, dcx)]
            .map(|(which, level)| Some((self.pin(which)?, level)))
    }

    /// The pin for MISO.
    #[must_use]
    pub fn input(&self) -> Option<u32> {
        self.pin(MISO)
    }

    /// The level of MISO.
    pub fn set_miso(&mut self, level: bool) {
        self.miso = level;
    }

    /// How many bytes went to or came from a place without data RAM. A guest cannot see it.
    #[must_use]
    pub const fn strays(&self) -> u64 {
        self.outgoing.strays() + self.incoming.strays()
    }

    /// Cycles of 64 MHz pass.
    pub fn advance(&mut self, cycles: u64, ram: &mut dyn Ram) {
        for _ in 0..cycles {
            self.cycle(ram);
        }
    }

    fn cycle(&mut self, ram: &mut dyn Ram) {
        self.free = self.free.saturating_sub(1);
        if self.reads & 1 == 1 {
            self.takes(ram);
        }
        self.reads >>= 1;
        match self.phase {
            Phase::Rests => self.begins(),
            Phase::Suspended => {}
            Phase::Starts(left) => {
                self.phase = Phase::Starts(left - 1);
                if left == 1 {
                    self.goes_on(ram);
                }
            }
            Phase::Half(half, left) if left > 1 => self.phase = Phase::Half(half, left - 1),
            Phase::Half(half, _) if half + 1 < HALVES => self.half(half + 1, ram),
            // The last bits may still be on their way.
            Phase::Half(..) if self.reads != 0 => {}
            Phase::Half(..) => self.goes_on(ram),
            Phase::Closes(left) if left > 1 => self.phase = Phase::Closes(left - 1),
            Phase::Closes(_) => self.ends(),
        }
    }

    /// A transaction that waits begins, if CSN may be active again.
    fn begins(&mut self) {
        if !self.next || self.free > 0 {
            return;
        }
        self.next = false;
        self.incoming.begin();
        self.outgoing.begin();
        (self.begun, self.is_suspending) = (0, false);
        let gap = if self.can == Can::All { self.gap } else { 0 };
        self.phase = Phase::Starts(START_TIME.max(gap));
        self.happen(STARTED);
    }

    /// The next byte, if there is one.
    fn goes_on(&mut self, ram: &mut dyn Ram) {
        let stops = self.is_stopping;
        if self.outgoing.is_done() || stops && self.outgoing.is_open() {
            self.outgoing.end();
            self.happen(ENDTX);
        }
        if self.incoming.is_done() || stops && self.incoming.is_open() {
            self.incoming.end();
            self.happen(ENDRX);
        }
        if !self.outgoing.is_open() && !self.incoming.is_open() {
            self.closes();
        } else if std::mem::take(&mut self.is_suspending) {
            self.phase = Phase::Suspended;
        } else {
            self.is_command = self.commands == ALL_COMMANDS || self.begun < self.commands;
            self.begun = self.begun.saturating_add(1);
            self.byte = if self.outgoing.is_open() {
                self.outgoing.get(ram)
            } else {
                self.filler
            };
            self.half(0, ram);
        }
    }

    /// Half a bit begins.
    fn half(&mut self, half: u32, ram: &mut dyn Ram) {
        let is_fast = self.can == Can::All;
        let cycles = match self.frequency {
            rate if is_fast && rate == M16.0 => M16.1,
            rate if is_fast && rate == M32.0 => M32.1,
            rate => ((1 << 33) / u64::from(rate.max(1))).clamp(SHORTEST.into(), 1 << 31) as u32,
        };
        self.phase = Phase::Half(half, cycles.max(self.shortest));
        if half % 2 == 1 {
            let delay = if is_fast { self.delay } else { 0 };
            if delay == 0 {
                self.takes(ram);
            } else {
                self.reads |= 1 << (delay - 1);
            }
        }
    }

    /// The place of a bit in its byte.
    const fn place(&self, bit: u32) -> u32 {
        if self.config & ORDER != 0 {
            bit
        } else {
            7 - bit
        }
    }

    /// MISO is read.
    fn takes(&mut self, ram: &mut dyn Ram) {
        let level = self.miso && self.pin(MISO).is_some();
        let place = self.place(self.taken);
        self.bits = self.bits & !(1 << place) | u8::from(level) << place;
        self.taken += 1;
        if self.taken == 8 {
            self.taken = 0;
            if self.incoming.is_open() && !self.incoming.is_done() {
                self.incoming.put(ram, self.bits);
            }
        }
    }

    /// The bytes are done.
    fn closes(&mut self) {
        if self.gap > 0 && self.pin(CSN).is_some() {
            self.phase = Phase::Closes(self.gap);
        } else {
            self.ends();
        }
    }

    /// The transaction is over.
    fn ends(&mut self) {
        self.phase = Phase::Rests;
        if self.pin(CSN).is_some() {
            self.free = self.gap;
        }
        let next = self.next;
        self.happen(END);
        if std::mem::take(&mut self.is_stopping) {
            self.next = next;
            self.happen(STOPPED);
        }
    }

    /// What goes on is forgotten.
    fn drops(&mut self) {
        self.phase = Phase::Rests;
        (self.reads, self.taken, self.free) = (0, 0, 0);
        (self.next, self.is_stopping) = (false, false);
    }
}

/// Which buffer's register this is, by its offset from the first one: 0 for what comes in.
const fn of_a_buffer(offset: u64) -> Option<(usize, u64)> {
    match offset {
        RXD_PTR..=0x540 => Some((0, offset - RXD_PTR)),
        TXD_PTR..=0x550 => Some((1, offset - TXD_PTR)),
        _ => None,
    }
}

impl Block for Master {
    fn kind(&self) -> &'static Kind {
        &KIND
    }

    fn signals(&mut self) -> &mut Signals {
        &mut self.signals
    }

    fn start(&mut self, task: u32) {
        if !self.is_on() {
            return;
        }
        let rests = self.phase == Phase::Rests;
        match task {
            START => {
                self.next = true;
                if rests && !self.is_stopping {
                    self.begins();
                }
            }
            STOP => {
                self.next = false;
                if rests {
                    self.happen(STOPPED);
                    return;
                }
                self.is_stopping = true;
                if self.phase == Phase::Suspended {
                    // The next cycle ends it as it ends one between two bytes.
                    self.phase = Phase::Starts(1);
                }
            }
            // The next transaction takes it back, and so does the end of a pause.
            SUSPEND => self.is_suspending = true,
            _ => {
                self.is_suspending = false;
                if self.phase == Phase::Suspended {
                    self.phase = Phase::Starts(1);
                }
            }
        }
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        if let Some((which, register)) = of_a_buffer(offset) {
            return [&self.incoming, &self.outgoing][which].read(register);
        }
        match offset {
            STALLSTAT => Some(self.stall),
            ENABLE => Some(self.enable),
            PSEL..=0x514 => Some(self.pins[(offset - PSEL) as usize / 4]),
            FREQUENCY => Some(self.frequency),
            CONFIG => Some(self.config),
            RXDELAY => Some(self.delay),
            CSNDUR => Some(self.gap),
            CSNPOL => Some(self.csn_is_high.into()),
            PSELDCX => Some(self.pins[DCX]),
            DCXCNT => Some(self.commands),
            ORC => Some(self.filler.into()),
            _ => None,
        }
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        if let Some((which, register)) = of_a_buffer(offset) {
            // The field of `LIST` has two bits here.
            let data = if register == dma::LIST {
                data & 3
            } else {
                data
            };
            return [&mut self.incoming, &mut self.outgoing][which].write(register, data);
        }
        match offset {
            STALLSTAT => self.stall = data & 3,
            ENABLE => {
                self.enable = data & 0xF;
                if !self.is_on() {
                    self.drops();
                }
            }
            PSEL..=0x514 => self.pins[(offset - PSEL) as usize / 4] = data,
            FREQUENCY => self.frequency = data,
            CONFIG => self.config = data & 7,
            RXDELAY => self.delay = data & 7,
            CSNDUR => self.gap = data & 0xFF,
            CSNPOL => self.csn_is_high = data & 1 == 1,
            PSELDCX => self.pins[DCX] = data,
            DCXCNT => self.commands = data & 0xF,
            ORC => self.filler = data as u8,
            _ => return None,
        }
        Some(())
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
pub(crate) mod tests;
