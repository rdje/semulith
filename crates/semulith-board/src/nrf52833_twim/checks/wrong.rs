//! Masters that each break one of the contract's obligations, for its negative checks.
use super::super::tests::other::Other;
use super::super::*;
use crate::nrf52_bus::tests::{Bent, Fault, Shape};
use semulith_core::env::AccessWidth::W;

/// A master that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// One of the rules that all devices share is broken.
    Bus(Fault),
    /// The pins of SCL and of SDA are exchanged.
    RegistersExchanged,
    /// The pins are used while the master is off.
    PinsAreAlwaysUsed,
    /// Any value but 0 turns it on.
    AnyValueEnables,
    /// A task works while the master is off.
    TasksWorkAnyway,
    /// A master that is turned off goes on.
    TheTransferOutlivesTheSwitch,
    /// Every pin is in the first port of pins.
    OnePortOfPins,
    /// The pins cannot be changed while the master is on.
    PinsStayWhileItIsOn,
    /// A line without a pin is 0.
    NothingIsZero,
    /// The lowest bit of a byte comes first.
    LowestBitFirst,
    /// The bit behind the address is 1 for a write.
    DirectionInverted,
    /// A new address counts after the START condition too.
    NewAddressAtOnce,
    /// The length of a bit is rounded to the nearest number.
    RoundsTheBit,
    /// A speed that is not in the table is that after a reset.
    TakesTheTableOnly,
    /// SCL is 0 for three quarters of a bit.
    LongZeros,
    /// A new speed counts from the next transfer on.
    SpeedStaysToTheStop,
    /// SDA changes a cycle after SCL has fallen.
    DataChangesWithTheClock,
    /// The lines rest for a whole bit after a STOP condition.
    FreeForABit,
    /// A start takes a cycle.
    StartsAtOnce,
    /// The first byte of a buffer is left out.
    SkipsTheFirstByte,
    /// The master wants more after the last byte that it reads.
    TakesTheLastByte,
    /// `PTR` and `MAXCNT` cannot be written while a buffer is in use.
    NoNewBufferMeanwhile,
    /// `TXSTARTED` and `RXSTARTED` happen with the task.
    StartedWithTheTask,
    /// `LASTTX` happens when the last byte has been sent.
    LastTxAtItsEnd,
    /// `LASTRX` happens when the last byte has arrived.
    LastRxAtItsEnd,
    /// The transfer stops when the buffer is done.
    StopsByItself,
    /// SCL is 1 while the master waits for a task.
    WaitingLetsTheClockGo,
    /// `STOPPED` happens with the task.
    StoppedTooEarly,
    /// A `STOP` while bytes arrive waits for the end of the buffer.
    StopWaitsForTheBuffer,
    /// A `STOP` that comes late makes the STOP condition while the other device sends.
    StopsWithoutANack,
    /// A `STOP` before the START condition calls the transfer off.
    StopCancelsTheStart,
    /// `STOP` has no answer from a master that rests.
    IdleStopsAreSilent,
    /// Of two starts that wait the first one counts.
    TheFirstStartCounts,
    /// There is a STOP condition between two transfers.
    StopsInBetween,
    /// A start that comes with a `STOP` is lost.
    StopForgetsTheStart,
    /// `SUSPENDED` happens with the task.
    SuspendedTooEarly,
    /// `SUSPEND` has an answer from a master that rests.
    IdleSuspendsHappen,
    /// `SUSPEND` does nothing while the master waits.
    WaitingIsNoTransfer,
    /// A `STOP` ends a transfer that is suspended.
    SuspendedOnesStop,
    /// A start does not wait for `RESUME`.
    StartsWhileSuspended,
    /// `RESUME` does not take a `SUSPEND` back.
    ResumeIsForgotten,
    /// Of a `STOP` and a `SUSPEND` the latter counts.
    SuspendsBeforeTheStop,
    /// A NACK is no error.
    NacksAreSilent,
    /// A byte that is refused counts as an address without a device.
    OneErrorForAll,
    /// The bytes behind one that was refused are sent.
    SendsTheRest,
    /// A start that waits is lost with an error.
    ErrorsDropTheStart,
    /// A write sets the errors.
    WritesTheErrors,
    /// The memory misses every second byte.
    SlowMemory,
    /// A byte that was refused is not counted.
    TheRefusedByteIsNotCounted,
    /// `AMOUNT` grows with each byte.
    AmountGrows,
    /// `LASTTX` and `LASTRX` happen with a buffer of no bytes too.
    EmptyBuffersAreLast,
    /// `LIST` does nothing.
    ListsAreIgnored,
    /// `PTR` goes on by as many bytes as were sent.
    ListsGoOnByTheAmount,
    /// Any value but 0 makes a list.
    AnyValueIsAList,
    /// All bytes are read from the memory at the START condition.
    FetchesAllAtOnce,
    /// A byte is in the memory after its answer.
    StoresAfterTheAnswer,
    /// What comes from outside the memory is 0xFF.
    OutsideReadsOnes,
    /// SDA is read when SCL rises.
    ReadsAtTheRise,
    /// The master does not see that SCL is held back.
    DoesNotWaitForTheClock,
    /// SCL is 1 only for a moment after it was held back.
    ShortPulseAfterAStretch,
    /// The master gives up when SDA is 0 where it has sent a 1.
    GivesWay,
    /// The speed outlives a reset.
    ResetKeepsTheSpeed,
}

/// The master behind the bus.
pub type Port = Bent<Odd>;

/// Where the memory is.
pub const RAM: u32 = 0x2000_0000;

#[derive(Clone, PartialEq, Eq)]
pub struct Memory(pub [u8; 256]);

/// The memory as this master sees it.
struct View<'a> {
    memory: &'a mut Memory,
    /// What it reads, if that is not the memory.
    copy: Option<&'a Memory>,
    is_reversed: bool,
    outside: Option<u8>,
}

impl Ram for View<'_> {
    fn get(&mut self, address: u32) -> Option<u8> {
        let from = self.copy.unwrap_or(self.memory);
        let at = address.wrapping_sub(RAM) as usize;
        let byte = from.0.get(at).copied().or(self.outside)?;
        Some(if self.is_reversed {
            byte.reverse_bits()
        } else {
            byte
        })
    }

    fn put(&mut self, address: u32, byte: u8) -> Option<()> {
        let place = self.memory.0.get_mut(address.wrapping_sub(RAM) as usize)?;
        *place = if self.is_reversed {
            byte.reverse_bits()
        } else {
            byte
        };
        Some(())
    }
}

/// The model with one rule broken, beside another device.
pub struct Odd {
    pub master: Master,
    pub memory: Memory,
    pub other: Other,
    wrong: Option<Wrong>,
    /// What the memory was at the START condition, or what it will be after the answer.
    copy: Memory,
    /// The speed at the START condition.
    speed: u32,
    /// The level of SDA when SCL rose.
    level: bool,
    /// Cycles for which SCL has been held back.
    held: u64,
    arrived: u32,
    pointer: u32,
}

const PINS: [u32; 2] = [0, 1];

impl Port {
    /// A master after a reset, alone with a device that answers to 0x29.
    pub fn fresh(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let shape = Shape {
            begins: (STARTTX, |odd: &mut Odd| odd.master.phase != Phase::Rests),
            written: &[
                (ERRORSRC, 0),
                (ENABLE, 0xF),
                (PSEL, u32::MAX),
                (0x50C, u32::MAX),
                (FREQUENCY, u32::MAX),
                (0x534, u32::MAX),
                (0x538, 0xFFFF),
                (0x540, 7),
                (0x544, u32::MAX),
                (0x548, 0xFFFF),
                (0x550, 7),
                (ADDRESS, 0x7F),
            ],
            gaps: &[
                0x004, 0x00C, 0x010, 0x018, 0x024, 0x07C, 0x100, 0x108, 0x120, 0x128, 0x144, 0x154,
                0x158, 0x164, 0x204, 0x2FC, 0x30C, 0x4C0, 0x4C8, 0x4FC, 0x504, 0x510, 0x520, 0x528,
                0x530, 0x554, 0x584, 0x58C, 0xFFC,
            ],
            read_only: &[(0x53C, 0xFFFF), (0x54C, 0xFFFF)],
        };
        let odd = Odd {
            master: Master::new(),
            memory: Memory([0; 256]),
            other: Other::new(0x29),
            wrong,
            copy: Memory([0; 256]),
            speed: 0,
            level: true,
            held: 0,
            arrived: 0,
            pointer: 0,
        };
        Self::new(odd, shape, fault)
    }

    /// One that is on, with SCL at pin 0 and SDA at pin 1, and with the address of the other device.
    pub fn started(wrong: Option<Wrong>) -> Self {
        let mut port = Self::fresh(wrong);
        port.block.master.pins = PINS;
        port.block.master.enable = ON;
        port.block.master.address = 0x29;
        port
    }
}

impl Odd {
    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    pub fn lines(&self) -> [Option<(u32, bool)>; 2] {
        let mut master = self.master.clone();
        if self.is(Wrong::PinsAreAlwaysUsed) {
            master.enable = ON;
        }
        let ports = if self.is(Wrong::OnePortOfPins) {
            32
        } else {
            64
        };
        master
            .lines()
            .map(|line| line.map(|(pin, level)| (pin % ports, level)))
    }

    /// The register of an event is cleared.
    pub fn clears(&mut self, event: u32) {
        let place = crate::nrf52_bus::EVENTS + 4 * u64::from(event);
        self.master.store(place, W, 0).expect("it is a register");
    }

    pub fn reset(&mut self) {
        let frequency = self.master.frequency;
        self.master.reset();
        if self.is(Wrong::ResetKeepsTheSpeed) {
            self.master.frequency = frequency;
        }
    }

    pub fn advance(&mut self, cycles: u64) {
        (0..cycles).for_each(|_| self.cycle());
    }

    fn cycle(&mut self) {
        let before = self.master.clone();
        let memory = self.memory.clone();
        let scl = self.other.scl && self.master.scl();
        let sda = self.other.sda && self.master.sda();
        self.other.sees(scl, sda);
        self.master
            .set_scl(scl || self.is(Wrong::DoesNotWaitForTheClock));
        self.master.set_sda(sda);
        self.prepares(scl, sda);
        let mut view = View {
            copy: (self.wrong == Some(Wrong::FetchesAllAtOnce)).then_some(&self.copy),
            memory: &mut self.memory,
            is_reversed: self.wrong == Some(Wrong::LowestBitFirst),
            outside: (self.wrong == Some(Wrong::OutsideReadsOnes)).then_some(0xFF),
        };
        self.master.advance(1, &mut view);
        (self.master.pins, self.master.frequency) = (before.pins, before.frequency);
        self.passed(&before, memory);
    }

    /// What a wrong master takes for the truth in the cycle that follows.
    fn prepares(&mut self, scl: bool, sda: bool) {
        let master = &mut self.master;
        let is_waiting = master.phase == Phase::Rises;
        let is_rising = is_waiting && scl;
        self.held = if is_waiting && !scl {
            self.held + 1
        } else {
            self.held
        };
        match self.wrong {
            Some(Wrong::NothingIsZero) => {
                for line in [SCL, SDA] {
                    if master.pins[line] >> 31 != 0 {
                        (master.pins[line], master.levels[line]) = (0, false);
                    }
                }
            }
            Some(Wrong::RoundsTheBit) => {
                let speed = u64::from(master.frequency);
                master.frequency = ((1 << 32) / (((1 << 32) + speed / 2) / speed)) as u32;
            }
            Some(Wrong::TakesTheTableOnly)
                if ![0x0198_0000, 0x0400_0000, 0x0640_0000].contains(&master.frequency) =>
            {
                master.frequency = 0x0400_0000;
            }
            Some(Wrong::SpeedStaysToTheStop)
                if !matches!(master.phase, Phase::Rests | Phase::Starts(_)) =>
            {
                master.frequency = self.speed;
            }
            Some(Wrong::ReadsAtTheRise) => {
                if is_rising {
                    self.level = sda;
                }
                master.levels[SDA] = self.level;
            }
            Some(Wrong::StopWaitsForTheBuffer)
                if master.way == Way::Receives && !master.is_address =>
            {
                self.level &= !master.stops;
                master.stops = !self.level && master.incoming.is_done();
            }
            Some(Wrong::StopsWithoutANack)
                if master.stops
                    && !master.is_talking()
                    && master.phase == Phase::Falls(HOLD)
                    && master.step == Step::Bit(0) =>
            {
                master.incoming.end();
                master.takes(Step::Stop);
            }
            _ => {}
        }
    }

    /// What a wrong master does otherwise after a cycle.
    fn passed(&mut self, before: &Master, memory: Memory) {
        let new = self.master.signals.kept() & !before.signals.kept();
        let is_new = |event: u32| new >> event & 1 != 0;
        let errors = self.master.errors & !before.errors;
        let master = &mut self.master;
        let has_begun =
            matches!(master.phase, Phase::Begins(_)) && !matches!(before.phase, Phase::Begins(_));
        let has_fallen = master.phase == Phase::Falls(HOLD);
        let waits_now = master.phase == Phase::Waits && before.phase != Phase::Waits;
        let quarter = master.bit() / 4;
        let is_talking = master.is_talking();
        match (self.wrong, &mut master.phase) {
            (Some(Wrong::LowestBitFirst), _) if has_begun => {
                master.byte = master.byte.reverse_bits()
            }
            (Some(Wrong::DirectionInverted), _) if has_begun => master.byte ^= 1,
            (Some(Wrong::NewAddressAtOnce), Phase::Begins(_)) => {
                master.byte = (master.address << 1) as u8 | master.byte & 1;
            }
            (Some(Wrong::LongZeros), Phase::Low(left))
                if matches!(before.phase, Phase::Falls(_)) =>
            {
                *left += quarter;
            }
            (Some(Wrong::LongZeros), Phase::High(left)) if before.phase == Phase::Rises => {
                *left -= quarter;
            }
            (Some(Wrong::SpeedStaysToTheStop), _) if has_begun => self.speed = before.frequency,
            (Some(Wrong::DataChangesWithTheClock), Phase::Falls(left)) if *left == HOLD => {
                *left = 1
            }
            (Some(Wrong::FreeForABit), Phase::Starts(left)) if is_new(STOPPED) => {
                *left = 4 * quarter
            }
            (Some(Wrong::SkipsTheFirstByte), _) if has_begun && master.way == Way::Sends => {
                master.outgoing.get(&mut View {
                    memory: &mut self.memory,
                    copy: None,
                    is_reversed: false,
                    outside: None,
                });
            }
            (Some(Wrong::TakesTheLastByte), Phase::Low(_))
                if !is_talking && master.step == Step::Bit(ANSWER) =>
            {
                master.drives[SDA] = false;
            }
            (Some(Wrong::StartedWithTheTask), _) if has_begun => {
                self.clears(TXSTARTED);
                self.clears(RXSTARTED);
            }
            (Some(Wrong::LastTxAtItsEnd), _) => {
                if is_new(LASTTX) {
                    self.clears(LASTTX);
                } else if before.outgoing.is_open() && !master.outgoing.is_open() {
                    master.happen(LASTTX);
                }
            }
            (Some(Wrong::LastRxAtItsEnd), _) => {
                if is_new(LASTRX) {
                    self.clears(LASTRX);
                } else if before.incoming.is_open() && !master.incoming.is_open() {
                    master.happen(LASTRX);
                }
            }
            (Some(Wrong::StopsByItself), _) if waits_now => master.takes(Step::Stop),
            (Some(Wrong::WaitingLetsTheClockGo), Phase::Waits) => master.drives[SCL] = true,
            (Some(Wrong::StopsInBetween), _) if has_fallen && master.step == Step::Restart => {
                master.step = Step::Stop;
            }
            (Some(Wrong::StopForgetsTheStart), phase) if is_new(STOPPED) => {
                *phase = Phase::Rests;
                master.next = None;
            }
            (Some(Wrong::SuspendsBeforeTheStop), _)
                if has_fallen && master.step == Step::Stop && before.pauses =>
            {
                master.suspend();
            }
            (Some(Wrong::NacksAreSilent), _) if errors != 0 => {
                master.errors = before.errors;
                self.clears(ERROR);
            }
            (Some(Wrong::OneErrorForAll), _) if errors & REFUSED != 0 => {
                master.errors = before.errors | NO_DEVICE;
            }
            (Some(Wrong::SendsTheRest), _)
                if errors & REFUSED != 0 && !before.outgoing.is_done() =>
            {
                master.outgoing = before.outgoing;
                master.takes(Step::Bit(0));
            }
            (Some(Wrong::ErrorsDropTheStart), phase) if errors != 0 && has_fallen => {
                *phase = Phase::Waits;
                master.next = None;
            }
            (Some(Wrong::SlowMemory), _) if memory != self.memory => {
                self.arrived += 1;
                if self.arrived.is_multiple_of(2) {
                    master.errors |= 1;
                    master.happen(ERROR);
                }
            }
            (Some(Wrong::EmptyBuffersAreLast), _)
                if waits_now && before.is_address && errors == 0 =>
            {
                let event = if master.way == Way::Sends {
                    LASTTX
                } else {
                    LASTRX
                };
                master.happen(event);
            }
            (Some(Wrong::ListsGoOnByTheAmount), _) => {
                if has_begun {
                    self.pointer = before.outgoing.read(0).expect("it is a register");
                    master.outgoing.write(0, self.pointer);
                } else if before.outgoing.is_open() && !master.outgoing.is_open() {
                    let amount = master.outgoing.read(8).expect("it is a register");
                    master.outgoing.write(0, self.pointer + amount);
                }
            }
            (Some(Wrong::FetchesAllAtOnce), _) if has_begun => self.copy = memory,
            (Some(Wrong::StoresAfterTheAnswer), _) => {
                if memory != self.memory {
                    self.copy = std::mem::replace(&mut self.memory, memory);
                    self.arrived = 1;
                } else if self.arrived == 1 && has_fallen && master.step != Step::Bit(ANSWER) {
                    self.arrived = 0;
                    self.memory = self.copy.clone();
                }
            }
            (Some(Wrong::ShortPulseAfterAStretch), Phase::High(left)) if self.held > 0 => {
                (*left, self.held) = (4, 0);
            }
            (Some(Wrong::GivesWay), Phase::High(_))
                if is_talking
                    && master.step != Step::Bit(ANSWER)
                    && master.drives[SDA]
                    && !master.levels[SDA] =>
            {
                master.turn_off();
            }
            _ => {}
        }
    }
}

impl Block for Odd {
    fn kind(&self) -> &'static Kind {
        self.master.kind()
    }

    fn signals(&mut self) -> &mut Signals {
        self.master.signals()
    }

    fn start(&mut self, task: u32) {
        let master = &mut self.master;
        let is_start = matches!(task, STARTRX | STARTTX);
        match (self.wrong, task, master.phase) {
            (Some(Wrong::TasksWorkAnyway), ..) if !master.is_on() => {
                let enable = std::mem::replace(&mut master.enable, ON);
                master.start(task);
                master.enable = enable;
                return;
            }
            (Some(Wrong::StartedWithTheTask), STARTTX, _) => master.happen(TXSTARTED),
            (Some(Wrong::StartedWithTheTask), STARTRX, _) => master.happen(RXSTARTED),
            (Some(Wrong::StoppedTooEarly), STOP, _) => master.happen(STOPPED),
            (Some(Wrong::StopCancelsTheStart), STOP, Phase::Starts(_)) => {
                (master.phase, master.next) = (Phase::Rests, None);
            }
            (Some(Wrong::IdleStopsAreSilent), STOP, Phase::Rests)
            | (Some(Wrong::WaitingIsNoTransfer), SUSPEND, Phase::Waits) => return,
            (Some(Wrong::TheFirstStartCounts), ..) if is_start && master.next.is_some() => return,
            (Some(Wrong::SuspendedTooEarly), SUSPEND, _)
            | (Some(Wrong::IdleSuspendsHappen), SUSPEND, Phase::Rests) => master.happen(SUSPENDED),
            (Some(Wrong::SuspendedOnesStop), STOP, Phase::Suspended) => master.takes(Step::Stop),
            (Some(Wrong::ResumeIsForgotten), RESUME, phase) if phase != Phase::Suspended => return,
            _ => {}
        }
        master.start(task);
        match (self.wrong, &mut master.phase) {
            (Some(Wrong::StartsAtOnce), Phase::Starts(left)) => *left = 1,
            (Some(Wrong::StartsWhileSuspended), Phase::Suspended) if is_start => {
                master.takes(Step::Restart);
            }
            _ => {}
        }
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        let errors = self.master.errors;
        match (self.wrong, offset) {
            (Some(Wrong::RegistersExchanged), PSEL) => self.master.read(0x50C),
            (Some(Wrong::RegistersExchanged), 0x50C) => self.master.read(PSEL),
            (Some(Wrong::TheRefusedByteIsNotCounted), 0x54C) if errors & REFUSED != 0 => {
                Some(self.master.read(offset)? - 1)
            }
            (Some(Wrong::AmountGrows), 0x53C | 0x54C) => {
                let mut master = self.master.clone();
                master.outgoing.end();
                master.incoming.end();
                master.read(offset)
            }
            _ => self.master.read(offset),
        }
    }

    fn write(&mut self, offset: u64, mut data: u32) -> Option<()> {
        let master = &mut self.master;
        match (self.wrong, offset) {
            (Some(Wrong::AnyValueEnables), ENABLE) if data & 0xF != 0 => data = ON,
            (Some(Wrong::TheTransferOutlivesTheSwitch), ENABLE) => {
                master.enable = data & 0xF;
                return Some(());
            }
            (Some(Wrong::PinsStayWhileItIsOn), PSEL..=0x50C) if master.is_on() => return Some(()),
            (Some(Wrong::NoNewBufferMeanwhile), 0x544 | 0x548) if master.outgoing.is_open() => {
                return Some(());
            }
            (Some(Wrong::WritesTheErrors), ERRORSRC) => {
                master.errors = data & 7;
                return Some(());
            }
            (Some(Wrong::ListsAreIgnored), 0x540 | 0x550) => data = 0,
            (Some(Wrong::AnyValueIsAList), 0x540 | 0x550) if data & 7 != 0 => data = 1,
            _ => {}
        }
        master.write(offset, data)
    }
}
