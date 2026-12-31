//! The radio of the nRF52833 (product specification, §6.18), unit `nrf52833-radio-lab-v0`: packets of bits on one of a hundred
//! frequencies, in Nordic's own two modes and in the two of Bluetooth Low Energy without a code, at 1 and at 2 Mbps.
//!
//! [`Radio::advance`] lets cycles of 16 MHz pass. What is in the air is a [`Signal`]. [`Radio::sends`] says what the radio gives to the air
//! in the next cycle, and [`Radio::hears`] tells it what arrives there. A signal has a level and says in which cycle a bit begins. So
//! two radios can be put side by side, and what stands between them may weaken, disturb or lose any bit.
//!
//! What has registers here and does nothing: the long range of Bluetooth, the 250 kbps of IEEE 802.15.4 with its measurements of the
//! channel, and direction finding. A packet in one of these modes is neither sent nor received. [`Radio::missed`] counts the starts.
//!
//! The product specification leaves these points open. A board that composes the block answers each in its
//! `board.sexp`; until one does, the model does this:
//!
//! - `TASK-OTHER`, `TASK-READ`, `EVENT-OTHER`, `INTERRUPT-END`, `ACCESS-OTHER`, `RESERVED`, `RESERVED-BITS`: as [`crate::nrf52_bus`] says.
//! - `POWER-OFF`: while `POWER` is 0, no task does anything. The other registers can be written.
//! - `FIRST-BIT`: the first bit begins with the start.
//! - `STATE-OTHER`: a task that comes in a state for which the figure has no arrow does nothing. `DISABLE-IDLE`: but `DISABLE` makes the event
//!   `DISABLED` at once if the radio is off.
//! - `STOP-WHEN`: a packet that is stopped ends at once, without an event.
//! - `RAMP-SENDS`: a transmitter that ramps up sends nothing.
//! - `FREQUENCY-WHEN`: `FREQUENCY` and `TXPOWER` count from the next ramp-up on. `CONFIG-WHEN`: the registers for the packet, the addresses and the CRC
//!   count from the next start on.
//! - `FREQUENCY-OTHER`: values above 100 go on in steps of 1 MHz. `TXPOWER-OTHER`: every value is a number of dBm.
//! - `MODE-OTHER`: a start in a mode without a model does nothing, and is counted. `MODE-PAIR`: a signal in another mode is not heard, but
//!   its strength is measured.
//! - `PREAMBLE-OTHER`: with 2 or 3 in `PLEN` the preamble has 8 bits. `PREAMBLE-RECEIVED`: a receiver does not look at it.
//! - `BALEN-OTHER`: less than 2 is like 2, and more than 4 like 4.
//! - `SEVERAL-ADDRESSES`: of several addresses that match, the one with the lowest number counts.
//! - `S1-EMPTY`: the byte in the memory of an `S1` without bits keeps what it had. `FIELDS-LONG`: of the two bytes of a long field the low one is
//!   the first.
//! - `CRC-SHORT`: a `LENGTH` that includes the CRC and is smaller than it means no payload. `CRC-SKIP-OTHER`: 3 in `SKIPADDR` is like 1. `CRC-NONE`: a
//!   packet without a CRC is right.
//! - `LOST`: a receiver goes on with a packet whose signal has gone, and takes each bit that is missing for a 0.
//! - `TIFS-SHORT`: the next packet comes as soon as it can.
//! - `RSSI-SETTLE`: a sample is that of the signal in this moment. `RSSI-OTHER`: without one, or while the radio does not receive, it is 127.
//! - `COUNTER-EARLY`: the counter begins with its task in any part of a packet.
//! - `DEVICE-WHEN`: `DEVMATCH` or `DEVMISS` happens with the 48th bit of the payload. `DEVICE-NONE`, `DEVICE-SHORT`, `DEVICE-ENDIAN`: neither does if no device
//!   is in the list, if the payload is shorter, or if the highest bit of each byte goes first.
//! - `FETCH-WHEN`: a byte is read from the memory when its first bit begins. `STORE-WHEN`: it is stored when its last bit is over.
//! - `OUTSIDE`: as [`crate::nrf52_dma`] says.
use crate::nrf52_bus::{Block, Kind, Shortcut, Signals};
use crate::nrf52_dma::Ram;

/// The task that turns the transmitter on.
pub const TXEN: u32 = 0;
/// That turns the receiver on.
pub const RXEN: u32 = 1;
/// That begins a packet.
pub const START: u32 = 2;
/// That ends it.
pub const STOP: u32 = 3;
/// That turns the radio off.
pub const DISABLE: u32 = 4;
/// That measures how strong the signal is.
pub const RSSISTART: u32 = 5;
/// That ends this.
pub const RSSISTOP: u32 = 6;
/// That starts the counter of bits.
pub const BCSTART: u32 = 7;
/// That stops it.
pub const BCSTOP: u32 = 8;

/// The event of a radio that is ready for a packet.
pub const READY: u32 = 0;
/// Of an address that has gone out, or of one that has come.
pub const ADDRESS: u32 = 1;
/// Of the end of the payload.
pub const PAYLOAD: u32 = 2;
/// Of the end of the packet.
pub const END: u32 = 3;
/// Of a radio that is off.
pub const DISABLED: u32 = 4;
/// Of a packet from a device that is in the list.
pub const DEVMATCH: u32 = 5;
/// Of one that is not.
pub const DEVMISS: u32 = 6;
/// Of a sample of the strength.
pub const RSSIEND: u32 = 7;
/// Of the counter that has counted so many bits.
pub const BCMATCH: u32 = 10;
/// Of a packet with the right CRC.
pub const CRCOK: u32 = 12;
/// Of one with a wrong one.
pub const CRCERROR: u32 = 13;
/// Of a transmitter that is ready.
pub const TXREADY: u32 = 21;
/// Of a receiver that is.
pub const RXREADY: u32 = 22;
/// Of the last bit in the air.
pub const PHYEND: u32 = 27;

/// Offset of the register that says whether the CRC of the last packet was right.
pub const CRCSTATUS: u64 = 0x400;
/// Of the number of the address to which it came.
pub const RXMATCH: u64 = 0x408;
/// Of its CRC.
pub const RXCRC: u64 = 0x40C;
/// Of the number of the device from which it came.
pub const DAI: u64 = 0x410;
/// Whether its payload was longer than allowed.
pub const PDUSTAT: u64 = 0x414;
/// The strength of the signal.
pub const RSSISAMPLE: u64 = 0x548;
/// What the radio does.
pub const STATE: u64 = 0x550;

/// The registers that keep what a program writes: offset, bits and the value after a reset. Behind the empty line are those for which there
/// is no model.
static KEPT: [(u64, u32, u32); 58] = [
    (PACKETPTR, u32::MAX, 0),
    (FREQUENCY, 0x17F, 2),
    (TXPOWER, 0xFF, 0),
    (MODE, 0xF, 0),
    (PCNF0, 0x67DF_010F, 0),
    (PCNF1, 0x0307_FFFF, 0),
    (BASE0, u32::MAX, 0),
    (BASE1, u32::MAX, 0),
    (PREFIX0, u32::MAX, 0),
    (PREFIX1, u32::MAX, 0),
    (TXADDRESS, 7, 0),
    (RXADDRESSES, 0xFF, 0),
    (CRCCNF, 0x303, 0),
    (CRCPOLY, 0xFF_FFFF, 0),
    (CRCINIT, 0xFF_FFFF, 0),
    (TIFS, 0x3FF, 0),
    (DATAWHITEIV, 0x7F, 0x40),
    (BCC, u32::MAX, 0),
    (DAB, u32::MAX, 0),
    (DAB + 4, u32::MAX, 0),
    (DAB + 8, u32::MAX, 0),
    (DAB + 12, u32::MAX, 0),
    (DAB + 16, u32::MAX, 0),
    (DAB + 20, u32::MAX, 0),
    (DAB + 24, u32::MAX, 0),
    (DAB + 28, u32::MAX, 0),
    (DAP, 0xFFFF, 0),
    (DAP + 4, 0xFFFF, 0),
    (DAP + 8, 0xFFFF, 0),
    (DAP + 12, 0xFFFF, 0),
    (DAP + 16, 0xFFFF, 0),
    (DAP + 20, 0xFFFF, 0),
    (DAP + 24, 0xFFFF, 0),
    (DAP + 28, 0xFFFF, 0),
    (DACNF, 0xFFFF, 0),
    (MODECNF0, 0x301, 0x200),
    (POWER, 1, 1),
    (0x644, u32::MAX, 0),
    (0x648, u32::MAX, 0),
    (0x660, 0xFF, 0xA7),
    (0x664, 0x1F_FFFF, 0),
    (0x66C, 0xFFFF_FF07, 0x052D_0000),
    (0x900, 3, 0),
    (0x904, 0xFFFF_FCD9, 0x2800),
    (0x910, 0x0FF7_F7BF, 0x2_3282),
    (0x914, 0x0FFF_1FFF, 0),
    (0x928, 0xFF, 0),
    (0x92C, 1, 0),
    (0x930, u32::MAX, u32::MAX),
    (0x934, u32::MAX, u32::MAX),
    (0x938, u32::MAX, u32::MAX),
    (0x93C, u32::MAX, u32::MAX),
    (0x940, u32::MAX, u32::MAX),
    (0x944, u32::MAX, u32::MAX),
    (0x948, u32::MAX, u32::MAX),
    (0x94C, u32::MAX, u32::MAX),
    (0x950, u32::MAX, 0),
    (0x954, 0x3FFF, 0x1000),
];
/// Registers that can only be read, and belong to what has no model. They stay 0.
const EMPTY: [u64; 4] = [0x44C, 0x458, 0x668, 0x958];

/// Where the packet is in the memory.
pub const PACKETPTR: u64 = 0x504;
/// The frequency in MHz above 2400, or above 2360 with bit 8.
pub const FREQUENCY: u64 = 0x508;
/// The strength of the transmitter in dBm.
pub const TXPOWER: u64 = 0x50C;
/// The speed and the way in which a bit becomes a signal.
pub const MODE: u64 = 0x510;
/// The sizes of the fields of a packet.
pub const PCNF0: u64 = 0x514;
/// The sizes of the payload and of the address, the order of the bits, and whether they are whitened.
pub const PCNF1: u64 = 0x518;
/// The base of address 0.
pub const BASE0: u64 = 0x51C;
/// That of all the others.
pub const BASE1: u64 = 0x520;
/// The prefixes of the first four addresses, a byte for each.
pub const PREFIX0: u64 = 0x524;
/// Those of the others.
pub const PREFIX1: u64 = 0x528;
/// The number of the address to which a packet goes.
pub const TXADDRESS: u64 = 0x52C;
/// A bit for each address that is listened to.
pub const RXADDRESSES: u64 = 0x530;
/// The size of the CRC, and where it begins.
pub const CRCCNF: u64 = 0x534;
/// Its polynomial, a bit for each term.
pub const CRCPOLY: u64 = 0x538;
/// What it begins with.
pub const CRCINIT: u64 = 0x53C;
/// The time between two packets, in microseconds.
pub const TIFS: u64 = 0x544;
/// Where the whitening begins.
pub const DATAWHITEIV: u64 = 0x554;
/// How many bits are counted.
pub const BCC: u64 = 0x560;
/// The first 32 bits of the addresses of eight devices.
pub const DAB: u64 = 0x600;
/// Their other 16.
pub const DAP: u64 = 0x620;
/// Which of the devices count.
pub const DACNF: u64 = 0x640;
/// The time of the ramp-up, and what goes out between packets.
pub const MODECNF0: u64 = 0x650;
/// The switch of the whole device.
pub const POWER: u64 = 0xFFC;

/// Cycles of 16 MHz in a microsecond.
const MICROSECOND: u32 = 16;
/// Microseconds until the radio is ready, and the same if it hurries.
const RAMP: u32 = 140;
const FAST_RAMP: u32 = 40;
/// Cycles until a sample of the strength is there.
const SAMPLE: u32 = 4;
/// The weakest strength that a sample can have.
const WEAKEST: u32 = 127;
/// The addresses of one radio.
const ADDRESSES: usize = 8;
/// Bits of the address of a device, which is at the beginning of the payload.
const DEVICE: u32 = 48;

/// Bits of `SHORTS` that make the radio turn round by itself.
const END_DISABLE: u32 = 1 << 1;
const DISABLED_TXEN: u32 = 1 << 2;
const DISABLED_RXEN: u32 = 1 << 3;

const fn shortcut(bit: u32, event: u32, task: u32) -> Shortcut {
    Shortcut { bit, event, task }
}

static KIND: Kind = Kind {
    tasks: 0x1FFF,
    events: 0x1CFF_F4FF,
    shortcuts: &[
        shortcut(0, READY, START),
        shortcut(1, END, DISABLE),
        shortcut(2, DISABLED, TXEN),
        shortcut(3, DISABLED, RXEN),
        shortcut(4, ADDRESS, RSSISTART),
        shortcut(5, END, START),
        shortcut(6, ADDRESS, BCSTART),
        shortcut(8, DISABLED, RSSISTOP),
        // Tasks 9 to 12 and events 14 to 20 belong to IEEE 802.15.4 and to the long range.
        shortcut(11, RXREADY, 11),
        shortcut(12, 17, TXEN),
        shortcut(13, 18, DISABLE),
        shortcut(14, 14, BCSTART),
        shortcut(15, READY, 9),
        shortcut(16, 15, DISABLE),
        shortcut(17, 17, STOP),
        shortcut(18, TXREADY, START),
        shortcut(19, RXREADY, START),
        shortcut(20, PHYEND, DISABLE),
        shortcut(21, PHYEND, START),
    ],
    has_inten: false,
};

/// How a bit becomes a signal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// Nordic's own.
    Nordic,
    /// That of Bluetooth Low Energy.
    Bluetooth,
}

/// What is in the air in one cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Signal {
    /// Its frequency.
    pub megahertz: u32,
    /// How it stands for a bit.
    pub way: Way,
    /// The cycles of a bit: 16 at 1 Mbps, and 8 at 2 Mbps.
    pub bit: u32,
    /// Its strength.
    pub dbm: i8,
    /// A 0 or a 1, or the frequency in the middle.
    pub level: Option<bool>,
    /// A bit of a packet begins in this cycle.
    pub begins: bool,
}

/// What the radio does. The numbers are cycles that are left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Disabled,
    RampsUp(Role, u32),
    Idle(Role),
    Works(Role),
    TurnsOff(u32),
}

/// On which side of the air it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    Receiver,
    Transmitter,
}
use Role::{Receiver, Transmitter};

/// What the task has fixed that began the ramp-up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Tuned {
    megahertz: u32,
    /// Nothing for a mode that has no model.
    mode: Option<(Way, u32)>,
    dbm: i8,
}

/// The fields of a packet, in their order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Field {
    Preamble,
    Address,
    S0,
    Length,
    S1,
    Payload,
    Crc,
}

/// What the registers say about a packet at its start. The sizes of the fields are in bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Format {
    preamble: u32,
    base: u32,
    s0: u32,
    length: u32,
    s1: u32,
    /// `S1` has its byte in the memory though it has no bits.
    has_s1_byte: bool,
    /// The CRC is in `LENGTH` too.
    counts_crc: bool,
    most: u32,
    fixed: u32,
    is_highest_first: bool,
    is_white: bool,
    crc: u32,
    /// The first field that the CRC covers.
    covers: Field,
    polynomial: u32,
}

/// A packet that is on its way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Packet {
    format: Format,
    /// The bits of the address in their order, from the lowest one on.
    address: u64,
    field: Field,
    /// Bits of the field that are over.
    done: u32,
    /// Bytes of the payload.
    size: u32,
    /// Where the next byte is in the memory.
    place: u32,
    /// The bits of the field, or of a byte of the payload.
    value: u32,
    /// The shift registers of the CRC and of the whitening.
    crc: u32,
    white: u32,
    /// The bit of `S0` that says of which sort the address of the device is, and that address as far as it has come.
    sort: bool,
    device: u64,
}

/// What a program can read about the last packet that came.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Found {
    is_right: bool,
    address: u32,
    crc: u32,
    device: u32,
    is_too_long: bool,
}

/// The radio.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Radio {
    signals: Signals,
    kept: [u32; KEPT.len()],
    found: Found,
    sample: u32,

    state: State,
    tuned: Tuned,
    /// The packet that goes out or comes in, or is waited for.
    packet: Option<Packet>,
    /// The addresses for which a receiver waits.
    listens: [Option<u64>; ADDRESSES],
    /// The bit in the air: its level, and the cycles that are left of it.
    level: Option<bool>,
    left: u32,
    /// What arrives.
    arrives: Option<Signal>,

    /// Cycles until the next packet may begin.
    pause: u32,
    /// Until the strength has been measured.
    measures: u32,
    /// The counter of bits, while it counts.
    counter: Option<u32>,
    missed: u64,
    strays: u64,
}

impl Default for Radio {
    fn default() -> Self {
        Self::new()
    }
}

impl Radio {
    /// The radio after a reset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            signals: Signals::new(),
            kept: std::array::from_fn(|n| KEPT[n].2),
            found: Found::default(),
            sample: 0,
            state: State::Disabled,
            tuned: Tuned {
                megahertz: 0,
                mode: None,
                dbm: 0,
            },
            packet: None,
            listens: [None; ADDRESSES],
            level: None,
            left: 0,
            arrives: None,
            pause: 0,
            measures: 0,
            counter: None,
            missed: 0,
            strays: 0,
        }
    }

    /// Whether something goes on that needs the clock. A receiver that waits does not, as long as nothing arrives.
    #[must_use]
    pub fn is_working(&self) -> bool {
        let is_busy = match self.state {
            State::Disabled | State::Idle(_) => false,
            State::Works(Receiver) => self.left > 0 || self.arrives.is_some(),
            _ => true,
        };
        is_busy || self.measures > 0 || self.pause > 0
    }

    /// Whether it receives, or transmits a packet or what is between two of them. Only then it has to do with the air.
    #[must_use]
    pub fn is_in_the_air(&self) -> bool {
        self.state == State::Works(Receiver) || self.sends().is_some()
    }

    /// How many starts and other tasks belonged to a mode without a model. A guest cannot see it.
    #[must_use]
    pub const fn missed(&self) -> u64 {
        self.missed
    }

    /// How many bytes went to or came from a place without data RAM. A guest cannot see it.
    #[must_use]
    pub const fn strays(&self) -> u64 {
        self.strays
    }

    /// What the radio gives to the air in the next cycle.
    #[must_use]
    pub fn sends(&self) -> Option<Signal> {
        let (way, bit) = self.tuned.mode?;
        let (level, begins) = match self.state {
            State::Works(Transmitter) => (self.level, self.left == bit),
            State::Idle(Transmitter) | State::TurnsOff(_) => {
                let between = [Some(true), Some(false), None, None];
                (between[(self.value(MODECNF0) >> 8) as usize], false)
            }
            _ => return None,
        };
        Some(Signal {
            megahertz: self.tuned.megahertz,
            way,
            bit,
            dbm: self.tuned.dbm,
            level,
            begins,
        })
    }

    /// What arrives from the next cycle on. A bit that begins does so in that cycle alone.
    pub fn hears(&mut self, signal: Option<Signal>) {
        self.arrives = signal.filter(|signal| signal.megahertz == self.tuned.megahertz);
    }

    /// Cycles of 16 MHz pass.
    pub fn advance(&mut self, cycles: u64, ram: &mut dyn Ram) {
        for _ in 0..cycles {
            self.cycle(ram);
        }
    }

    fn cycle(&mut self, ram: &mut dyn Ram) {
        self.pause = self.pause.saturating_sub(1);
        if self.measures > 0 {
            self.measures -= 1;
            if self.measures == 0 {
                self.is_measured();
            }
        }
        match self.state {
            State::Disabled | State::Idle(_) => {}
            State::RampsUp(role, left) if left > 1 => self.state = State::RampsUp(role, left - 1),
            State::RampsUp(role, _) => self.is_ready(role),
            State::TurnsOff(left) if left > 1 => self.state = State::TurnsOff(left - 1),
            State::TurnsOff(..) => self.is_off(),
            State::Works(role) => {
                if role == Receiver {
                    self.catches();
                }
                if self.left > 0 {
                    self.left -= 1;
                    if self.left == 0 {
                        self.ends_a_bit(role, ram);
                    }
                }
            }
        }
    }

    /// The strength of what arrives has been measured.
    fn is_measured(&mut self) {
        let signal = self
            .arrives
            .filter(|_| self.state == State::Works(Receiver));
        self.sample = signal.map_or(WEAKEST, |signal| {
            (-i32::from(signal.dbm)).clamp(0, WEAKEST as i32) as u32
        });
        self.happen(RSSIEND);
    }

    /// The transmitter or the receiver is turned on.
    fn ramps_up(&mut self, role: Role) {
        let frequency = self.value(FREQUENCY);
        let first = if frequency >> 8 == 0 { 2400 } else { 2360 };
        self.tuned = Tuned {
            megahertz: first + (frequency & 0x7F),
            mode: match self.value(MODE) {
                0 => Some((Way::Nordic, MICROSECOND)),
                1 => Some((Way::Nordic, MICROSECOND / 2)),
                3 => Some((Way::Bluetooth, MICROSECOND)),
                4 => Some((Way::Bluetooth, MICROSECOND / 2)),
                _ => None,
            },
            dbm: self.value(TXPOWER) as i8,
        };
        let is_fast = self.value(MODECNF0) & 1 != 0;
        let time = if is_fast { FAST_RAMP } else { RAMP };
        self.state = State::RampsUp(role, (time * MICROSECOND).max(self.pause));
    }

    fn is_ready(&mut self, role: Role) {
        self.state = State::Idle(role);
        self.happen(READY);
        self.happen(match role {
            Transmitter => TXREADY,
            Receiver => RXREADY,
        });
    }

    /// It is turned off, which takes a while for a transmitter.
    fn turns_off(&mut self, role: Role) {
        (self.packet, self.counter) = (None, None);
        let is_fast = self.tuned.mode.is_some_and(|(_, bit)| bit < MICROSECOND);
        match role {
            Receiver => self.is_off(),
            Transmitter => {
                let time = if is_fast { 4 } else { 6 };
                self.state = State::TurnsOff(time * MICROSECOND);
            }
        }
    }

    fn is_off(&mut self) {
        self.state = State::Disabled;
        self.happen(DISABLED);
    }

    /// A packet begins, or the search for one.
    fn begins(&mut self, role: Role) {
        let Some((_, bit)) = self.tuned.mode else {
            self.missed += 1;
            return;
        };
        let format = self.format();
        let crc = self.value(CRCINIT) & mask(format.crc);
        let packet = Packet {
            format,
            address: self.address(self.value(TXADDRESS), format.base),
            field: Field::Preamble,
            done: 0,
            size: 0,
            place: self.value(PACKETPTR),
            value: 0,
            crc,
            white: self.value(DATAWHITEIV) | 0x40,
            sort: false,
            device: 0,
        };
        self.state = State::Works(role);
        match role {
            Transmitter => {
                (self.level, self.left) = (Some(packet.raw()), bit);
                self.packet = Some(packet);
            }
            Receiver => {
                let wanted = self.value(RXADDRESSES);
                self.listens = std::array::from_fn(|n| {
                    let is_wanted = wanted >> n & 1 != 0;
                    is_wanted.then(|| self.address(n as u32, format.base))
                });
                self.left = 0;
                self.packet = Some(Packet {
                    field: Field::Address,
                    address: 0,
                    ..packet
                });
            }
        }
    }

    /// The bits of an address in the order in which they go through the air, from the lowest one on: first the base, of which the lowest
    /// bytes are left out if it is a short one, and then the prefix.
    fn address(&self, n: u32, base: u32) -> u64 {
        let register = if n == 0 { BASE0 } else { BASE1 };
        let prefixes = self.value(PREFIX0 + u64::from(n / 4 * 4));
        let prefix = prefixes >> (8 * (n % 4)) & 0xFF;
        u64::from(self.value(register)) >> (32 - base) | u64::from(prefix) << base
    }

    fn format(&self) -> Format {
        let (sizes, more) = (self.value(PCNF0), self.value(PCNF1));
        let check = self.value(CRCCNF);
        Format {
            preamble: if sizes >> 24 & 3 == 1 { 16 } else { 8 },
            base: 8 * (more >> 16 & 7).clamp(2, 4),
            s0: 8 * (sizes >> 8 & 1),
            length: sizes & 0xF,
            s1: sizes >> 16 & 0xF,
            has_s1_byte: sizes >> 20 & 1 != 0,
            counts_crc: sizes >> 26 & 1 != 0,
            most: more & 0xFF,
            fixed: more >> 8 & 0xFF,
            is_highest_first: more >> 24 & 1 != 0,
            is_white: more >> 25 & 1 != 0,
            crc: 8 * (check & 3),
            covers: match check >> 8 {
                0 => Field::Address,
                2 => Field::S1,
                _ => Field::S0,
            },
            polynomial: self.value(CRCPOLY) | 1,
        }
    }

    /// The receiver sees a bit begin.
    fn catches(&mut self) {
        let Some(signal) = &mut self.arrives else {
            return;
        };
        let is_a_bit = std::mem::take(&mut signal.begins);
        if is_a_bit && self.tuned.mode == Some((signal.way, signal.bit)) {
            (self.level, self.left) = (signal.level, signal.bit);
        }
    }

    /// A bit is over.
    fn ends_a_bit(&mut self, role: Role, ram: &mut dyn Ram) {
        let (Some(mut packet), Some((_, bit))) = (self.packet, self.tuned.mode) else {
            return;
        };
        let is_one = self.level.unwrap_or(false);
        if role == Receiver && packet.field == Field::Address {
            if let Some(n) = packet.finds(is_one, &self.listens) {
                self.found.address = n;
                self.moves_on(role, packet, ram);
            } else {
                self.packet = Some(packet);
            }
            // A packet that has begun goes on whether its bits come or not.
            let is_found = self
                .packet
                .is_some_and(|packet| packet.field != Field::Address);
            (self.level, self.left) = (None, if is_found { bit } else { 0 });
            return;
        }
        if let Some(count) = self.counter {
            let count = count.wrapping_add(1);
            self.counter = Some(count);
            if count == self.value(BCC) {
                self.happen(BCMATCH);
            }
        }
        let raw = match role {
            Transmitter => packet.raw(),
            Receiver => is_one != packet.is_whitened(),
        };
        if role == Receiver {
            packet.takes(raw);
        }
        packet.passes(raw);
        let is_whole = packet.done % packet.unit() == 0;
        if is_whole && role == Receiver {
            self.strays += packet.stores(ram);
        }
        if packet.field == Field::Payload && packet.done == DEVICE && role == Receiver {
            self.knows_the_device(&packet);
        }
        let goes_on = if packet.done == packet.bits(packet.field) {
            self.moves_on(role, packet, ram)
        } else {
            if is_whole && role == Transmitter {
                self.strays += packet.fetches(ram);
            }
            self.packet = Some(packet);
            true
        };
        if let (true, Some(packet)) = (goes_on, self.packet) {
            let is_one = (role == Transmitter).then(|| packet.raw() != packet.is_whitened());
            (self.level, self.left) = (is_one, bit);
        }
    }

    /// A field is over. The answer is whether the packet has another one.
    fn moves_on(&mut self, role: Role, mut packet: Packet, ram: &mut dyn Ram) -> bool {
        loop {
            let next = match packet.field {
                Field::Preamble => Field::Address,
                Field::Address => {
                    self.happen(ADDRESS);
                    Field::S0
                }
                Field::S0 => Field::Length,
                Field::Length => {
                    let is_too_long = packet.knows_its_size();
                    if role == Receiver {
                        self.found.is_too_long = is_too_long;
                    }
                    Field::S1
                }
                Field::S1 => Field::Payload,
                Field::Payload => {
                    self.happen(PAYLOAD);
                    Field::Crc
                }
                Field::Crc => {
                    self.ends(role, &packet);
                    return false;
                }
            };
            (packet.field, packet.done, packet.value) = (next, 0, 0);
            if next == Field::S1 && packet.format.s1 == 0 && packet.format.has_s1_byte {
                packet.place = packet.place.wrapping_add(1);
            }
            if packet.bits(next) > 0 {
                if role == Transmitter {
                    self.strays += packet.fetches(ram);
                }
                self.packet = Some(packet);
                return true;
            }
        }
    }

    /// The address of the device has come. Is it in the list?
    fn knows_the_device(&mut self, packet: &Packet) {
        let list = self.value(DACNF);
        if packet.format.is_highest_first || list & 0xFF == 0 {
            return;
        }
        let device = (0..ADDRESSES as u32).find(|n| {
            let at = 4 * u64::from(*n);
            let address = u64::from(self.value(DAP + at)) << 32 | u64::from(self.value(DAB + at));
            let sort = list >> (8 + n) & 1 != 0;
            list >> n & 1 != 0 && address == packet.device && sort == packet.sort
        });
        if let Some(n) = device {
            self.found.device = n;
        }
        self.happen(if device.is_some() { DEVMATCH } else { DEVMISS });
    }

    /// The packet is over.
    fn ends(&mut self, role: Role, packet: &Packet) {
        (self.packet, self.counter, self.state) = (None, None, State::Idle(role));
        let shorts = self.signals.shorts();
        let turns = shorts & END_DISABLE != 0 && shorts & (DISABLED_TXEN | DISABLED_RXEN) != 0;
        if turns && self.value(MODECNF0) & 1 == 0 {
            self.pause = self.value(TIFS) * MICROSECOND;
        }
        if role == Receiver {
            self.found.crc = packet.value;
            self.found.is_right = packet.value == packet.crc;
        }
        self.happen(PHYEND);
        self.happen(END);
        if role == Receiver {
            self.happen(if self.found.is_right { CRCOK } else { CRCERROR });
        }
    }

    /// What a program has written to a register.
    fn value(&self, offset: u64) -> u32 {
        let n = KEPT.iter().position(|(at, ..)| *at == offset);
        n.map(|n| self.kept[n]).unwrap_or_default()
    }
}

const fn mask(bits: u32) -> u32 {
    (1 << bits) - 1
}

impl Packet {
    /// The size of a field.
    const fn bits(&self, field: Field) -> u32 {
        match field {
            Field::Preamble => self.format.preamble,
            Field::Address => self.format.base + 8,
            Field::S0 => self.format.s0,
            Field::Length => self.format.length,
            Field::S1 => self.format.s1,
            Field::Payload => 8 * self.size,
            Field::Crc => self.format.crc,
        }
    }

    /// So many bits come from the memory at once: a byte of the payload, or a whole field.
    fn unit(&self) -> u32 {
        if self.field == Field::Payload {
            8
        } else {
            self.bits(self.field)
        }
    }

    /// The place of the next bit in its field, or in its byte.
    fn place_of_the_bit(&self) -> u32 {
        let n = self.done % self.unit();
        if self.format.is_highest_first || self.field == Field::Crc {
            self.unit() - 1 - n
        } else {
            n
        }
    }

    /// The next bit of a packet that goes out, before it is whitened.
    fn raw(&self) -> bool {
        match self.field {
            // The last bit of the preamble is another one than the first one of the address.
            Field::Preamble => (self.address & 1 == 1) != (self.done % 2 == 1),
            Field::Address => self.address >> self.done & 1 == 1,
            _ => self.value >> self.place_of_the_bit() & 1 == 1,
        }
    }

    /// Whether the whitening turns the next bit round.
    fn is_whitened(&self) -> bool {
        self.format.is_white && self.field >= Field::S0 && self.white & 1 == 1
    }

    /// The shift registers and the place go on by a bit.
    fn passes(&mut self, raw: bool) {
        if self.field >= self.format.covers && self.field < Field::Crc {
            self.checks(raw);
        }
        if self.field >= Field::S0 {
            // Bit 0 is position 6 of the figure, which goes back to position 0 and into position 4.
            let turn = if self.white & 1 == 1 { 0b100_0100 } else { 0 };
            self.white = self.white >> 1 ^ turn;
        }
        self.done += 1;
    }

    /// The CRC takes a bit.
    fn checks(&mut self, bit: bool) {
        let size = self.format.crc;
        if size == 0 {
            return;
        }
        let is_out = self.crc >> (size - 1) & 1 == 1;
        self.crc = self.crc << 1 & mask(size);
        if is_out != bit {
            self.crc ^= self.format.polynomial & mask(size);
        }
    }

    /// Another bit of what might be an address. The answer is its number, if it is one that is waited for.
    fn finds(&mut self, bit: bool, listens: &[Option<u64>; ADDRESSES]) -> Option<u32> {
        let size = self.bits(Field::Address);
        self.address = self.address >> 1 | u64::from(bit) << (size - 1);
        self.done = (self.done + 1).min(size);
        let n = listens
            .iter()
            .position(|address| *address == Some(self.address));
        let n = n.filter(|_| self.done == size)?;
        if self.format.covers == Field::Address {
            for bit in 0..size {
                self.checks(self.address >> bit & 1 == 1);
            }
        }
        Some(n as u32)
    }

    /// A bit has come.
    fn takes(&mut self, raw: bool) {
        let place = self.place_of_the_bit();
        self.value |= u32::from(raw) << place;
        if self.field == Field::S0 && place == 6 {
            self.sort = raw;
        }
        if self.field == Field::Payload && self.done < DEVICE {
            self.device |= u64::from(raw) << self.done;
        }
    }

    /// The payload has its size, by the field that says it. The answer is whether it would be longer than allowed.
    fn knows_its_size(&mut self) -> bool {
        let format = &self.format;
        let length = self.value & mask(format.length);
        let less = if format.counts_crc { format.crc / 8 } else { 0 };
        let size = length.saturating_sub(less) + format.fixed;
        self.size = size.min(format.most);
        size > format.most
    }

    /// The next field or byte comes from the memory. The answer is how many bytes of it are not there.
    fn fetches(&mut self, ram: &mut dyn Ram) -> u64 {
        if self.field == Field::Address {
            return 0;
        }
        if self.field == Field::Crc {
            self.value = self.crc;
            return 0;
        }
        let mut lost = 0;
        self.value = 0;
        for n in 0..self.unit().div_ceil(8) {
            let byte = ram.get(self.place).unwrap_or_else(|| {
                lost += 1;
                0
            });
            self.value |= u32::from(byte) << (8 * n);
            self.place = self.place.wrapping_add(1);
        }
        lost
    }

    /// A field or a byte goes to the memory. The answer is how many bytes of it are lost.
    fn stores(&mut self, ram: &mut dyn Ram) -> u64 {
        if self.field == Field::Crc {
            return 0;
        }
        let mut lost = 0;
        for n in 0..self.unit().div_ceil(8) {
            let byte = (self.value >> (8 * n)) as u8;
            lost += u64::from(ram.put(self.place, byte).is_none());
            self.place = self.place.wrapping_add(1);
        }
        if self.field == Field::Payload {
            self.value = 0;
        }
        lost
    }
}

impl Block for Radio {
    fn kind(&self) -> &'static Kind {
        &KIND
    }

    fn signals(&mut self) -> &mut Signals {
        &mut self.signals
    }

    fn start(&mut self, task: u32) {
        if self.value(POWER) == 0 {
            return;
        }
        match (task, self.state) {
            (TXEN, State::Disabled | State::Idle(Receiver)) => self.ramps_up(Transmitter),
            (RXEN, State::Disabled) => self.ramps_up(Receiver),
            (START, State::Idle(role)) => self.begins(role),
            (STOP, State::Works(role)) => {
                (self.packet, self.counter, self.state) = (None, None, State::Idle(role));
            }
            (DISABLE, State::Disabled) => self.happen(DISABLED),
            (DISABLE, State::RampsUp(role, _) | State::Idle(role) | State::Works(role)) => {
                self.turns_off(role);
            }
            (RSSISTART, _) => self.measures = SAMPLE,
            (RSSISTOP, _) => self.measures = 0,
            (BCSTART, State::Works(_)) => self.counter = Some(0),
            (BCSTOP, _) => self.counter = None,
            (9.., _) => self.missed += 1,
            _ => {}
        }
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        let found = &self.found;
        match offset {
            CRCSTATUS => Some(found.is_right.into()),
            RXMATCH => Some(found.address),
            RXCRC => Some(found.crc),
            DAI => Some(found.device),
            PDUSTAT => Some(found.is_too_long.into()),
            RSSISAMPLE => Some(self.sample),
            STATE => Some(match self.state {
                State::Disabled => 0,
                State::RampsUp(Receiver, _) => 1,
                State::Idle(Receiver) => 2,
                State::Works(Receiver) => 3,
                State::RampsUp(Transmitter, _) => 9,
                State::Idle(Transmitter) => 10,
                State::Works(Transmitter) => 11,
                // A receiver is off at once, so nobody sees its state 4.
                State::TurnsOff(_) => 12,
            }),
            _ if EMPTY.contains(&offset) => Some(0),
            _ => {
                let n = KEPT.iter().position(|(at, ..)| *at == offset)?;
                Some(self.kept[n])
            }
        }
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        let n = KEPT.iter().position(|(at, ..)| *at == offset)?;
        self.kept[n] = data & KEPT[n].1;
        match offset {
            // Bit 6 is always 1.
            DATAWHITEIV => self.kept[n] |= 0x40,
            POWER if self.kept[n] == 0 => {
                self.signals.clear();
                *self = Self {
                    signals: self.signals,
                    missed: self.missed,
                    strays: self.strays,
                    ..Self::new()
                };
                self.kept[n] = 0;
            }
            _ => {}
        }
        Some(())
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
pub(crate) mod tests;
