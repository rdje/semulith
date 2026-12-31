//! Radios that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::nrf52_bus::tests::{Bent, Fault, Shape};
use crate::nrf52_bus::EVENTS;
use semulith_core::env::AccessWidth::W;

/// A radio that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// One of the rules that all devices share is broken.
    Bus(Fault),
    /// The registers for the two bases are exchanged.
    RegistersExchanged,
    /// The registers keep their values while the radio has no power.
    PowerKeepsTheRegisters,
    /// A task works without power.
    TasksNeedNoPower,
    /// `STATE` has the same numbers for a transmitter as for a receiver.
    StateHasOneSide,
    /// `TXEN` turns the receiver on.
    TransmitterListens,
    /// `RXEN` turns the transmitter on.
    ReceiverTransmits,
    /// A receiver has to be turned off before it can become a transmitter.
    ReceiverStaysOne,
    /// `TXREADY` and `RXREADY` happen on both sides.
    BothSidesAreReady,
    /// The fast ramp-up takes as long as the other one.
    RampIsNeverFast,
    /// The radio has to be turned off and on before another packet.
    StartWorksOnce,
    /// There is a microsecond between a start and the first bit.
    FirstBitComesLate,
    /// A start during the ramp-up counts when the radio is ready.
    StartWaitsForReady,
    /// A packet cannot be stopped.
    StopIsIgnored,
    /// A packet that is stopped has an `END`.
    StopHasAnEnd,
    /// `DISABLE` waits for the end of the packet.
    DisableWaitsForThePacket,
    /// A transmitter is off at once.
    DisableTakesNoTime,
    /// `DISABLED` does not happen if the radio is off already.
    IdleDisableIsSilent,
    /// A transmitter sends nothing between two packets.
    IdleIsSilent,
    /// A transmitter that ramps up sends.
    RampUpIsHeard,
    /// All frequencies begin at 2400 MHz.
    LowMapIsIgnored,
    /// Values above 100 are like 100.
    FrequencyEndsAtAHundred,
    /// Another frequency or strength counts at once.
    FrequencyCountsAtOnce,
    /// -4 dBm are 4 dBm.
    PowerHasNoSign,
    /// A strength that is not in the table is 0 dBm.
    OtherPowersAreZero,
    /// 2 Mbps are 1 Mbps.
    EveryBitHasAMicrosecond,
    /// Another mode counts from the next start on.
    ModeCountsAtTheStart,
    /// A mode without a model is the first one of the table.
    OtherModesAreTheFirst,
    /// A receiver hears the other way of the same speed.
    BothWaysAreHeard,
    /// The preamble does not look at the address.
    PreambleIsFixed,
    /// It always has 8 bits.
    PreambleIsShort,
    /// It has 16 with the values for other modes.
    OtherPreamblesAreLong,
    /// A packet with a wrong preamble is not taken.
    PreambleMustBeRight,
    /// The prefix of an address goes before its base.
    PrefixGoesFirst,
    /// A short base has the low bytes of the register.
    HighBytesAreLeftOut,
    /// The base can have fewer than 2 bytes.
    BaseCanBeMissing,
    /// All addresses have the base of address 0.
    AllHaveBaseZero,
    /// Every packet goes to address 0.
    SendsToAddressZero,
    /// All eight addresses are listened to.
    ListensToAll,
    /// `RXMATCH` reads 0.
    MatchIsAlwaysZero,
    /// Of several addresses the one with the highest number counts.
    HighestAddressCounts,
    /// A field of fewer than 8 bits has 8 in the air.
    FieldsAreWholeBytes,
    /// `S1` has its byte in the memory, whether it has bits or not.
    MissingFieldsHaveAByte,
    /// `S1` never has a byte without bits.
    S1IsNotIncluded,
    /// The byte of an `S1` without bits becomes 0.
    EmptyS1IsCleared,
    /// The high byte of a long field is the first one.
    HighByteIsFirst,
    /// The payload has one byte more than `LENGTH` says.
    PayloadHasOneMore,
    /// `STATLEN` does nothing.
    StaticBytesAreMissing,
    /// `MAXLEN` does nothing.
    PayloadIsNotCut,
    /// `PDUSTAT` reads 0.
    NobodyTellsOfTheCut,
    /// `LENGTH` never has the CRC in it.
    LengthIsWithoutTheCrc,
    /// A `LENGTH` that is smaller than the CRC means the longest payload.
    ShortLengthIsTheMost,
    /// `ENDIAN` does nothing.
    LowestBitIsAlwaysFirst,
    /// `WHITEEN` does nothing.
    NothingIsWhitened,
    /// Bit 0 of `DATAWHITEIV` is the first place.
    WhiteningBeginsTurnedRound,
    /// Bit 6 of `DATAWHITEIV` can be 0.
    WhiteningCanBeZero,
    /// `CRCINIT` does nothing.
    CrcBeginsWithZero,
    /// Every CRC has three bytes.
    CrcHasThreeBytes,
    /// Bit 0 of `CRCPOLY` counts.
    LowestTermCanBeMissing,
    /// `SKIPADDR` does nothing.
    CrcAlwaysHasTheAddress,
    /// 3 in it does nothing.
    ThreeSkipsNothing,
    /// A wrong CRC is not noticed.
    EveryPacketIsRight,
    /// `RXCRC` has the CRC that the radio has computed.
    RxcrcIsTheOwnOne,
    /// A packet without a CRC is wrong.
    NoCrcIsAnError,
    /// `ADDRESS` happens when the preamble is over.
    AddressComesEarly,
    /// `PAYLOAD` does not happen if there is no payload.
    EmptyPayloadIsSilent,
    /// `END` does not wait for the CRC.
    EndComesWithThePayload,
    /// `PHYEND` does not happen.
    PhyendIsSilent,
    /// Another `PACKETPTR` counts within a packet.
    PointerIsLive,
    /// Another `PCNF1` does.
    FormatIsLive,
    /// A receiver begins a new search when the signal ends.
    LostPacketIsForgotten,
    /// `TIFS` does nothing.
    SpacingIsIgnored,
    /// `TIFS` does not need the shortcuts.
    SpacingIsAlwaysThere,
    /// A `TIFS` that is too short makes the ramp-up twice as long.
    ShortSpacingIsDoubled,
    /// A strong signal has a high number.
    SampleIsTurnedRound,
    /// A sample takes four times as long.
    SampleTakesAMicrosecond,
    /// A sample does not know a signal that is new.
    SampleIsLate,
    /// A sample without a signal is 0.
    SilenceIsStrong,
    /// `RSSISTOP` does nothing.
    MeasurementCannotStop,
    /// `BCMATCH` comes a bit too late.
    CounterIsOneBehind,
    /// The counter ends with `BCMATCH`.
    CounterStopsAtTheMatch,
    /// `BCSTOP` does nothing.
    CounterCannotStop,
    /// A counter that starts early begins at the end of the address.
    CounterWaitsForTheAddress,
    /// The bit `TXADD` of a device is not compared.
    SortDoesNotCount,
    /// `DEVMISS` does not happen.
    MissIsSilent,
    /// `DEVMATCH` and `DEVMISS` wait for the end of the packet.
    DeviceComesWithTheEnd,
    /// `DEVMISS` happens without a list.
    EmptyListIsAMiss,
    /// `DEVMISS` happens for a payload that is too short.
    ShortPayloadIsAMiss,
    /// `DEVMISS` happens if the highest bit goes first.
    BigEndianIsCompared,
    /// The whole packet is read at its start.
    FetchesAllAtOnce,
    /// The bytes that have come are stored at the end.
    StoresAtTheEnd,
    /// A reset leaves the frequency as it was.
    ResetKeepsTheFrequency,
    /// An address outside the memory is one in it.
    OutsideWrapsAround,
}

/// The radio behind the bus.
pub type Port = Bent<Odd>;

/// Where the memory is, and how large it is.
pub const RAM: u32 = 0x2000_0000;
pub const SIZE: usize = 1024;

/// The memory as this radio sees it.
#[derive(Clone)]
pub struct Memory {
    pub bytes: [u8; SIZE],
    wraps: bool,
    /// What it reads, if that is not the memory.
    copy: Option<[u8; SIZE]>,
    /// What waits for the end of the packet, if it does.
    waits: Option<Vec<(usize, u8)>>,
    /// The first of two bytes that are exchanged.
    pair: Option<u32>,
}

impl Memory {
    fn at(&self, address: u32) -> Option<usize> {
        let address = match self.pair {
            Some(first) if address == first => first + 1,
            Some(first) if address == first + 1 => first,
            _ => address,
        };
        let at = address.wrapping_sub(RAM) as usize;
        let at = if self.wraps { at % SIZE } else { at };
        (at < SIZE).then_some(at)
    }
}

impl Ram for Memory {
    fn get(&mut self, address: u32) -> Option<u8> {
        let at = self.at(address)?;
        Some(self.copy.as_ref().unwrap_or(&self.bytes)[at])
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

/// The model with one rule broken.
pub struct Odd {
    pub radio: Radio,
    pub memory: Memory,
    /// The tasks that have come from outside, one bit each.
    pub tasks: u32,
    wrong: Option<Wrong>,
    /// A packet has begun since the last ramp-up.
    has_begun: bool,
    /// A task has come before its time.
    early: Option<u32>,
    /// Cycles for which the radio stands still.
    late: u32,
    /// The last bits that came, the newest one the lowest.
    past: u64,
    /// Cycles since the signal has changed.
    since: u32,
    /// An event that waits for the end of the packet.
    later: Option<u32>,
    /// `BCMATCH` waits for one bit more.
    is_behind: bool,
}

impl Port {
    /// A radio after a reset.
    pub fn fresh(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let shape = Shape {
            begins: (TXEN, |odd: &mut Odd| odd.radio.state != State::Disabled),
            written: &[
                (PACKETPTR, u32::MAX),
                (FREQUENCY, 0x17F),
                (TXPOWER, 0xFF),
                (MODE, 0xF),
                (PCNF0, 0x67DF_010F),
                (PCNF1, 0x0307_FFFF),
                (BASE0, u32::MAX),
                (BASE1, u32::MAX),
                (PREFIX0, u32::MAX),
                (PREFIX1, u32::MAX),
                (TXADDRESS, 7),
                (RXADDRESSES, 0xFF),
                (CRCCNF, 0x303),
                (CRCPOLY, 0xFF_FFFF),
                (CRCINIT, 0xFF_FFFF),
                (TIFS, 0x3FF),
                (DATAWHITEIV, 0x7F),
                (BCC, u32::MAX),
                (DAB, u32::MAX),
                (DAB + 28, u32::MAX),
                (DAP, 0xFFFF),
                (DAP + 28, 0xFFFF),
                (DACNF, 0xFFFF),
                (0x644, u32::MAX),
                (0x648, u32::MAX),
                (MODECNF0, 0x301),
                (0x660, 0xFF),
                (0x664, 0x1F_FFFF),
                (0x66C, 0xFFFF_FF07),
                (0x900, 3),
                (0x904, 0xFFFF_FCD9),
                (0x910, 0x0FF7_F7BF),
                (0x914, 0x0FFF_1FFF),
                (0x928, 0xFF),
                (0x92C, 1),
                (0x930, u32::MAX),
                (0x94C, u32::MAX),
                (0x950, u32::MAX),
                (0x954, 0x3FFF),
                (POWER, 1),
            ],
            gaps: &[
                0x034, 0x07C, 0x120, 0x124, 0x12C, 0x160, 0x164, 0x174, 0x1FC, 0x204, 0x300, 0x30C,
                0x3FC, 0x404, 0x418, 0x448, 0x450, 0x454, 0x45C, 0x500, 0x540, 0x54C, 0x558, 0x55C,
                0x564, 0x5FC, 0x64C, 0x654, 0x65C, 0x670, 0x8FC, 0x908, 0x90C, 0x918, 0x924, 0x95C,
                0xFF8,
            ],
            read_only: &[
                (CRCSTATUS, 1),
                (RXMATCH, 7),
                (RXCRC, 0xFF_FFFF),
                (DAI, 7),
                (PDUSTAT, 7),
                (0x44C, 0xFF),
                (0x458, 0x17),
                (RSSISAMPLE, 0x7F),
                (STATE, 0xF),
                (0x668, 0xFF),
                (0x958, 0xFFFF),
            ],
        };
        let odd = Odd {
            radio: Radio::new(),
            memory: Memory {
                bytes: [0x55; SIZE],
                wraps: wrong == Some(Wrong::OutsideWrapsAround),
                copy: None,
                waits: (wrong == Some(Wrong::StoresAtTheEnd)).then(Vec::new),
                pair: None,
            },
            tasks: 0,
            wrong,
            has_begun: false,
            early: None,
            late: 0,
            past: 0,
            since: 0,
            later: None,
            is_behind: false,
        };
        Self::new(odd, shape, fault)
    }
}

impl Odd {
    /// What it gives to the air in the next cycle.
    pub fn sends(&self) -> Option<Signal> {
        let radio = &self.radio;
        let (way, bit) = radio.tuned.mode.unwrap_or((Way::Nordic, MICROSECOND));
        let silence = Signal {
            megahertz: radio.tuned.megahertz,
            way,
            bit,
            dbm: radio.tuned.dbm,
            level: None,
            begins: false,
        };
        let is_between = matches!(radio.state, State::Idle(_) | State::TurnsOff(..));
        match self.wrong {
            Some(Wrong::RampUpIsHeard) if matches!(radio.state, State::RampsUp(Transmitter, _)) => {
                return Some(silence);
            }
            Some(Wrong::IdleIsSilent) if is_between => return None,
            Some(Wrong::FirstBitComesLate) if self.late > 0 => return Some(silence),
            _ => {}
        }
        let mut signal = radio.sends()?;
        if let (Some(Wrong::PreambleIsFixed), Some(packet)) = (self.wrong, &radio.packet) {
            if packet.field == Field::Preamble {
                signal.level = Some(packet.done % 2 == 1);
            }
        }
        Some(signal)
    }

    /// What arrives from the next cycle on.
    pub fn hears(&mut self, mut signal: Option<Signal>) {
        if let (Some(Wrong::BothWaysAreHeard), Some(signal)) = (self.wrong, &mut signal) {
            signal.way = self.radio.tuned.mode.map_or(signal.way, |(way, _)| way);
        }
        let of = |signal: Option<Signal>| signal.map(|signal| signal.dbm);
        if of(signal) != of(self.radio.arrives) {
            self.since = 0;
        }
        if let Some(Signal {
            begins: true,
            level: Some(level),
            ..
        }) = signal
        {
            self.past = self.past << 1 | u64::from(level);
        }
        self.radio.hears(signal);
    }

    /// The register of an event is cleared.
    pub fn clears(&mut self, event: u32) {
        let place = EVENTS + 4 * u64::from(event);
        self.radio.store(place, W, 0).expect("it is a register");
    }

    pub fn reset(&mut self) {
        let frequency = self.radio.value(FREQUENCY);
        self.radio = Radio::new();
        if self.wrong == Some(Wrong::ResetKeepsTheFrequency) {
            self.radio.write(FREQUENCY, frequency);
        }
    }

    pub fn advance(&mut self, cycles: u64) {
        (0..cycles).for_each(|_| self.cycle());
    }

    fn cycle(&mut self) {
        self.since += 1;
        if self.late > 0 {
            self.late -= 1;
            return;
        }
        let list = self.radio.value(DACNF);
        if let (Some(Wrong::SortDoesNotCount), Some(packet)) = (self.wrong, &self.radio.packet) {
            let sorts = if packet.sort { 0xFF00 } else { 0 };
            self.radio.write(DACNF, list & 0xFF | sorts);
        }
        let before = self.radio.clone();
        self.radio.advance(1, &mut self.memory);
        self.radio.write(DACNF, list);
        if let (Some(Wrong::LostPacketIsForgotten), Some(packet)) =
            (self.wrong, &mut self.radio.packet)
        {
            let is_body =
                self.radio.state == State::Works(Receiver) && packet.field != Field::Address;
            if is_body && self.radio.arrives.is_none() {
                (packet.field, packet.done, self.radio.left) = (Field::Address, 0, 0);
            }
        }
        self.passed(&before);
        let waits = matches!(self.radio.state, State::RampsUp(..) | State::Works(_));
        let is_address = self.is_new(&before, ADDRESS);
        match (self.wrong, self.early) {
            (Some(Wrong::StartWaitsForReady | Wrong::DisableWaitsForThePacket), Some(task))
                if !waits =>
            {
                self.early = None;
                self.start(task);
            }
            (Some(Wrong::CounterWaitsForTheAddress), Some(task)) if is_address => {
                self.early = None;
                self.start(task);
            }
            _ => {}
        }
    }

    fn is_new(&self, before: &Radio, event: u32) -> bool {
        self.radio.signals.kept() & !before.signals.kept() & 1 << event != 0
    }

    /// The address with this number, with the base and the order that this radio has.
    fn address(&self, n: u32, base: u32) -> u64 {
        let radio = &self.radio;
        let right = radio.address(n, base);
        let low = right & ((1 << base) - 1);
        let prefix = right >> base;
        let register = |n: u32| radio.value(if n == 0 { BASE0 } else { BASE1 });
        match self.wrong {
            Some(Wrong::PrefixGoesFirst) => prefix | low << 8,
            Some(Wrong::HighBytesAreLeftOut) => {
                u64::from(register(n)) & ((1 << base) - 1) | prefix << base
            }
            Some(Wrong::AllHaveBaseZero) => u64::from(register(0)) >> (32 - base) | prefix << base,
            _ => right,
        }
    }

    /// A packet or a search has begun: this radio has its own format for it.
    fn bends(&mut self, role: Role) {
        let Some(mut packet) = self.radio.packet else {
            return;
        };
        let (sizes, more) = (self.radio.value(PCNF0), self.radio.value(PCNF1));
        let check = self.radio.value(CRCCNF);
        let format = &mut packet.format;
        let first = packet.place + format.s0 / 8;
        match self.wrong {
            Some(Wrong::PreambleIsShort) => format.preamble = 8,
            Some(Wrong::OtherPreamblesAreLong) if sizes >> 24 & 3 > 1 => format.preamble = 16,
            Some(Wrong::BaseCanBeMissing) => format.base = 8 * (more >> 16 & 7).min(4),
            Some(Wrong::FieldsAreWholeBytes) => {
                format.length = format.length.next_multiple_of(8);
                format.s1 = format.s1.next_multiple_of(8);
            }
            Some(Wrong::MissingFieldsHaveAByte) => format.has_s1_byte = true,
            Some(Wrong::S1IsNotIncluded) => format.has_s1_byte = false,
            Some(Wrong::EmptyS1IsCleared)
                if role == Receiver && format.s1 == 0 && format.has_s1_byte =>
            {
                self.memory.bytes[(first + format.length.div_ceil(8) - RAM) as usize] = 0;
            }
            Some(Wrong::HighByteIsFirst) if format.length > 8 => self.memory.pair = Some(first),
            Some(Wrong::PayloadHasOneMore) => format.fixed += 1,
            Some(Wrong::StaticBytesAreMissing) => format.fixed = 0,
            Some(Wrong::PayloadIsNotCut) => format.most = 255,
            Some(Wrong::LengthIsWithoutTheCrc) => format.counts_crc = false,
            Some(Wrong::ShortLengthIsTheMost) => {
                let length = self.memory.bytes[(first - RAM) as usize];
                if format.counts_crc && u32::from(length) < format.crc / 8 {
                    format.fixed = format.most;
                }
            }
            Some(Wrong::LowestBitIsAlwaysFirst) => format.is_highest_first = false,
            Some(Wrong::NothingIsWhitened) => format.is_white = false,
            Some(Wrong::WhiteningBeginsTurnedRound) => {
                packet.white = packet.white.reverse_bits() >> 25;
            }
            Some(Wrong::WhiteningCanBeZero) => packet.white = self.radio.value(DATAWHITEIV),
            Some(Wrong::CrcBeginsWithZero) => packet.crc = 0,
            Some(Wrong::CrcHasThreeBytes) if format.crc > 0 => format.crc = 24,
            Some(Wrong::LowestTermCanBeMissing) => format.polynomial = self.radio.value(CRCPOLY),
            Some(Wrong::CrcAlwaysHasTheAddress) => format.covers = Field::Address,
            Some(Wrong::ThreeSkipsNothing) if check >> 8 == 3 => format.covers = Field::Address,
            Some(Wrong::FetchesAllAtOnce) if role == Transmitter => {
                self.memory.copy = Some(self.memory.bytes);
            }
            Some(Wrong::FirstBitComesLate) if role == Transmitter => self.late = MICROSECOND,
            _ => {}
        }
        let base = packet.format.base;
        if role == Transmitter {
            let to = self.radio.value(TXADDRESS);
            let is_zero = self.wrong == Some(Wrong::SendsToAddressZero);
            packet.address = self.address(if is_zero { 0 } else { to }, base);
            self.radio.level = Some(packet.raw());
        } else {
            let wanted = self.radio.value(RXADDRESSES);
            let is_open = self.wrong == Some(Wrong::ListensToAll);
            self.radio.listens = std::array::from_fn(|n| {
                (is_open || wanted >> n & 1 != 0).then(|| self.address(n as u32, base))
            });
        }
        self.radio.packet = Some(packet);
    }

    /// What this radio makes of a ramp-up that has begun.
    fn tunes(&mut self, role: Role, left: u32) {
        self.has_begun = false;
        let frequency = self.radio.value(FREQUENCY);
        let is_fast = self.radio.value(MODECNF0) & 1 == 1;
        let tuned = &mut self.radio.tuned;
        let ramp = if is_fast { FAST_RAMP } else { RAMP } * MICROSECOND;
        let mut time = left;
        match self.wrong {
            Some(Wrong::RampIsNeverFast) => time = left.max(RAMP * MICROSECOND),
            Some(Wrong::LowMapIsIgnored) => tuned.megahertz = 2400 + (frequency & 0x7F),
            Some(Wrong::FrequencyEndsAtAHundred) => {
                tuned.megahertz -= (frequency & 0x7F).saturating_sub(100);
            }
            Some(Wrong::PowerHasNoSign) => tuned.dbm = tuned.dbm.saturating_abs(),
            Some(Wrong::OtherPowersAreZero) => {
                let table = [8, 7, 6, 5, 4, 3, 2, 0, -4, -8, -12, -16, -20, -30, -40];
                tuned.dbm = if table.contains(&tuned.dbm) {
                    tuned.dbm
                } else {
                    0
                };
            }
            Some(Wrong::EveryBitHasAMicrosecond) => {
                tuned.mode = tuned.mode.map(|(way, _)| (way, MICROSECOND));
            }
            Some(Wrong::OtherModesAreTheFirst) => {
                tuned.mode = tuned.mode.or(Some((Way::Nordic, MICROSECOND)));
            }
            Some(Wrong::SpacingIsIgnored) => time = ramp,
            Some(Wrong::ShortSpacingIsDoubled) if (1..=ramp).contains(&self.radio.pause) => {
                time = 2 * ramp;
            }
            _ => {}
        }
        self.radio.state = State::RampsUp(role, time);
    }

    /// Something has happened. This radio does something else, or something more.
    fn passed(&mut self, before: &Radio) {
        let is_new = |event: u32, radio: &Radio| {
            radio.signals.kept() & !before.signals.kept() & 1 << event != 0
        };
        let has = |event: u32| self.is_new(before, event);
        let was = before.packet;
        let is_receiver = before.state == State::Works(Receiver);
        let list = self.radio.value(DACNF) & 0xFF;
        // The 48th bit of the payload was the last one.
        let is_device = is_receiver
            && was
                .is_some_and(|packet| packet.field == Field::Payload && packet.done == DEVICE - 1)
            && self
                .radio
                .packet
                .is_none_or(|packet| packet.done != DEVICE - 1);
        let is_big = was.is_some_and(|packet| packet.format.is_highest_first);
        match self.wrong {
            Some(Wrong::BothSidesAreReady) if has(READY) => {
                self.radio.happen(TXREADY);
                self.radio.happen(RXREADY);
            }
            Some(Wrong::HighestAddressCounts) if is_receiver && has(ADDRESS) => {
                let came = self.radio.packet.map(|packet| packet.address);
                let last = self
                    .radio
                    .listens
                    .iter()
                    .rposition(|address| *address == came);
                self.radio.found.address = last.expect("one of them has matched") as u32;
            }
            Some(Wrong::PreambleMustBeRight) if is_receiver && has(ADDRESS) => {
                let preamble = self.past >> 40 & 0xFF;
                let wanted = if self.past >> 39 & 1 == 1 { 0xAA } else { 0x55 };
                if preamble != wanted {
                    self.radio = before.clone();
                    self.radio.left = 0;
                    if let Some(packet) = &mut self.radio.packet {
                        packet.done = 0;
                    }
                }
            }
            Some(Wrong::EveryPacketIsRight) if has(CRCERROR) => {
                self.clears(CRCERROR);
                self.radio.found.is_right = true;
                self.radio.happen(CRCOK);
            }
            Some(Wrong::RxcrcIsTheOwnOne) if is_receiver && has(END) => {
                self.radio.found.crc = was.map_or(0, |packet| packet.crc);
            }
            Some(Wrong::NoCrcIsAnError)
                if has(CRCOK) && was.is_some_and(|packet| packet.format.crc == 0) =>
            {
                self.clears(CRCOK);
                self.radio.found.is_right = false;
                self.radio.happen(CRCERROR);
            }
            Some(Wrong::AddressComesEarly) => {
                let is_there = |packet: Option<Packet>| {
                    packet.is_some_and(|packet| packet.field == Field::Address)
                };
                if before.state == State::Works(Transmitter)
                    && !is_there(was)
                    && is_there(self.radio.packet)
                {
                    self.radio.happen(ADDRESS);
                }
            }
            Some(Wrong::EmptyPayloadIsSilent)
                if has(PAYLOAD) && was.is_some_and(|packet| packet.field != Field::Payload) =>
            {
                self.clears(PAYLOAD);
            }
            Some(Wrong::EndComesWithThePayload) if has(PAYLOAD) => self.radio.happen(END),
            Some(Wrong::PhyendIsSilent) if has(PHYEND) => self.clears(PHYEND),
            Some(Wrong::SpacingIsAlwaysThere) if has(END) => {
                self.radio.pause = self.radio.value(TIFS) * MICROSECOND;
                if let State::RampsUp(_, left) = &mut self.radio.state {
                    *left = self.radio.pause.max(*left);
                }
            }
            Some(Wrong::SampleIsLate) if has(RSSIEND) && self.since < 15 * MICROSECOND => {
                self.radio.sample = WEAKEST;
            }
            Some(Wrong::SilenceIsStrong) if has(RSSIEND) && self.radio.sample == WEAKEST => {
                self.radio.sample = 0;
            }
            // The event comes with the bit behind the last one.
            Some(Wrong::CounterIsOneBehind) => {
                if has(BCMATCH) {
                    self.clears(BCMATCH);
                    self.is_behind = true;
                } else if self.is_behind && self.radio.counter != before.counter {
                    self.is_behind = false;
                    self.radio.happen(BCMATCH);
                }
            }
            Some(Wrong::CounterStopsAtTheMatch) if has(BCMATCH) => self.radio.counter = None,
            Some(Wrong::MissIsSilent) if has(DEVMISS) => self.clears(DEVMISS),
            Some(Wrong::DeviceComesWithTheEnd) if has(DEVMATCH) || has(DEVMISS) => {
                let event = if has(DEVMATCH) { DEVMATCH } else { DEVMISS };
                self.clears(event);
                self.later = Some(event);
            }
            Some(Wrong::EmptyListIsAMiss) if is_device && list == 0 => self.radio.happen(DEVMISS),
            Some(Wrong::BigEndianIsCompared) if is_device && is_big => self.radio.happen(DEVMISS),
            Some(Wrong::ShortPayloadIsAMiss) if is_receiver && has(PAYLOAD) && list != 0 => {
                let is_short = self
                    .radio
                    .packet
                    .or(was)
                    .is_some_and(|packet| packet.size < 6);
                if is_short {
                    self.radio.happen(DEVMISS);
                }
            }
            _ => {}
        }
        if is_new(END, &self.radio) {
            self.memory.copy = None;
            for (at, byte) in self.memory.waits.iter_mut().flat_map(|list| list.drain(..)) {
                self.memory.bytes[at] = byte;
            }
            if let Some(event) = self.later.take() {
                self.radio.happen(event);
            }
        }
        if let State::Works(role) = self.radio.state {
            if before.state != self.radio.state {
                self.has_begun = true;
                self.bends(role);
            }
        }
        if let State::RampsUp(role, left) = self.radio.state {
            if !matches!(before.state, State::RampsUp(..)) {
                self.tunes(role, left);
            }
        }
    }
}

impl Block for Odd {
    fn kind(&self) -> &'static Kind {
        self.radio.kind()
    }

    fn signals(&mut self) -> &mut Signals {
        self.radio.signals()
    }

    fn start(&mut self, mut task: u32) {
        self.tasks |= 1 << task;
        let state = self.radio.state;
        let is_packet = matches!(state, State::Works(_));
        let has_power = self.radio.value(POWER) == 1;
        match (self.wrong, task) {
            (Some(Wrong::TransmitterListens), TXEN) => task = RXEN,
            (Some(Wrong::ReceiverTransmits), RXEN) => task = TXEN,
            (Some(Wrong::ReceiverStaysOne), TXEN) if state == State::Idle(Receiver) => return,
            (Some(Wrong::StartWorksOnce), START) if self.has_begun => return,
            (Some(Wrong::StartWaitsForReady), START) if matches!(state, State::RampsUp(..)) => {
                self.early = Some(START);
                return;
            }
            (Some(Wrong::StopIsIgnored), STOP) => return,
            (Some(Wrong::DisableWaitsForThePacket), DISABLE) if is_packet => {
                self.early = Some(DISABLE);
                return;
            }
            (Some(Wrong::IdleDisableIsSilent), DISABLE) if state == State::Disabled => return,
            (Some(Wrong::ModeCountsAtTheStart), START) => {
                let tuned = self.radio.tuned;
                self.radio.ramps_up(Transmitter);
                self.radio.tuned = Tuned {
                    mode: self.radio.tuned.mode,
                    ..tuned
                };
                self.radio.state = state;
            }
            (Some(Wrong::MeasurementCannotStop), RSSISTOP) => return,
            (Some(Wrong::CounterCannotStop), BCSTOP) => return,
            (Some(Wrong::CounterWaitsForTheAddress), BCSTART)
                if self
                    .radio
                    .packet
                    .is_some_and(|packet| packet.field < Field::S0) =>
            {
                self.early = Some(BCSTART);
                return;
            }
            (Some(Wrong::TasksNeedNoPower), _) if !has_power => {
                self.radio.write(POWER, 1);
            }
            _ => {}
        }
        let before = self.radio.clone();
        self.radio.start(task);
        match (self.wrong, task) {
            (Some(Wrong::StopHasAnEnd), STOP) if is_packet => self.radio.happen(END),
            (Some(Wrong::DisableTakesNoTime), DISABLE) => {
                if let State::TurnsOff(left) = &mut self.radio.state {
                    *left = 1;
                }
            }
            (Some(Wrong::SampleTakesAMicrosecond), RSSISTART) => self.radio.measures = MICROSECOND,
            _ => {}
        }
        self.passed(&before);
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        let radio = &mut self.radio;
        match (self.wrong, offset) {
            (Some(Wrong::RegistersExchanged), BASE0 | BASE1) => radio.read(offset ^ BASE0 ^ BASE1),
            (Some(Wrong::StateHasOneSide), STATE) => radio.read(STATE).map(|state| state & 7),
            (Some(Wrong::MatchIsAlwaysZero), RXMATCH) => Some(0),
            (Some(Wrong::NobodyTellsOfTheCut), PDUSTAT) => Some(0),
            (Some(Wrong::SampleIsTurnedRound), RSSISAMPLE) => {
                radio.read(offset).map(|sample| 127 - sample)
            }
            _ => radio.read(offset),
        }
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        let radio = &mut self.radio;
        let old = radio.value(offset);
        let works = matches!(radio.state, State::Works(_));
        let place = KEPT.iter().position(|(at, ..)| *at == offset);
        match (self.wrong, offset, place) {
            (Some(Wrong::RegistersExchanged), BASE0 | BASE1, _) => {
                return radio.write(offset ^ BASE0 ^ BASE1, data);
            }
            (Some(Wrong::PowerKeepsTheRegisters), POWER, Some(place)) => {
                radio.kept[place] = data & 1;
                if data & 1 == 0 {
                    radio.state = State::Disabled;
                }
                return Some(());
            }
            (Some(Wrong::WhiteningCanBeZero), DATAWHITEIV, Some(place)) => {
                radio.kept[place] = data & 0x7F;
                return Some(());
            }
            _ => {}
        }
        radio.write(offset, data)?;
        match (self.wrong, offset) {
            (Some(Wrong::FrequencyCountsAtOnce), FREQUENCY) => {
                radio.tuned.megahertz = 2400 + (data & 0x7F);
            }
            (Some(Wrong::FrequencyCountsAtOnce), TXPOWER) => radio.tuned.dbm = data as i8,
            (Some(Wrong::PointerIsLive), PACKETPTR) if works => {
                if let Some(packet) = &mut radio.packet {
                    packet.place = packet.place.wrapping_add(data.wrapping_sub(old));
                }
            }
            (Some(Wrong::FormatIsLive), PCNF1) if works => {
                let format = radio.format();
                if let Some(packet) = &mut radio.packet {
                    packet.format = format;
                }
            }
            _ => {}
        }
        Some(())
    }
}
