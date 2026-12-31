//! Masters that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::nrf52_bus::tests::{Bent, Fault, Shape};
use crate::nrf52_bus::{EVENTS, SHORTS};
use semulith_core::env::AccessWidth::W;

/// A master that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// One of the rules that all devices share is broken.
    Bus(Fault),
    /// The registers for the pins of SCK and of MOSI are exchanged.
    RegistersExchanged,
    /// The first three masters can do what the fourth can.
    AllCanAll,
    /// They have no registers for what they cannot do.
    LessHasNoRegisters,
    /// The pins are used while the master is off.
    PinsAreAlwaysUsed,
    /// Any value but 0 turns it on.
    AnyValueTurnsOn,
    /// A start while the master is off counts when it is turned on.
    TasksWaitForTheSwitch,
    /// A master that is turned off goes on.
    TransactionOutlivesTheSwitch,
    /// Every pin is in the first port of pins.
    OnePortOfPins,
    /// The pins cannot be changed while the master is on.
    PinsWaitForTheSwitch,
    /// Without a pin for MISO every bit is 1.
    InputFloatsHigh,
    /// What goes out comes from the buffer for what comes in, and the other way round.
    BuffersExchanged,
    /// New values for a buffer count at once.
    BuffersAreLive,
    /// `STARTED` happens with the first bit.
    StartedComesWithTheFirstBit,
    /// The first bit comes a cycle after the start.
    StartsAtOnce,
    /// The other end of a byte goes first.
    OrderIsTurned,
    /// SCK is 1 where it should be 0.
    PolarityIsTurned,
    /// MOSI changes at the edge at which the other side reads.
    PhaseIsTurned,
    /// A bit takes twice as long as the speed says.
    BitsAreTwiceAsLong,
    /// The two high rates are 8 Mbps.
    FastRatesAreSlow,
    /// A speed that is not in the table is the first one there.
    OtherRatesAreTheFirst,
    /// Another speed or mode counts from the next byte on.
    ChangesWaitForTheByte,
    /// There is a pause between two bytes.
    BytesHaveAPause,
    /// MOSI keeps its level after a byte.
    MosiKeepsTheLastBit,
    /// 0 goes out for the bytes that are missing.
    FillerIsZero,
    /// What comes in behind the end of the buffer is stored too.
    SurplusIsStored,
    /// `ENDTX` waits for the end of the transaction.
    EndTxComesWithTheEnd,
    /// `ENDRX` happens for each byte.
    EndRxComesWithEachByte,
    /// The two events happen with the last edge of SCK.
    EndsComeWithTheLastEdge,
    /// `END` happens with the first one of them.
    EndComesWithTheFirst,
    /// `AMOUNT` has the size of the buffer.
    AmountIsTheSize,
    /// `AMOUNT` counts during a transaction.
    AmountGrows,
    /// A buffer of no bytes has no event.
    EmptyBuffersNeverEnd,
    /// A stop does not wait for the end of the byte.
    StopCutsTheByte,
    /// A stop has no `ENDTX` and no `ENDRX`.
    StopsWithoutTheEnds,
    /// A stop has no `END`.
    StopHasNoEnd,
    /// `STOPPED` does not happen without a transaction.
    IdleStopIsSilent,
    /// A start after a stop is forgotten.
    StopSwallowsTheStart,
    /// The shortcut begins another transaction after a stop.
    ShortcutOutlivesTheStop,
    /// A start during a transaction is forgotten.
    SecondStartIsLost,
    /// `SUSPEND` does nothing.
    SuspendIsIgnored,
    /// `RESUME` begins with the first byte again.
    ResumeBeginsAgain,
    /// A `SUSPEND` counts though `RESUME` came before the end of the byte.
    SuspendCannotBeTakenBack,
    /// A `SUSPEND` in the last byte holds the end of the transaction back.
    SuspendHoldsTheEnd,
    /// One without a transaction counts in the next.
    SuspendWaitsForAStart,
    /// A transaction that is suspended has to go on before it can end.
    StopWaitsForResume,
    /// The first three masters read MISO late.
    LessReadsLate,
    /// The fourth reads it at the edge.
    DelayIsIgnored,
    /// CSN is active from the first bit on.
    CsnComesWithTheFirstBit,
    /// `END` happens before CSN goes back.
    EndIgnoresCsn,
    /// CSN is 1 where it should be 0.
    CsnIsTurned,
    /// CSN changes with the first bit and with the last.
    DurationIsIgnored,
    /// CSN stays for a microsecond after the last bit.
    CsnStaysAMicrosecond,
    /// DCX is 1 where it should be 0.
    CommandsAreHigh,
    /// With 15 in `DCXCNT` 15 bytes are commands.
    FifteenAreCounted,
    /// DCX is 0 while no byte is on its way.
    DcxRestsLow,
    /// `DCXCNT` counts from the next transaction on.
    CommandsAreReadAtTheStart,
    /// The memory is too slow for each byte.
    EveryByteStalls,
    /// `LIST` does nothing.
    ListsAreIgnored,
    /// `PTR` goes on at the end, by as many bytes as there were.
    ListsGoOnByTheAmount,
    /// 2 and 3 in `LIST` are like 1.
    AnyValueIsAList,
    /// All bytes are read from the memory at the start.
    FetchesAllAtOnce,
    /// They are stored when the buffer is full.
    StoresAtTheEnd,
    /// The speed outlives a reset.
    ResetKeepsTheSpeed,
    /// A buffer that leaves the memory goes on at its beginning.
    OutsideWrapsAround,
}

/// The master behind the bus.
pub type Port = Bent<Odd>;

/// Where the memory is.
pub const RAM: u32 = 0x2000_0000;

/// The memory as this master sees it.
#[derive(Clone, PartialEq, Eq)]
pub struct Memory {
    pub bytes: [u8; 256],
    wraps: bool,
    /// What it reads, if that is not the memory.
    copy: Option<[u8; 256]>,
    /// What waits for the end of the buffer, if it does.
    waits: Option<Vec<(usize, u8)>>,
}

impl Memory {
    fn at(&self, address: u32) -> Option<usize> {
        let at = address.wrapping_sub(RAM) as usize;
        let at = if self.wraps { at % 256 } else { at };
        (at < 256).then_some(at)
    }
}

impl Ram for Memory {
    fn get(&mut self, address: u32) -> Option<u8> {
        let at = self.at(address)?;
        Some(self.copy.unwrap_or(self.bytes)[at])
    }

    fn put(&mut self, address: u32, byte: u8) -> Option<()> {
        let at = self.at(address)?;
        match &mut self.waits {
            Some(list) => list.push((at, byte)),
            None => self.bytes[at] = byte,
        }
        Some(())
    }
}

/// The device at the other end, in the mode that the program has given the master.
#[derive(Clone, Debug, Default)]
pub struct Other {
    /// What it answers, bit for bit.
    gives: Vec<bool>,
    /// What it has heard.
    pub heard: Vec<bool>,
    /// MOSI has changed at an edge at which it reads.
    pub is_unsure: bool,
    /// Edges of SCK.
    edges: usize,
}

/// The model with one rule broken, beside another device.
pub struct Odd {
    pub master: Master,
    pub memory: Memory,
    pub other: Other,
    /// The only cycle in which MISO is 1, if the other device does not give it.
    pub pulse: Option<u64>,
    /// Cycles since the examination has begun.
    time: u64,
    wrong: Option<Wrong>,
    lines: [Option<(u32, bool)>; 4],
    /// The speed, the mode and the number of commands that are in use.
    held: [u32; 3],
    mosi: bool,
    /// A task has come before its time.
    early: Option<u32>,
    pointer: u32,
}

/// The number of each pin: SCK, MOSI, MISO, CSN and DCX.
pub const PINS: [u32; 5] = [0, 1, 2, 3, 4];
/// The speed of most examinations: a bit has 16 cycles.
pub const M4: u32 = 0x4000_0000;

impl Port {
    fn of(can: Can, wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let shape = Shape {
            begins: (START, |odd: &mut Odd| odd.master.phase != Phase::Rests),
            written: &[
                (STALLSTAT, 3),
                (ENABLE, 0xF),
                (PSEL, u32::MAX),
                (PSEL + 4, u32::MAX),
                (PSEL + 8, u32::MAX),
                (PSEL + 12, u32::MAX),
                (FREQUENCY, u32::MAX),
                (RXD_PTR, u32::MAX),
                (RXD_PTR + 4, 0xFFFF),
                (RXD_PTR + 12, 3),
                (TXD_PTR, u32::MAX),
                (TXD_PTR + 4, 0xFFFF),
                (TXD_PTR + 12, 3),
                (CONFIG, 7),
                (RXDELAY, 7),
                (CSNDUR, 0xFF),
                (CSNPOL, 1),
                (PSELDCX, u32::MAX),
                (DCXCNT, 0xF),
                (ORC, 0xFF),
            ],
            gaps: &[
                0x000, 0x00C, 0x018, 0x024, 0x07C, 0x100, 0x108, 0x10C, 0x114, 0x11C, 0x124, 0x148,
                0x150, 0x204, 0x2FC, 0x300, 0x30C, 0x3FC, 0x404, 0x4FC, 0x504, 0x518, 0x520, 0x528,
                0x530, 0x558, 0x55C, 0x574, 0x5BC, 0x5C4, 0xFFC,
            ],
            read_only: &[(RXD_PTR + 8, 0xFFFF), (TXD_PTR + 8, 0xFFFF)],
        };
        let can = if wrong == Some(Wrong::AllCanAll) {
            Can::All
        } else {
            can
        };
        let mut odd = Odd {
            master: Master::new(can),
            memory: Memory {
                bytes: [0; 256],
                wraps: wrong == Some(Wrong::OutsideWrapsAround),
                copy: None,
                waits: (wrong == Some(Wrong::StoresAtTheEnd)).then(Vec::new),
            },
            other: Other::default(),
            pulse: None,
            time: 0,
            wrong,
            lines: [None; 4],
            held: [0; 3],
            mosi: false,
            early: None,
            pointer: 0,
        };
        odd.master.config = odd.turned();
        Self::new(odd, shape, fault)
    }

    /// The fourth master after a reset, with another device.
    pub fn fresh(wrong: Option<Wrong>) -> Self {
        Self::of(Can::All, wrong)
    }

    /// One that is on and has its pins, at 4 Mbps.
    pub fn started(wrong: Option<Wrong>) -> Self {
        Self::fresh(wrong).ready()
    }

    /// One of the first three masters, which is on and has its pins, at 4 Mbps.
    pub fn less(wrong: Option<Wrong>) -> Self {
        Self::of(Can::Less, wrong).ready()
    }

    fn ready(mut self) -> Self {
        let master = &mut self.block.master;
        (master.pins, master.enable, master.frequency) = (PINS, ON, M4);
        self.block.lines = self.block.outputs();
        self
    }
}

impl Odd {
    /// Which bit of `CONFIG` this master takes for its opposite.
    fn turned(&self) -> u32 {
        match self.wrong {
            Some(Wrong::OrderIsTurned) => ORDER,
            Some(Wrong::PhaseIsTurned) => CPHA,
            Some(Wrong::PolarityIsTurned) => CPOL,
            _ => 0,
        }
    }

    /// The pins and their levels: SCK, MOSI, CSN and DCX.
    pub fn outputs(&self) -> [Option<(u32, bool)>; 4] {
        let mut master = self.master.clone();
        let is_byte = matches!(master.phase, Phase::Half(..));
        if self.wrong == Some(Wrong::PinsAreAlwaysUsed) {
            master.enable = ON;
        }
        if self.wrong == Some(Wrong::ChangesWaitForTheByte) && is_byte {
            master.config = self.held[1];
        }
        let mut lines = master.outputs();
        let port = if self.wrong == Some(Wrong::OnePortOfPins) {
            32
        } else {
            64
        };
        for (which, line) in lines.iter_mut().enumerate() {
            let Some((pin, level)) = line else { continue };
            *pin %= port;
            match (self.wrong, which) {
                (Some(Wrong::MosiKeepsTheLastBit), 1) if !is_byte => *level = self.mosi,
                (Some(Wrong::CsnComesWithTheFirstBit), 2)
                    if matches!(master.phase, Phase::Starts(_)) && master.begun == 0 =>
                {
                    *level = !master.csn_is_high;
                }
                (Some(Wrong::CsnIsTurned), 2) => *level = !*level,
                (Some(Wrong::CommandsAreHigh), 3) if is_byte => *level = !*level,
                (Some(Wrong::DcxRestsLow), 3) if !is_byte => *level = false,
                _ => {}
            }
        }
        lines
    }

    pub fn input(&self) -> Option<u32> {
        let port = if self.wrong == Some(Wrong::OnePortOfPins) {
            32
        } else {
            64
        };
        self.master.input().map(|pin| pin % port)
    }

    /// The other device is ready for a new transaction, and will answer with these bits.
    pub fn meets(&mut self, gives: Vec<bool>) {
        self.other = Other {
            gives,
            ..Other::default()
        };
        self.lines = self.outputs();
        self.time = 0;
    }

    /// The register of an event is cleared.
    pub fn clears(&mut self, event: u32) {
        let place = EVENTS + 4 * u64::from(event);
        self.master.store(place, W, 0).expect("it is a register");
    }

    pub fn reset(&mut self) {
        let frequency = self.master.frequency;
        self.master.reset();
        self.master.config = self.turned();
        if self.wrong == Some(Wrong::ResetKeepsTheSpeed) {
            self.master.frequency = frequency;
        }
    }

    pub fn advance(&mut self, cycles: u64) {
        (0..cycles).for_each(|_| self.cycle());
    }

    fn cycle(&mut self) {
        self.listens();
        let before = self.master.clone();
        let is_last_cycle = matches!(before.phase, Phase::Half(15, 1));
        let is_done = before.outgoing.is_done() && before.incoming.is_done();
        if self.wrong == Some(Wrong::SuspendHoldsTheEnd)
            && before.is_suspending
            && is_last_cycle
            && is_done
        {
            return;
        }
        let memory = self.memory.bytes;
        self.runs(|master, memory| master.advance(1, memory));
        self.passed(&before, memory);
        if let (Phase::Half(..), Some((_, level))) = (self.master.phase, self.master.outputs()[1]) {
            self.mosi = level;
        }
    }

    /// The other device sees the lines, and gives its level for the next cycle.
    fn listens(&mut self) {
        let lines = self.outputs();
        let level = |line: Option<(u32, bool)>| line.is_some_and(|(_, level)| level);
        let is_late = (self.master.config ^ self.turned()) & CPHA != 0;
        if level(lines[0]) != level(self.lines[0]) {
            self.other.edges += 1;
            if self.other.edges.is_multiple_of(2) == is_late {
                self.other.heard.push(level(lines[1]));
                self.other.is_unsure |= level(lines[1]) != level(self.lines[1]);
            }
        }
        self.lines = lines;
        let bit = self.other.edges.saturating_sub(is_late.into()) / 2;
        let given = self.other.gives.get(bit).copied().unwrap_or(false);
        let miso = self.pulse.map_or(given, |pulse| pulse == self.time);
        self.time += 1;
        self.master.set_miso(miso);
    }

    /// The master does something, and takes other values for those in its registers.
    fn runs(&mut self, act: impl FnOnce(&mut Master, &mut Memory)) {
        let master = &mut self.master;
        let (can, pins, miso) = (master.can, master.pins, master.miso);
        let numbers = [
            master.frequency,
            master.config,
            master.delay,
            master.gap,
            master.commands,
        ];
        let filler = master.filler;
        let table = [512, 256, 128, 64, 32, 16, 8].map(|bit| ((1_u64 << 34) / bit) as u32);
        let fast = [M16.0, M32.0];
        let is_byte = matches!(master.phase, Phase::Half(half, left) if half < 15 || left > 1);
        match self.wrong {
            Some(Wrong::InputFloatsHigh) if pins[MISO] >> 31 != 0 => {
                (master.pins[MISO], master.miso) = (0, true);
            }
            Some(Wrong::BitsAreTwiceAsLong) => master.frequency /= 2,
            Some(Wrong::FastRatesAreSlow) if fast.contains(&master.frequency) => {
                master.frequency = 0x8000_0000;
            }
            Some(Wrong::OtherRatesAreTheFirst)
                if !table.contains(&master.frequency)
                    && (can == Can::Less || !fast.contains(&master.frequency)) =>
            {
                master.frequency = 0x0200_0000;
            }
            Some(Wrong::ChangesWaitForTheByte) if is_byte => {
                [master.frequency, master.config, _] = self.held;
            }
            Some(Wrong::FillerIsZero) => master.filler = 0,
            Some(Wrong::LessReadsLate) => master.can = Can::All,
            Some(Wrong::DelayIsIgnored) => master.delay = 0,
            Some(Wrong::DurationIsIgnored) => master.gap = 0,
            Some(Wrong::CommandsAreReadAtTheStart) => master.commands = self.held[2],
            _ => {}
        }
        act(master, &mut self.memory);
        (master.can, master.pins, master.miso) = (can, pins, miso);
        [
            master.frequency,
            master.config,
            master.delay,
            master.gap,
            master.commands,
        ] = numbers;
        master.filler = filler;
    }

    /// What a wrong master does otherwise after a cycle or a task.
    fn passed(&mut self, before: &Master, memory: [u8; 256]) {
        let new = self.master.signals.kept() & !before.signals.kept();
        let is_new = |event: u32| new >> event & 1 != 0;
        let has_begun = is_new(STARTED);
        let is_first = self.master.begun != before.begun && self.master.phase != before.phase;
        let master = &mut self.master;
        if is_first {
            (self.held[0], self.held[1]) = (master.frequency, master.config);
        }
        let was_open = [&before.incoming, &before.outgoing].map(|buffer| buffer.is_open());
        let is_open = [&master.incoming, &master.outgoing].map(|buffer| buffer.is_open());
        let amount = |master: &Master, which: usize| {
            [&master.incoming, &master.outgoing][which].read(dma::AMOUNT)
        };
        match (self.wrong, &mut master.phase) {
            (Some(Wrong::StartedComesWithTheFirstBit), _) => {
                if has_begun {
                    self.clears(STARTED);
                } else if is_first && master.begun == 1 {
                    master.happen(STARTED);
                }
            }
            (Some(Wrong::StartsAtOnce), Phase::Starts(left)) if has_begun => *left = 1,
            (Some(Wrong::BytesHaveAPause), Phase::Half(0, left))
                if is_first && master.begun > 1 =>
            {
                *left += 8;
            }
            (Some(Wrong::EndTxComesWithTheEnd), _) => {
                if is_new(ENDTX) && !is_new(END) {
                    self.clears(ENDTX);
                } else if is_new(END) {
                    master.happen(ENDTX);
                }
            }
            (Some(Wrong::EndRxComesWithEachByte), _) if memory != self.memory.bytes => {
                master.happen(ENDRX);
            }
            (Some(Wrong::EndsComeWithTheLastEdge), Phase::Half(15, _))
                if !matches!(before.phase, Phase::Half(15, _)) =>
            {
                if master.outgoing.is_done() {
                    master.happen(ENDTX);
                }
                if master.incoming.is_open() && master.begun == 1 {
                    master.happen(ENDRX);
                }
            }
            (Some(Wrong::EndComesWithTheFirst), _) if is_new(ENDTX) != is_new(ENDRX) => {
                master.happen(END);
            }
            (Some(Wrong::EmptyBuffersNeverEnd), _) => {
                for (which, event) in [(0, ENDRX), (1, ENDTX)] {
                    if is_new(event) && amount(&self.master, which) == Some(0) {
                        self.clears(event);
                    }
                }
            }
            (Some(Wrong::StopsWithoutTheEnds), _) if before.is_stopping => {
                for (buffer, event) in [(before.incoming, ENDRX), (before.outgoing, ENDTX)] {
                    if is_new(event) && !buffer.is_done() {
                        self.clears(event);
                    }
                }
            }
            (Some(Wrong::StopHasNoEnd), _) if before.is_stopping && is_new(END) => {
                self.clears(END);
            }
            (Some(Wrong::ShortcutOutlivesTheStop), _) if is_new(STOPPED) && before.is_stopping => {
                master.next = master.load(SHORTS, W) != Ok(0);
            }
            (Some(Wrong::EndIgnoresCsn), Phase::Closes(_))
                if !matches!(before.phase, Phase::Closes(_)) =>
            {
                master.happen(END);
            }
            (Some(Wrong::CsnStaysAMicrosecond), Phase::Closes(left))
                if !matches!(before.phase, Phase::Closes(_)) =>
            {
                *left = 64;
            }
            (Some(Wrong::FifteenAreCounted), _) if master.begun > 15 => master.is_command = false,
            (Some(Wrong::EveryByteStalls), _) if is_first => master.stall = 3,
            (Some(Wrong::ListsGoOnByTheAmount), _) => {
                if has_begun {
                    self.pointer = before.outgoing.read(dma::PTR).expect("it is a register");
                    master.outgoing.write(dma::PTR, self.pointer);
                } else if was_open[1] && !is_open[1] {
                    let amount = amount(master, 1).expect("it is a register");
                    master.outgoing.write(dma::PTR, self.pointer + amount);
                }
            }
            (Some(Wrong::FetchesAllAtOnce), _) if has_begun => self.memory.copy = Some(memory),
            (Some(Wrong::StoresAtTheEnd), _) if is_new(ENDRX) => {
                let list = self.memory.waits.as_mut().expect("this one has a list");
                for (at, byte) in list.drain(..) {
                    self.memory.bytes[at] = byte;
                }
            }
            _ => {}
        }
        if has_begun {
            self.held[2] = self.master.commands;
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
        let before = self.master.clone();
        let rests = before.phase == Phase::Rests;
        let master = &mut self.master;
        match (self.wrong, task) {
            (Some(Wrong::TasksWaitForTheSwitch), START) if !master.is_on() => {
                self.early = Some(START);
            }
            (Some(Wrong::SuspendWaitsForAStart), SUSPEND) if rests => self.early = Some(SUSPEND),
            (Some(Wrong::SurplusIsStored), START) => {
                let sizes =
                    [&master.incoming, &master.outgoing].map(|buffer| buffer.read(dma::MAXCNT));
                let [Some(size), Some(other)] = sizes else {
                    return;
                };
                master.incoming.write(dma::MAXCNT, size.max(other));
                master.start(START);
                self.master.incoming.write(dma::MAXCNT, size);
                return;
            }
            (Some(Wrong::StopCutsTheByte), STOP) if matches!(master.phase, Phase::Half(..)) => {
                (master.phase, master.reads) = (Phase::Half(15, 1), 0);
            }
            (Some(Wrong::IdleStopIsSilent), STOP) if rests => return,
            (Some(Wrong::StopSwallowsTheStart), START) if master.is_stopping => return,
            (Some(Wrong::SecondStartIsLost), START) if !rests => return,
            (Some(Wrong::SuspendIsIgnored), SUSPEND) => return,
            (Some(Wrong::ResumeBeginsAgain), RESUME) if master.phase == Phase::Suspended => {
                master.outgoing.begin();
            }
            (Some(Wrong::SuspendCannotBeTakenBack), RESUME) if master.phase != Phase::Suspended => {
                return;
            }
            (Some(Wrong::StopWaitsForResume), STOP) if master.phase == Phase::Suspended => {
                master.is_stopping = true;
                return;
            }
            _ => {}
        }
        self.runs(|master, _| master.start(task));
        let memory = self.memory.bytes;
        self.passed(&before, memory);
        if self.wrong == Some(Wrong::SuspendWaitsForAStart) && task == START {
            self.master.is_suspending |= self.early.take().is_some();
        }
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        let turned = self.turned();
        let master = &mut self.master;
        let is_extra = matches!(offset, 0x514 | RXDELAY..=DCXCNT);
        match (self.wrong, offset) {
            (Some(Wrong::RegistersExchanged), PSEL) => master.read(PSEL + 4),
            (Some(Wrong::RegistersExchanged), 0x50C) => master.read(PSEL),
            (Some(Wrong::LessHasNoRegisters), _) if master.can == Can::Less && is_extra => Some(0),
            (Some(Wrong::AmountIsTheSize), 0x53C | 0x54C) => master.read(offset - 4),
            (Some(Wrong::AmountGrows), 0x53C | 0x54C) => {
                let mut master = master.clone();
                master.outgoing.end();
                master.incoming.end();
                master.read(offset)
            }
            (_, CONFIG) => Some(master.read(offset)? ^ turned),
            _ => master.read(offset),
        }
    }

    fn write(&mut self, offset: u64, mut data: u32) -> Option<()> {
        let turned = self.turned();
        let master = &mut self.master;
        let mut place = offset;
        match (self.wrong, offset) {
            (Some(Wrong::RegistersExchanged), PSEL | 0x50C) => place = offset ^ PSEL ^ 0x50C,
            (Some(Wrong::BuffersExchanged), RXD_PTR | TXD_PTR) => {
                place = offset ^ RXD_PTR ^ TXD_PTR
            }
            (Some(Wrong::AnyValueTurnsOn), ENABLE) if data & 0xF != 0 => data = ON,
            (Some(Wrong::TransactionOutlivesTheSwitch), ENABLE) => {
                master.enable = data & 0xF;
                return Some(());
            }
            (Some(Wrong::PinsWaitForTheSwitch), PSEL..=0x514 | PSELDCX) if master.is_on() => {
                return Some(());
            }
            (Some(Wrong::ListsAreIgnored), 0x540 | 0x550) => data = 0,
            (Some(Wrong::AnyValueIsAList), 0x540 | 0x550) => data = u32::from(data & 3 != 0),
            (_, CONFIG) => data ^= turned,
            _ => {}
        }
        master.write(place, data)?;
        if self.wrong == Some(Wrong::BuffersAreLive) && master.phase != Phase::Rests {
            match offset {
                RXD_PTR | 0x538 => master.incoming.begin(),
                TXD_PTR | 0x548 => master.outgoing.begin(),
                _ => {}
            }
        }
        if self.wrong == Some(Wrong::TasksWaitForTheSwitch) && offset == ENABLE && data == ON {
            if let Some(task) = self.early.take() {
                self.start(task);
            }
        }
        Some(())
    }
}
