//! The two-wire master of the nRF52833 (product specification, §6.29), unit `nrf52833-twim-lab-v0`. It talks to devices on
//! an I2C bus, and brings the bytes from the memory and into it without the processor.
//!
//! The model works on levels. The bus has two lines, SCL and SDA. Whoever is on it makes a line 0 or lets it go, and a line
//! that everybody lets go is 1. [`Master::scl`] and [`Master::sda`] say what the master does, and [`Master::set_scl`] and
//! [`Master::set_sda`] tell it the levels of the lines. [`Master::lines`] says at which pins of the chip they are.
//! [`Master::advance`] lets cycles of 16 MHz pass.
//!
//! The product specification leaves these points open. A board that composes the block answers each in its
//! `board.sexp`; until one does, the model does this:
//!
//! - `TASK-OTHER`, `TASK-READ`, `EVENT-OTHER`, `INTERRUPT-END`, `ACCESS-OTHER`, `RESERVED`: as [`crate::nrf52_bus`] says.
//! - `RESERVED-BITS`: they read 0 and ignore writes, but those of the two registers for the pins keep what is written.
//! - `SWITCH-OTHER`: with any other value than 6 in `ENABLE` the master is off.
//! - `SWITCH-TASKS`: a task does nothing while it is off.
//! - `SWITCH-BUSY`: a master that is turned off lets both lines go at once, without an event.
//! - `PINS-WHEN`: another pin counts at once.
//! - `PINS-NONE`: a line without a pin is 1 whenever the master lets it go.
//! - `ADDRESS-WHEN`: `ADDRESS` is read with the START condition.
//! - `BIT`: a bit takes 2^32 / `FREQUENCY` cycles, without the remainder. This gives the three rates of the table.
//! - `BIT-OTHER`: every value follows the same rule, 0 is like 1, and no bit is shorter than 20 cycles.
//! - `CLOCK`: SCL is 0 in the first half of a bit, and 1 in the second.
//! - `CHANGE`: another speed counts from the next half on.
//! - `TIMING-EXACT`: SDA changes 8 cycles after SCL has fallen. SCL falls a bit after a START condition. A STOP condition
//!   comes half a bit after SCL has risen, and the next START condition half a bit and 14 cycles later.
//! - `START-TIME`: a start takes 24 cycles, the typical 1.5 microseconds.
//! - `STARTED-WHEN`: `TXSTARTED` and `RXSTARTED` happen with the START condition, and the registers are read then.
//! - `WAIT`: SCL is 0 while the master waits for a task.
//! - `STOP-READ`: a `STOP` while a byte arrives makes it the last one. `STOP-LATE`: if it comes too late for that, one more
//!   byte is read.
//! - `STOP-EARLY`: a `STOP` before the address has been sent counts after it.
//! - `STOP-IDLE`: `STOPPED` happens at once if nothing goes on.
//! - `START-AGAIN`: a further start begins when the buffer is done. The last one counts.
//! - `START-STOP`: a start that comes with a `STOP` begins after it.
//! - `SUSPEND-WAIT`: a master that waits for a task is suspended at once.
//! - `STOP-SUSPENDED`: a `STOP` does nothing while the master is suspended.
//! - `RESUME-OTHER`: `RESUME` takes back a `SUSPEND` that has had no effect yet, and does nothing else.
//! - `STOP-SUSPEND`: of a `STOP` and a `SUSPEND` that wait for the end of the same byte, the `STOP` counts.
//! - `ERROR-REST`: after a NACK nothing more of the buffer is sent. `ERROR-START`: a start that waits begins all the same.
//! - `OVERRUN`: the memory is always fast enough.
//! - `AMOUNT-WHEN`: `AMOUNT` changes when the last byte has been answered.
//! - `EMPTY`: with a buffer of no bytes only the address is sent, and no byte is the last one.
//! - `LIST-WHEN`: `PTR` goes on by `MAXCNT` when the buffer begins. `LIST-OTHER`: only a 1 in `LIST` does this.
//! - `FETCH-WHEN`: a byte is read from the memory when its first bit goes on the line.
//! - `STORE-WHEN`: a byte is in the memory when its last bit has been read.
//! - `OUTSIDE`: as [`crate::nrf52_dma`] says.
//! - `SAMPLE`: SDA is read at the end of the time in which SCL is 1.
//! - `STRETCH-PULSE`: SCL is 1 for its whole half when another device has held it back.
//! - `ARBITRATION`: the master does not look whether SDA is 0 where it has sent a 1.
use crate::nrf52_bus::{Block, Kind, Shortcut, Signals};
use crate::nrf52_dma::{Buffer, Ram};

/// The task that reads from another device.
pub const STARTRX: u32 = 0;
/// That writes to one.
pub const STARTTX: u32 = 2;
/// That ends the transfer.
pub const STOP: u32 = 5;
/// That holds it back after the byte that is on its way.
pub const SUSPEND: u32 = 7;
/// That lets it go on.
pub const RESUME: u32 = 8;

/// The event of a transfer that has ended.
pub const STOPPED: u32 = 1;
/// Of a byte that nobody has taken.
pub const ERROR: u32 = 9;
/// Of a transfer that is held back.
pub const SUSPENDED: u32 = 18;
/// Of a buffer that begins to be filled.
pub const RXSTARTED: u32 = 19;
/// Of one that begins to be sent.
pub const TXSTARTED: u32 = 20;
/// Of the last byte that begins to arrive.
pub const LASTRX: u32 = 23;
/// Of the last one that begins to be sent.
pub const LASTTX: u32 = 24;

/// Offset of the errors that have happened.
pub const ERRORSRC: u64 = 0x4C4;
/// Of the switch.
pub const ENABLE: u64 = 0x500;
/// Of the pin for SCL. That for SDA follows.
pub const PSEL: u64 = 0x508;
/// Of the speed.
pub const FREQUENCY: u64 = 0x524;
/// Of the address of the buffer for what is read. Its size, the number of bytes and `LIST` follow.
pub const RXD_PTR: u64 = 0x534;
/// Of that for what is written.
pub const TXD_PTR: u64 = 0x544;
/// Of the address of the other device.
pub const ADDRESS: u64 = 0x588;

/// Nobody has answered to the address.
pub const NO_DEVICE: u32 = 1 << 1;
/// Nobody has taken a byte.
pub const REFUSED: u32 = 1 << 2;

/// The value of `ENABLE` for this device. Others at the same address have other values.
const ON: u32 = 6;
/// Which of the two registers for pins is whose.
const SCL: usize = 0;
const SDA: usize = 1;

/// Cycles from a start until the START condition.
const START: u64 = 24;
/// From the fall of SCL until SDA changes.
const HOLD: u64 = 8;
/// From a STOP condition until the next START condition, beside half a bit.
const FREE: u64 = 14;
/// The shortest bit.
const SHORTEST: u64 = 20;
/// The bit in which a byte is answered.
const ANSWER: u32 = 8;

/// Where the bytes go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    Sends,
    Receives,
}

/// What happens on the lines while SCL is 1 once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    /// A bit of a byte, the highest one first, or its answer.
    Bit(u32),
    /// Another START condition.
    Restart,
    /// A STOP condition.
    Stop,
}

/// How far that is. The numbers are cycles that are left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Rests,
    /// A transfer begins soon.
    Starts(u64),
    /// SDA has fallen while SCL is 1.
    Begins(u64),
    /// SCL has fallen, and SDA has its level still.
    Falls(u64),
    /// SDA has its new level.
    Low(u64),
    /// The master has let SCL go.
    Rises,
    /// SCL is 1.
    High(u64),
    /// SCL is 0 until a task says what comes next.
    Waits,
    /// The same after a `SUSPEND`.
    Suspended,
}

impl Phase {
    fn left(&mut self) -> Option<&mut u64> {
        match self {
            Self::Starts(left)
            | Self::Begins(left)
            | Self::Falls(left)
            | Self::Low(left)
            | Self::High(left) => Some(left),
            Self::Rests | Self::Rises | Self::Waits | Self::Suspended => None,
        }
    }
}

/// A two-wire master.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Master {
    signals: Signals,
    enable: u32,
    errors: u32,
    /// `PSEL`: SCL and SDA.
    pins: [u32; 2],
    frequency: u32,
    address: u32,
    outgoing: Buffer,
    incoming: Buffer,

    phase: Phase,
    step: Step,
    way: Way,
    /// The byte on the lines is the address.
    is_address: bool,
    byte: u8,
    /// What the master does with SCL and SDA. It makes them 0 or lets them go.
    drives: [bool; 2],

    /// A transfer that begins when this one is done.
    next: Option<Way>,
    /// It is to stop.
    stops: bool,
    /// It is to be held back.
    pauses: bool,
    /// Cycles until a START condition may come.
    free: u64,

    /// The levels of the lines.
    levels: [bool; 2],
}

impl Default for Master {
    fn default() -> Self {
        Self::new()
    }
}

impl Master {
    /// The master after a reset, with both lines 1.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            signals: Signals::new(),
            enable: 0,
            errors: 0,
            pins: [u32::MAX; 2],
            frequency: 0x0400_0000,
            address: 0,
            outgoing: Buffer::new(),
            incoming: Buffer::new(),
            phase: Phase::Rests,
            step: Step::Stop,
            way: Way::Sends,
            is_address: false,
            byte: 0,
            drives: [true; 2],
            next: None,
            stops: false,
            pauses: false,
            free: 0,
            levels: [true; 2],
        }
    }

    /// The chip is reset. The levels of the lines stay.
    pub fn reset(&mut self) {
        *self = Self {
            levels: self.levels,
            ..Self::new()
        };
    }

    /// Whether the master is on.
    #[must_use]
    pub const fn is_on(&self) -> bool {
        self.enable == ON
    }

    /// Whether something goes on that needs no task.
    #[must_use]
    pub const fn is_working(&self) -> bool {
        !matches!(self.phase, Phase::Rests | Phase::Waits | Phase::Suspended)
    }

    /// The pins of SCL and of SDA, by their numbers in the chip: those of the second port follow 31. With each comes what the
    /// master does with it: it makes the line 0, or lets it go.
    #[must_use]
    pub fn lines(&self) -> [Option<(u32, bool)>; 2] {
        [SCL, SDA].map(|line| Some((self.pin(line)?, self.drives[line])))
    }

    fn pin(&self, line: usize) -> Option<u32> {
        let pin = self.pins[line];
        (self.is_on() && pin >> 31 == 0).then_some(pin & 0x3F)
    }

    /// Whether the master lets SCL go.
    #[must_use]
    pub const fn scl(&self) -> bool {
        self.drives[SCL]
    }

    /// Whether it lets SDA go.
    #[must_use]
    pub const fn sda(&self) -> bool {
        self.drives[SDA]
    }

    /// The level of SCL.
    pub fn set_scl(&mut self, level: bool) {
        self.levels[SCL] = level;
    }

    /// The level of SDA.
    pub fn set_sda(&mut self, level: bool) {
        self.levels[SDA] = level;
    }

    /// How many bytes went to or came from a place without data RAM. A guest cannot see it.
    #[must_use]
    pub const fn strays(&self) -> u64 {
        self.outgoing.strays() + self.incoming.strays()
    }

    /// Cycles of 16 MHz pass.
    pub fn advance(&mut self, cycles: u64, ram: &mut dyn Ram) {
        let mut left = cycles;
        loop {
            if self.phase == Phase::Rises && self.hears(SCL) {
                self.phase = Phase::High(self.bit() / 2);
            }
            if left == 0 {
                break;
            }
            let quiet = self.phase.left().map_or(left, |quiet| *quiet);
            let now = quiet.min(left);
            self.pass(now, ram);
            left -= now;
        }
    }

    /// So many cycles pass, at most those of the phase.
    fn pass(&mut self, cycles: u64, ram: &mut dyn Ram) {
        self.free = self.free.saturating_sub(cycles);
        let Some(left) = self.phase.left() else {
            return;
        };
        *left -= cycles;
        if *left > 0 {
            return;
        }
        match self.phase {
            Phase::Starts(_) => self.begin(),
            Phase::Begins(_) => self.takes(Step::Bit(0)),
            Phase::Falls(_) => {
                self.drives[SDA] = self.gives(ram);
                self.phase = Phase::Low(self.bit().div_ceil(2) - HOLD);
            }
            Phase::Low(_) => {
                self.drives[SCL] = true;
                self.phase = Phase::Rises;
            }
            _ => self.clocked(ram),
        }
    }

    /// Cycles of a bit.
    fn bit(&self) -> u64 {
        ((1 << 32) / u64::from(self.frequency.max(1))).max(SHORTEST)
    }

    /// The level of a line when the master has let it go.
    fn hears(&self, line: usize) -> bool {
        self.levels[line] || self.pin(line).is_none()
    }

    fn buffer(&mut self) -> &mut Buffer {
        match self.way {
            Way::Sends => &mut self.outgoing,
            Way::Receives => &mut self.incoming,
        }
    }

    /// Whether the bits of the byte are the master's.
    fn is_talking(&self) -> bool {
        self.is_address || self.way == Way::Sends
    }

    /// The START condition: SDA falls while SCL is 1.
    fn begin(&mut self) {
        self.way = self.next.take().unwrap_or(self.way);
        self.is_address = true;
        self.byte = (self.address << 1) as u8 | u8::from(self.way == Way::Receives);
        self.drives[SDA] = false;
        self.phase = Phase::Begins(self.bit());
        self.buffer().begin();
        self.happen(match self.way {
            Way::Sends => TXSTARTED,
            Way::Receives => RXSTARTED,
        });
    }

    /// SCL falls, and the next step begins.
    fn takes(&mut self, step: Step) {
        self.step = step;
        self.drives[SCL] = false;
        self.phase = Phase::Falls(HOLD);
    }

    /// What the master does with SDA in this step.
    fn gives(&mut self, ram: &mut dyn Ram) -> bool {
        match self.step {
            Step::Restart => true,
            Step::Stop => false,
            Step::Bit(ANSWER) => self.is_talking() || self.stops || self.incoming.is_done(),
            Step::Bit(n) if self.is_talking() => {
                if n == 0 && !self.is_address {
                    self.byte = self.outgoing.get(ram);
                }
                self.byte << n & 0x80 != 0
            }
            Step::Bit(_) => true,
        }
    }

    /// SCL has been 1 for its time.
    fn clocked(&mut self, ram: &mut dyn Ram) {
        let level = self.hears(SDA);
        match self.step {
            Step::Restart => self.begin(),
            Step::Stop => self.end(),
            Step::Bit(ANSWER) => self.answered(level),
            Step::Bit(n) => {
                if !self.is_talking() {
                    self.byte = self.byte << 1 | u8::from(level);
                    if n == 7 {
                        self.incoming.put(ram, self.byte);
                    }
                }
                self.takes(Step::Bit(n + 1));
            }
        }
    }

    /// A byte is over, and SDA had this level for its answer: a 0 takes it.
    fn answered(&mut self, level: bool) {
        let is_refused = self.is_talking() && level;
        // The master has answered itself that it wants no more.
        let has_enough = !self.is_talking() && self.drives[SDA];
        let is_over = is_refused || has_enough || self.buffer().is_done();
        let stops = self.stops && (is_over || self.way == Way::Sends);
        if is_over || stops {
            self.buffer().end();
        }
        let error = if self.is_address { NO_DEVICE } else { REFUSED };
        self.is_address = false;
        self.drives[SCL] = false;
        if is_refused {
            self.errors |= error;
            self.happen(ERROR);
        }
        if stops {
            self.takes(Step::Stop);
        } else if self.pauses {
            self.suspend();
        } else {
            self.go_on();
        }
    }

    fn suspend(&mut self) {
        self.pauses = false;
        self.phase = Phase::Suspended;
        self.happen(SUSPENDED);
    }

    /// The next byte, or the next transfer.
    fn go_on(&mut self) {
        if self.buffer().is_open() {
            let is_last = self.buffer().is_last();
            self.takes(Step::Bit(0));
            if is_last {
                self.happen(match self.way {
                    Way::Sends => LASTTX,
                    Way::Receives => LASTRX,
                });
            }
        } else if self.next.is_some() {
            self.takes(Step::Restart);
        } else {
            self.phase = Phase::Waits;
        }
    }

    /// The STOP condition: SDA rises while SCL is 1.
    fn end(&mut self) {
        self.drives[SDA] = true;
        (self.stops, self.pauses) = (false, false);
        self.free = self.bit() / 2 + FREE;
        self.phase = match self.next {
            Some(_) => Phase::Starts(self.free),
            None => Phase::Rests,
        };
        self.happen(STOPPED);
    }

    /// The master is off, and lets both lines go.
    fn turn_off(&mut self) {
        self.phase = Phase::Rests;
        self.drives = [true; 2];
        // The next start says what comes, and opens its buffer.
        (self.stops, self.pauses, self.free) = (false, false, 0);
    }
}

static KIND: Kind = Kind {
    tasks: 1 << STARTRX | 1 << STARTTX | 1 << STOP | 1 << SUSPEND | 1 << RESUME,
    events: 1 << STOPPED
        | 1 << ERROR
        | 1 << SUSPENDED
        | 1 << RXSTARTED
        | 1 << TXSTARTED
        | 1 << LASTRX
        | 1 << LASTTX,
    shortcuts: &[
        after(7, LASTTX, STARTRX),
        after(8, LASTTX, SUSPEND),
        after(9, LASTTX, STOP),
        after(10, LASTRX, STARTTX),
        after(11, LASTRX, SUSPEND),
        after(12, LASTRX, STOP),
    ],
    has_inten: true,
};

const fn after(bit: u32, event: u32, task: u32) -> Shortcut {
    Shortcut { bit, event, task }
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
        match (task, self.phase) {
            (STARTRX | STARTTX, phase) => {
                let is_read = task == STARTRX;
                self.next = Some(if is_read { Way::Receives } else { Way::Sends });
                match phase {
                    Phase::Rests => self.phase = Phase::Starts(self.free.max(START)),
                    Phase::Waits => self.takes(Step::Restart),
                    _ => {}
                }
            }
            (STOP, Phase::Rests) => self.happen(STOPPED),
            (STOP, Phase::Waits) => self.takes(Step::Stop),
            (STOP, Phase::Suspended) | (SUSPEND, Phase::Rests | Phase::Suspended) => {}
            (STOP, _) => self.stops = true,
            (SUSPEND, Phase::Waits) => self.suspend(),
            (SUSPEND, _) => self.pauses = true,
            (_, Phase::Suspended) => self.go_on(),
            _ => self.pauses = false,
        }
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        match offset {
            ERRORSRC => Some(self.errors),
            ENABLE => Some(self.enable),
            PSEL..=0x50C => Some(self.pins[(offset - PSEL) as usize / 4]),
            FREQUENCY => Some(self.frequency),
            RXD_PTR..=0x540 => self.incoming.read(offset - RXD_PTR),
            TXD_PTR..=0x550 => self.outgoing.read(offset - TXD_PTR),
            ADDRESS => Some(self.address),
            _ => None,
        }
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        match offset {
            ERRORSRC => self.errors &= !data,
            ENABLE => {
                self.enable = data & 0xF;
                if !self.is_on() {
                    self.turn_off();
                }
            }
            PSEL..=0x50C => self.pins[(offset - PSEL) as usize / 4] = data,
            FREQUENCY => self.frequency = data,
            RXD_PTR..=0x540 => return self.incoming.write(offset - RXD_PTR, data),
            TXD_PTR..=0x550 => return self.outgoing.write(offset - TXD_PTR, data),
            ADDRESS => self.address = data & 0x7F,
            _ => return None,
        }
        Some(())
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
pub(crate) mod tests;
