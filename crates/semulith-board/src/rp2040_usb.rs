//! The USB controller of the RP2040 as a device (data sheet, §4.1), unit `rp2040-usb-lab-v0`.
//!
//! A program shares a memory of 4 KiB with the controller. For each endpoint and direction it holds two words: one says
//! what the endpoint is, and the other one hands a buffer over. The controller answers a host with what it finds
//! there, and tells the program when a buffer is done.
//!
//! What is at the other end of the cable is a [`Host`]. It says what it does with the two wires, stretch by stretch,
//! and hears what the device answers. [`Usb::advance`] lets cycles of `clk_usb` pass, four of which are a bit.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`; until
//! one does, the model does this:
//!
//! - `ALIAS-READ`, `ACCESS-OTHER`, `RESERVED`: as [`crate::rp2040_bus`] says. [`Usb::off_map`] counts.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `MEMORY-START`: the memory has ones when power is applied, and a reset leaves it as it is.
//! - `HANDOVER`: a buffer that is handed over together with its length is taken with that length, and counted.
//! - `SLOW-CLOCK`: nothing is lost, however slow the clock of the processors is. The chip around the block counts such times.
//! - `LINE-CODES`: `LINE_STATE` is 0 while both wires are low, 1 while the bus rests, and 2 while it is woken.
//! - `POWER-NEEDED`: without `VBUS_DETECTED` the controller hears nothing.
//! - `SOFTCON`: that bit has no effect.
//! - `PULL-ASLEEP`: the resistor is on too while `TRANSCEIVER_PD` is set.
//! - `RESET-TIME`: a bus reset counts after 2.5 µs.
//! - `RESET-KEEPS`: it changes no register that a program has written, and no buffer.
//! - `CONNECT`: the controller is connected when a bus reset has ended, and until the next one, or until it is
//!   turned off, loses its power, or lets go of the wire.
//! - `STATE-CLEAR`: a write of 1 to `CONNECTED` or `SUSPENDED` clears the interrupt, and the bit shows the state.
//! - `SUSPEND-TIME`: the bus is suspended after 3 ms of rest.
//! - `WAKE-TIME`: a device wakes its host for 1 ms.
//! - `WAKE-AWAKE`: it does nothing if the bus is not suspended.
//! - `TURN`: an answer begins 4 bits after the packet before it.
//! - `STUFFING`: the bits that are stuffed in between take no time.
//! - `DISABLED`: an endpoint that is not enabled does not answer.
//! - `SETUP-OTHER`: a setup packet for another endpoint than 0 has no answer.
//! - `SETUP-WRONG`: nor has one whose data is of the second kind, or is not 8 bytes long.
//! - `SETUP-BUFFERS`: a setup packet leaves the buffers of endpoint 0 as they are.
//! - `STALL-FULL`: an endpoint refuses data as well when it has no buffer for it.
//! - `ODD-FULL`: without a buffer the kind of the data is not looked at.
//! - `TOO-LONG`: all bytes that come are stored, whatever length the buffer was given with.
//! - `BEYOND`: a buffer that would reach over the end of the memory goes on at its beginning.
//! - `BOTH-INTERRUPTS`: with both bits set each buffer interrupts.
//! - `DONE-TWICE`: a buffer that is done again before the program has cleared its bit is one that is done.
//! - `WHICH-IDLE`: `BUFF_CPU_SHOULD_HANDLE` reads 0 for a line without a buffer that is done.
//! - `NO-ACK`: another packet instead of the acknowledgement is as good as none.
//! - `ABORT-SILENT`: an isochronous endpoint that is told to stop does not answer.
//! - `ABORT-IDLE`: `EP_ABORT_DONE` is set at once if no packet of the endpoint is under way.
//! - `OVERFLOW`: `RX_OVERFLOW` is never set.
//! - `DIRECT`: the registers and bits that drive the wires by hand hold what is written, and do nothing.
//! - `SIMULATION`: so does `SIM_TIMING`.
//! - `HOST`: as a host the controller does nothing, and it is counted that a program wanted one.
use crate::rp2040_bus::{part, up_to_a_word, Block, Change};
use semulith_core::env::{AccessWidth, Failure};

/// Offset of the address of the device. Those of 15 endpoints that a host polls follow.
pub const ADDR_ENDP: u64 = 0x00;
const ADDR_ENDP1: u64 = 0x04;
const ADDR_ENDP15: u64 = 0x3C;
/// Of the switch of the controller.
pub const MAIN_CTRL: u64 = 0x40;
/// Of the number of a frame, for a host.
pub const SOF_WR: u64 = 0x44;
/// Of the number of the frame that has begun last.
pub const SOF_RD: u64 = 0x48;
/// Of the controls of the wires and of endpoint 0.
pub const SIE_CTRL: u64 = 0x4C;
/// Of the state of the wires, and of what has happened.
pub const SIE_STATUS: u64 = 0x50;
/// Of the endpoints that a host polls.
pub const INT_EP_CTRL: u64 = 0x54;
/// Of the endpoints with a buffer that is done.
pub const BUFF_STATUS: u64 = 0x58;
/// Of which of two buffers that is.
pub const BUFF_CPU_SHOULD_HANDLE: u64 = 0x5C;
/// Of the endpoints that shall not use their buffers.
pub const EP_ABORT: u64 = 0x60;
/// Of those that do not any more.
pub const EP_ABORT_DONE: u64 = 0x64;
/// Of the permission for endpoint 0 to refuse.
pub const EP_STALL_ARM: u64 = 0x68;
/// Of a pause of a host.
pub const NAK_POLL: u64 = 0x6C;
/// Of the endpoints that have refused, or put the host off.
pub const EP_STATUS_STALL_NAK: u64 = 0x70;
/// Of what the controller is connected to.
pub const USB_MUXING: u64 = 0x74;
/// Of what takes the place of the signals for the supply.
pub const USB_PWR: u64 = 0x78;
/// Of the wires, driven by hand.
pub const USBPHY_DIRECT: u64 = 0x7C;
/// Of which of them are.
pub const USBPHY_DIRECT_OVERRIDE: u64 = 0x80;
/// Of the strength of two resistors.
pub const USBPHY_TRIM: u64 = 0x84;
/// Of the causes that there are.
pub const INTR: u64 = 0x8C;
/// Of those that interrupt.
pub const INTE: u64 = 0x90;
/// Of those that are made to.
pub const INTF: u64 = 0x94;
/// Of those that do.
pub const INTS: u64 = 0x98;

/// The bytes of the memory that the program and the controller share.
pub const MEMORY: usize = 4096;
/// Where the word is in it that hands over the buffer of endpoint 0 to the host. One for the other direction follows, and
/// then those of the other endpoints.
pub const BUFFER_CONTROL: usize = 0x80;
const BUFFER_CONTROLS_END: usize = 0x100;
/// Where the buffers of endpoint 0 begin.
pub const BUFFER_0: usize = 0x100;

// What can be written.
const DEVICE: u32 = 0x000F_007F;
const POLLED: u32 = 0x060F_007F;
const MAIN: u32 = 0x8000_0003;
const SIE: u32 = 0xFF07_BF5F;
const POLLS: u32 = 0xFFFE;
const PAUSES: u32 = 0x03FF_03FF;
const MUXING: u32 = 0xF;
const POWER: u32 = 0x3F;
const DIRECT: u32 = 0xFF77;
const OVERRIDE: u32 = 0x9FFF;
const TRIM: u32 = 0x1F1F;
const CAUSES: u32 = 0xF_FFFF;
const NUMBER: u32 = 0x7FF;
const ARMS: u32 = 3;

// MAIN_CTRL.
const HOST_NDEVICE: u32 = 1 << 1;
const CONTROLLER_EN: u32 = 1;

// SIE_CTRL.
const EP0_INT_STALL: u32 = 1 << 31;
const EP0_BUFFERS: u32 = 7 << 28;
const EP0_INT_NAK: u32 = 1 << 27;
const TRANSCEIVER_PD: u32 = 1 << 18;
const PULLUP_EN: u32 = 1 << 16;
const RESUME: u32 = 1 << 12;
const VBUS_EN: u32 = 1 << 11;
const START_TRANS: u32 = 1;
/// The bits that clear themselves.
const EVENTS: u32 = 1 << 13 | RESUME | 1 << 4 | START_TRANS;

// SIE_STATUS.
const DATA_SEQ_ERROR: u32 = 1 << 31;
const ACK_REC: u32 = 1 << 30;
const RX_TIMEOUT: u32 = 1 << 27;
const BIT_STUFF_ERROR: u32 = 1 << 25;
const CRC_ERROR: u32 = 1 << 24;
const BUS_RESET: u32 = 1 << 19;
const TRANS_COMPLETE: u32 = 1 << 18;
const SETUP_REC: u32 = 1 << 17;
const CONNECTED: u32 = 1 << 16;
const RESUMED: u32 = 1 << 11;
const VBUS_OVER_CURR: u32 = 1 << 10;
const SUSPENDED: u32 = 1 << 4;
const LINE_STATE: u32 = 2;
const VBUS_DETECTED: u32 = 1;

// USB_MUXING.
const TO_PHY: u32 = 1;

// USB_PWR: a value, and one place higher whether it is taken.
const OVERCURR_DETECT: u32 = 4;
const VBUS_DETECT: u32 = 2;
const VBUS_ENABLE: u32 = 0;

// USBPHY_DIRECT.
const RX_DM: u32 = 1 << 18;
const RX_DP: u32 = 1 << 17;
const RX_DD: u32 = 1 << 16;

// The causes of an interrupt.
const EP_STALL_NAK: u32 = 1 << 19;
const ABORT_DONE: u32 = 1 << 18;
const DEV_SOF: u32 = 1 << 17;
const DEV_SUSPEND: u32 = 1 << 14;
const DEV_CONN_DIS: u32 = 1 << 13;
const BUFFER_DONE: u32 = 1 << 4;
/// Those that are bits of `SIE_STATUS`, with their places in both.
const FROM_STATUS: [(u32, u32); 11] = [
    (16, SETUP_REC),
    (15, RESUMED),
    (12, BUS_RESET),
    (11, VBUS_DETECTED),
    (10, 1 << 29),
    (9, CRC_ERROR),
    (8, BIT_STUFF_ERROR),
    (7, 1 << 26),
    (6, RX_TIMEOUT),
    (5, DATA_SEQ_ERROR),
    (3, TRANS_COMPLETE),
];

// The word that says what an endpoint is.
const ENABLE: u32 = 1 << 31;
const DOUBLE: u32 = 1 << 30;
const EACH_BUFFER: u32 = 1 << 29;
const EVERY_TWO: u32 = 1 << 28;
const KIND: u32 = 26;
const ISOCHRONOUS: u32 = 1;
const ON_STALL: u32 = 1 << 17;
const ON_NAK: u32 = 1 << 16;
const PLACE: u32 = 0xFFC0;

// The word that hands over a buffer. The second buffer has its fields 16 places higher.
const FULL: u32 = 1 << 15;
const LAST: u32 = 1 << 14;
const IS_ODD: u32 = 1 << 13;
const RESET_SELECT: u32 = 1 << 12;
const STALL: u32 = 1 << 11;
const AVAILABLE: u32 = 1 << 10;
const LENGTH: u32 = 0x3FF;
/// How far the second buffer of an isochronous endpoint is from the first one: 128 bytes, or twice as many for each step.
const OFFSET: u32 = 27;

// Times, in cycles of 48 MHz.
const BIT: u32 = 4;
/// Before an answer.
const TURN: u32 = 4 * BIT;
/// Until an acknowledgement that has not begun does not come any more: after 16 bits, and before 18 (USB 2.0, §7.1.19.1).
const PATIENCE: u32 = 17 * BIT;
const MILLISECOND: u32 = 48_000;
const SUSPENDS_AFTER: u32 = 3 * MILLISECOND;
/// 2.5 µs.
const RESETS_AFTER: u32 = 120;
const WAKES_FOR: u32 = MILLISECOND;

/// The device and the endpoint that a packet is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct To {
    /// The address of the device.
    pub address: u8,
    /// The endpoint in it.
    pub endpoint: u8,
}

/// What a receiver finds wrong with a packet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Damage {
    /// Its checksum.
    Checksum,
    /// Seven equal bits in a row.
    Stuffing,
}

/// A packet on the wires.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Packet {
    /// A frame begins, one each millisecond, and has this number.
    Frame(u16),
    /// Eight bytes follow that say what the host wants.
    Setup(To),
    /// Data follows for the device.
    Out(To),
    /// The device may send data.
    In(To),
    /// Data. Two kinds of it take turns, so that a packet that comes twice is noticed: is it the second kind, `DATA1`?
    Data(bool, Vec<u8>),
    /// The data has come.
    Ack,
    /// Not now.
    Nak,
    /// Never.
    Stall,
    /// One that nobody can read.
    Broken(Damage),
}

impl Packet {
    /// How many bits it takes on the wires: the pattern before it, a name, what it says, a checksum, and its end (USB 2.0, §8.3 and §8.4).
    #[must_use]
    pub fn bits(&self) -> u32 {
        let content = match self {
            Self::Data(_, bytes) => 8 * bytes.len() as u32 + 16,
            Self::Ack | Self::Nak | Self::Stall => 0,
            _ => 16,
        };
        8 + 8 + content + 3
    }
}

/// What a host does with the wires, and for how many bits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Drive {
    /// Nothing.
    Rest(u32),
    /// It holds both low, which resets the device.
    Reset(u32),
    /// It wakes the device.
    Resume(u32),
    /// It sends a packet.
    Send(Packet),
}

/// What a device does with the wires beside its answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pull {
    /// Nothing: no device is there.
    Nothing,
    /// It pulls one of them up, as a device of the full speed does.
    Up,
    /// It wakes the host.
    Wakes,
}

/// What is at the other end of the cable.
pub trait Host {
    /// What it does next. It is asked when the last stretch is over, or when what the device does has changed while the bus was at rest.
    fn next(&mut self, pull: Pull) -> Drive;
    /// What the device answers to a packet that lets it speak: at the end of the answer, or at once if there will be none. A host waits for
    /// 18 bits before it takes a silence for one.
    fn hears(&mut self, answer: Option<Packet>);
}

/// Nobody: the connector is empty. A computer that is put there later is noticed within a millisecond.
#[derive(Clone, Copy, Debug, Default)]
pub struct Unplugged;

impl Host for Unplugged {
    fn next(&mut self, _: Pull) -> Drive {
        Drive::Rest(MILLISECOND / BIT)
    }

    fn hears(&mut self, _: Option<Packet>) {}
}

/// What a program did that no register tells it, by how often.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Notes {
    /// A buffer was handed over in one write with its length or its kind (§4.1.2.7.4 warns of that).
    pub at_once: u64,
    /// It wanted a host.
    pub host: u64,
    /// The host began an exchange with this device: a setup packet, or a wish to send or to have data. No doing of the program; a chip compares
    /// its clocks at these times.
    pub exchanges: u64,
}

/// What is on the wires now.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Phase {
    Rests,
    Resets,
    Resumes,
    Hears(Packet),
    Answers(Packet),
}

/// What the controller waits for. A line is an endpoint and a direction: endpoint 1 to the host is 2, and from the host 3.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Waits {
    ForNothing,
    /// The eight bytes.
    ForSetup,
    /// Data for a line.
    ForData(usize),
    /// The host has the data of a buffer, and has not said so yet.
    ForAck(Used),
    /// The answer to data that is stored is still on its way.
    ToTell(Used),
}

/// A buffer that has been used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Used {
    line: usize,
    /// The second one of two.
    is_second: bool,
    length: u32,
    is_odd: bool,
    /// What the endpoint was when the packet came.
    control: u32,
}

/// How far the controller is with its host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Link {
    /// There was no bus reset yet.
    None,
    Resets,
    Connected,
}

/// The controller, with the memory that it shares with the program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Usb {
    memory: Vec<u8>,
    addresses: [u32; 16],
    main: u32,
    sie: u32,
    /// What has happened and stays until it is cleared.
    status: u32,
    polls: u32,
    done: u32,
    /// Which lines have the second buffer done, and which have both.
    second: u32,
    both: u32,
    abort: u32,
    /// Those that are told to stop and have a packet under way, and those that have stopped.
    stopping: u32,
    aborted: u32,
    arms: u32,
    pauses: u32,
    refused: u32,
    muxing: u32,
    power: u32,
    direct: u32,
    overrides: u32,
    trim: u32,
    enabled: u32,
    forced: u32,
    frame: u32,
    /// The causes of an interrupt that are nowhere else.
    changes: u32,
    /// The lines whose second buffer comes next.
    selects: u32,
    link: Link,
    is_suspended: bool,
    /// The two signals for the supply, as they come from pins.
    has_power: bool,
    has_too_much: bool,
    phase: Phase,
    /// The cycles that are left of it.
    left: u32,
    /// For how long the bus has been at rest, and for how long it is held low.
    rest: u32,
    low: u32,
    /// For how long the device still wakes its host.
    wakes: u32,
    waits: Waits,
    off_map: u64,
    notes: Notes,
}

impl Default for Usb {
    fn default() -> Self {
        Self::new()
    }
}

impl Usb {
    /// The controller when power is applied.
    #[must_use]
    pub fn new() -> Self {
        Self {
            memory: vec![0xFF; MEMORY],
            addresses: [0; 16],
            main: 0,
            sie: 0,
            status: 0,
            polls: 0,
            done: 0,
            second: 0,
            both: 0,
            abort: 0,
            stopping: 0,
            aborted: 0,
            arms: 0,
            pauses: 0x0010_0010,
            refused: 0,
            muxing: 0,
            power: 0,
            direct: 0,
            overrides: 0,
            trim: 0x1F1F,
            enabled: 0,
            forced: 0,
            frame: 0,
            changes: 0,
            selects: 0,
            link: Link::None,
            is_suspended: false,
            has_power: false,
            has_too_much: false,
            phase: Phase::Rests,
            left: 0,
            rest: 0,
            low: 0,
            wakes: 0,
            waits: Waits::ForNothing,
            off_map: 0,
            notes: Notes::default(),
        }
    }

    /// Reset the block. The memory stays, and so does what comes from outside.
    pub fn reset(&mut self) {
        *self = Self {
            memory: std::mem::take(&mut self.memory),
            has_power: self.has_power,
            has_too_much: self.has_too_much,
            off_map: self.off_map,
            notes: self.notes,
            ..Self::new()
        };
    }

    /// The signals for the supply, as two pins have them: whether the cable has power, and whether too much of it is drawn.
    pub fn set_supply(&mut self, has_power: bool, has_too_much: bool) {
        (self.has_power, self.has_too_much) = (has_power, has_too_much);
        self.settles(self.pull());
    }

    /// The signal that turns the supply of a cable on, for a host.
    #[must_use]
    pub fn gives_power(&self) -> bool {
        self.instead(VBUS_ENABLE, self.sie & VBUS_EN != 0)
    }

    /// Let `cycles` cycles of `clk_usb` pass.
    pub fn advance(&mut self, mut cycles: u64, host: &mut dyn Host) {
        while cycles > 0 {
            if self.left == 0 {
                self.begins(host);
            }
            let step = u64::from(self.next()).min(cycles) as u32;
            cycles -= u64::from(step);
            self.passes(step);
            if self.left == 0 {
                self.ends(host);
            }
        }
    }

    /// Whether the block requests its interrupt.
    #[must_use]
    pub fn is_requested(&self) -> bool {
        self.interrupts() != 0
    }

    /// Whether it hears a host, shows itself to it, and may interrupt.
    #[must_use]
    pub fn listens(&self) -> bool {
        self.is_on() && self.pull() != Pull::Nothing && self.enabled != 0
    }

    /// Whether a computer at the cable would see that a device is there.
    #[must_use]
    pub fn is_shown(&self) -> bool {
        self.pull() == Pull::Up
    }

    /// Whether it will interrupt by itself, with nobody at the cable: because the bus is at rest for long enough.
    #[must_use]
    pub fn will_tell(&self) -> bool {
        self.listens() && !self.is_suspended && self.enabled & DEV_SUSPEND != 0
    }

    /// What a program did that no register tells it.
    #[must_use]
    pub const fn notes(&self) -> Notes {
        self.notes
    }

    /// The accesses that reached no register, and that a guest cannot see.
    #[must_use]
    pub const fn off_map(&self) -> u64 {
        self.off_map
    }

    /// The memory that the program and the controller share.
    #[must_use]
    pub fn memory(&self) -> &[u8] {
        &self.memory
    }

    /// A guest load of `width` at `offset` of the memory, in raw bits.
    ///
    /// # Errors
    /// [`Failure::Misaligned`] for an offset that is not a multiple of the width, and [`Failure::AccessFault`] for more than 32 bits.
    ///
    /// # Panics
    /// If `offset` is not in the memory.
    pub fn load_memory(&self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        up_to_a_word(offset, width)?;
        Ok(part(self.word(offset as usize & !3), offset, width))
    }

    /// A guest store of the low `width` bits of `data` at `offset` of the memory. Only these bytes are written.
    ///
    /// # Errors
    /// As [`Self::load_memory`]; a refused store changes nothing.
    ///
    /// # Panics
    /// As [`Self::load_memory`].
    pub fn store_memory(
        &mut self,
        offset: u64,
        width: AccessWidth,
        data: u64,
    ) -> Result<(), Failure> {
        up_to_a_word(offset, width)?;
        let (at, bytes) = (offset as usize, width.bytes() as usize);
        let before = self.word(at & !3);
        self.memory[at..at + bytes].copy_from_slice(&data.to_le_bytes()[..bytes]);
        if (BUFFER_CONTROL..BUFFER_CONTROLS_END).contains(&at) {
            let changed = before ^ self.word(at & !3);
            let given = changed & !before;
            for half in [0, 16] {
                let is_given = given >> half & AVAILABLE != 0;
                let others = changed >> half & 0xFFFF & !(AVAILABLE | STALL);
                self.notes.at_once += u64::from(is_given && others != 0);
            }
        }
        Ok(())
    }

    fn word(&self, at: usize) -> u32 {
        u32::from_le_bytes(std::array::from_fn(|n| self.memory[at + n]))
    }

    /// A signal for the supply, or what a program has put in its place.
    const fn instead(&self, place: u32, signal: bool) -> bool {
        if self.power & 2 << place != 0 {
            self.power >> place & 1 != 0
        } else {
            signal
        }
    }

    /// Whether the controller works as a device, and has a cable. Whether it is connected to the wires, [`Self::pull`] says.
    const fn is_on(&self) -> bool {
        self.main & (HOST_NDEVICE | CONTROLLER_EN) == CONTROLLER_EN
            && self.sie & TRANSCEIVER_PD == 0
            && self.instead(VBUS_DETECT, self.has_power)
    }

    const fn pull(&self) -> Pull {
        if self.sie & PULLUP_EN == 0 || self.muxing & TO_PHY == 0 {
            Pull::Nothing
        } else if self.wakes > 0 {
            Pull::Wakes
        } else {
            Pull::Up
        }
    }

    /// Bring into agreement what a write or a signal may have changed. `before` is what the device did with the wires.
    fn settles(&mut self, before: Pull) {
        let now = self.pull();
        if now != before {
            self.rest = 0;
            if self.phase == Phase::Rests {
                self.left = 0;
            }
        }
        if !self.is_on() || now == Pull::Nothing {
            self.goes_to(Link::None);
            self.suspends(false);
            self.waits = Waits::ForNothing;
        }
        self.aborts();
    }

    fn goes_to(&mut self, link: Link) {
        if (self.link == Link::Connected) != (link == Link::Connected) {
            self.changes |= DEV_CONN_DIS;
        }
        self.link = link;
    }

    fn suspends(&mut self, is_suspended: bool) {
        if self.is_suspended != is_suspended {
            self.changes |= DEV_SUSPEND;
        }
        self.is_suspended = is_suspended;
    }

    /// The host says what it does next.
    fn begins(&mut self, host: &mut dyn Host) {
        let (phase, bits) = match host.next(self.pull()) {
            Drive::Rest(bits) => (Phase::Rests, bits),
            Drive::Reset(bits) => (Phase::Resets, bits),
            Drive::Resume(bits) => (Phase::Resumes, bits),
            Drive::Send(packet) => {
                let bits = packet.bits();
                (Phase::Hears(packet), bits)
            }
        };
        if self.link == Link::Resets && phase != Phase::Resets {
            self.goes_to(Link::Connected);
        }
        if self.is_suspended && matches!(phase, Phase::Resumes | Phase::Hears(_)) {
            self.suspends(false);
            self.status |= RESUMED;
        }
        (self.phase, self.left) = (phase, bits.max(1).saturating_mul(BIT));
    }

    /// The cycles until the host or the device does something else with the wires. What time alone brings, such as a reset or the end of the
    /// patience, is noticed behind them: until then nothing depends on it.
    fn next(&self) -> u32 {
        if self.wakes > 0 {
            self.left.min(self.wakes)
        } else {
            self.left
        }
    }

    /// Cycles pass in which nothing happens but at their end.
    fn passes(&mut self, step: u32) {
        self.left -= step;
        let is_at_rest = self.phase == Phase::Rests && self.wakes == 0;
        self.rest = if is_at_rest {
            self.rest.saturating_add(step)
        } else {
            0
        };
        self.low = if self.phase == Phase::Resets {
            self.low.saturating_add(step)
        } else {
            0
        };
        if self.wakes > 0 {
            let before = self.pull();
            self.wakes -= step;
            self.settles(before);
        }
        if self.rest >= PATIENCE {
            self.gives_up();
        }
        if !self.is_on() || self.pull() == Pull::Nothing {
            return;
        }
        if self.rest >= SUSPENDS_AFTER {
            self.suspends(true);
        }
        if self.low >= RESETS_AFTER && self.link != Link::Resets {
            self.status |= BUS_RESET;
            self.goes_to(Link::Resets);
            self.suspends(false);
            self.waits = Waits::ForNothing;
            self.aborts();
        }
    }

    /// What was to come has not come.
    fn gives_up(&mut self) {
        if matches!(self.waits, Waits::ForAck(_)) {
            self.status |= RX_TIMEOUT;
        }
        self.waits = Waits::ForNothing;
        self.aborts();
    }

    /// The stretch is over.
    fn ends(&mut self, host: &mut dyn Host) {
        match std::mem::replace(&mut self.phase, Phase::Rests) {
            Phase::Hears(packet) => {
                let lets_speak = matches!(packet, Packet::In(_) | Packet::Data(..));
                let answer = self.receives(packet);
                self.aborts();
                if let Some(answer) = answer {
                    self.left = TURN + answer.bits() * BIT;
                    self.phase = Phase::Answers(answer);
                } else if lets_speak {
                    host.hears(None);
                }
            }
            Phase::Answers(answer) => {
                if let Waits::ToTell(used) = self.waits {
                    self.waits = Waits::ForNothing;
                    self.is_used(used);
                    self.aborts();
                }
                host.hears(Some(answer));
            }
            _ => {}
        }
    }

    /// A packet has come. The answer is what the device says to it.
    fn receives(&mut self, packet: Packet) -> Option<Packet> {
        let waits = std::mem::replace(&mut self.waits, Waits::ForNothing);
        if self.link != Link::Connected {
            return None;
        }
        if let Waits::ForAck(used) = waits {
            if packet == Packet::Ack {
                self.status |= ACK_REC;
                self.is_used(used);
                return None;
            }
            self.status |= RX_TIMEOUT;
        }
        let address = self.addresses[0] & 0x7F;
        let is_mine = |to: To| u32::from(to.address) == address;
        if let Packet::Setup(to) | Packet::Out(to) | Packet::In(to) = packet {
            self.notes.exchanges += u64::from(is_mine(to));
        }
        match packet {
            Packet::Frame(number) => {
                self.frame = u32::from(number) & NUMBER;
                self.changes |= DEV_SOF;
            }
            Packet::Setup(to) if is_mine(to) && to.endpoint == 0 => self.waits = Waits::ForSetup,
            Packet::Out(to) if is_mine(to) => {
                self.waits = Waits::ForData(2 * usize::from(to.endpoint % 16) + 1);
            }
            Packet::In(to) if is_mine(to) => return self.gives(2 * usize::from(to.endpoint % 16)),
            Packet::Data(is_odd, bytes) => match waits {
                Waits::ForSetup => return self.is_asked(is_odd, &bytes),
                Waits::ForData(line) => return self.takes(line, is_odd, &bytes),
                _ => {}
            },
            Packet::Broken(Damage::Checksum) => self.status |= CRC_ERROR,
            Packet::Broken(Damage::Stuffing) => self.status |= BIT_STUFF_ERROR,
            _ => {}
        }
        None
    }

    /// The eight bytes that say what the host wants.
    fn is_asked(&mut self, is_odd: bool, bytes: &[u8]) -> Option<Packet> {
        if is_odd {
            self.status |= DATA_SEQ_ERROR;
            return None;
        }
        if bytes.len() != 8 {
            return None;
        }
        self.memory[..8].copy_from_slice(bytes);
        self.status |= SETUP_REC;
        self.arms = 0;
        Some(Packet::Ack)
    }

    /// What the endpoint of a line is. Endpoint 0 has no such word, and its controls stand elsewhere.
    fn control(&self, line: usize) -> u32 {
        if line > 1 {
            return self.word(4 * line);
        }
        let on = |bit: u32, then: u32| if self.sie & bit != 0 { then } else { 0 };
        let refusals = on(EP0_INT_STALL, ON_STALL) | on(EP0_INT_NAK, ON_NAK);
        ENABLE | self.sie & EP0_BUFFERS | refusals | BUFFER_0 as u32
    }

    /// Which buffer of a line comes now, and the half of its word that is for it.
    fn buffer(&mut self, line: usize, control: u32) -> (bool, u32) {
        let word = self.word(BUFFER_CONTROL + 4 * line);
        if word & RESET_SELECT != 0 {
            self.selects &= !(1 << line);
        }
        let is_second = control & DOUBLE != 0 && self.selects >> line & 1 != 0;
        (is_second, word >> (16 * u32::from(is_second)) & 0xFFFF)
    }

    /// Where in the memory a byte of a buffer is.
    fn place(&self, line: usize, control: u32, is_second: bool) -> usize {
        let apart = match control >> KIND & 3 {
            ISOCHRONOUS => 128 << (self.word(BUFFER_CONTROL + 4 * line) >> OFFSET & 3),
            _ => 64,
        };
        (control & PLACE) as usize + if is_second { apart } else { 0 }
    }

    /// The answer of an endpoint that will not, or that cannot yet.
    fn refuses(&mut self, line: usize, control: u32, answer: Packet) -> Option<Packet> {
        let tells = if answer == Packet::Stall {
            ON_STALL
        } else {
            ON_NAK
        };
        if control & tells != 0 {
            self.refused |= 1 << line;
        }
        Some(answer)
    }

    /// Whether a line refuses. Endpoint 0 needs a second bit for it.
    fn stalls(&self, line: usize) -> bool {
        let is_armed = line > 1 || self.arms >> line & 1 != 0;
        self.word(BUFFER_CONTROL + 4 * line) & STALL != 0 && is_armed
    }

    /// The host asks for data.
    fn gives(&mut self, line: usize) -> Option<Packet> {
        let control = self.control(line);
        let is_isochronous = control >> KIND & 3 == ISOCHRONOUS;
        if control & ENABLE == 0 {
            return None;
        }
        let is_aborted = self.abort >> line & 1 != 0;
        if !is_aborted && self.stalls(line) {
            return self.refuses(line, control, Packet::Stall);
        }
        let (is_second, half) = self.buffer(line, control);
        if is_aborted || half & (AVAILABLE | FULL) != AVAILABLE | FULL {
            return if is_isochronous {
                None
            } else {
                self.refuses(line, control, Packet::Nak)
            };
        }
        let (length, is_odd) = (half & LENGTH, half & IS_ODD != 0 && !is_isochronous);
        let at = self.place(line, control, is_second);
        let bytes = (at..at + length as usize)
            .map(|at| self.memory[at % MEMORY])
            .collect();
        let used = Used {
            line,
            is_second,
            length,
            is_odd,
            control,
        };
        self.waits = if is_isochronous {
            Waits::ToTell(used)
        } else {
            Waits::ForAck(used)
        };
        Some(Packet::Data(is_odd, bytes))
    }

    /// The host brings data.
    fn takes(&mut self, line: usize, is_odd: bool, bytes: &[u8]) -> Option<Packet> {
        let control = self.control(line);
        let is_isochronous = control >> KIND & 3 == ISOCHRONOUS;
        if control & ENABLE == 0 {
            return None;
        }
        let is_aborted = self.abort >> line & 1 != 0;
        if !is_aborted && self.stalls(line) {
            return self.refuses(line, control, Packet::Stall);
        }
        let (is_second, half) = self.buffer(line, control);
        if is_aborted || half & (AVAILABLE | FULL) != AVAILABLE {
            return if is_isochronous {
                None
            } else {
                self.refuses(line, control, Packet::Nak)
            };
        }
        if !is_isochronous && is_odd != (half & IS_ODD != 0) {
            self.status |= DATA_SEQ_ERROR;
            return Some(Packet::Ack);
        }
        let at = self.place(line, control, is_second);
        for (n, byte) in bytes.iter().enumerate() {
            self.memory[(at + n) % MEMORY] = *byte;
        }
        let used = Used {
            line,
            is_second,
            length: bytes.len() as u32 & LENGTH,
            is_odd,
            control,
        };
        if is_isochronous {
            self.is_used(used);
            return None;
        }
        self.waits = Waits::ToTell(used);
        Some(Packet::Ack)
    }

    /// A buffer is done: its word says so, and perhaps an interrupt.
    fn is_used(&mut self, used: Used) {
        let Used {
            line,
            is_second,
            length,
            is_odd,
            control,
        } = used;
        let bit = 1 << line;
        let at = BUFFER_CONTROL + 4 * line + if is_second { 2 } else { 0 };
        let last = u32::from(u16::from_le_bytes([self.memory[at], self.memory[at + 1]])) & LAST;
        let full = if line % 2 == 1 { FULL } else { 0 };
        let half = full | last | if is_odd { IS_ODD } else { 0 } | length;
        self.memory[at..at + 2].copy_from_slice(&(half as u16).to_le_bytes());
        if last != 0 {
            self.status |= TRANS_COMPLETE;
        }
        let is_double = control & DOUBLE != 0;
        if is_double {
            self.selects ^= bit;
        }
        if control & EACH_BUFFER != 0 || control & EVERY_TWO != 0 && is_double && is_second {
            self.is_done(bit, is_second);
        }
    }

    fn is_done(&mut self, bit: u32, is_second: bool) {
        let place = if is_second { bit } else { 0 };
        if self.done & bit == 0 {
            self.done |= bit;
            self.second = self.second & !bit | place;
        } else if self.second & bit != place {
            self.both |= bit;
        }
    }

    /// Buffers have been dealt with. If the other one of two is done as well, the bit is set again.
    fn dealt_with(&mut self, bits: u32) {
        let again = self.done & bits & self.both;
        self.done = self.done & !bits | again;
        self.both &= !again;
        self.second ^= again;
    }

    /// The lines that were told to stop have done so, but for one with a packet under way.
    fn aborts(&mut self) {
        let busy = match self.waits {
            Waits::ForData(line) => 1 << line,
            Waits::ForAck(used) | Waits::ToTell(used) => 1 << used.line,
            Waits::ForNothing | Waits::ForSetup => 0,
        };
        let idle = self.stopping & !busy;
        self.aborted |= idle;
        self.stopping &= busy;
    }

    fn status(&self) -> u32 {
        let flag = |is_set: bool, bit: u32| if is_set { bit } else { 0 };
        let line = match self.wires() {
            (false, false) => 0,
            (true, _) => 1,
            _ => 2,
        };
        self.status
            | flag(self.link == Link::Connected, CONNECTED)
            | flag(self.is_suspended, SUSPENDED)
            | flag(
                self.instead(OVERCURR_DETECT, self.has_too_much),
                VBUS_OVER_CURR,
            )
            | flag(self.instead(VBUS_DETECT, self.has_power), VBUS_DETECTED)
            | line << LINE_STATE
    }

    /// The levels of the two wires, that which a device of the full speed pulls up first.
    fn wires(&self) -> (bool, bool) {
        match (&self.phase, self.pull()) {
            (Phase::Resets, _) | (_, Pull::Nothing) => (false, false),
            (Phase::Resumes, _) | (_, Pull::Wakes) => (false, true),
            _ => (true, false),
        }
    }

    fn causes(&self) -> u32 {
        let status = self.status();
        let flag = |is_set: bool, bit: u32| if is_set { bit } else { 0 };
        let from = FROM_STATUS.iter();
        from.fold(self.changes, |all, (place, bit)| {
            all | flag(status & bit != 0, 1 << place)
        }) | flag(self.refused != 0, EP_STALL_NAK)
            | flag(self.aborted != 0, ABORT_DONE)
            | flag(self.done != 0, BUFFER_DONE)
    }

    fn interrupts(&self) -> u32 {
        if self.enabled == 0 {
            self.forced
        } else {
            self.causes() & self.enabled | self.forced
        }
    }

    fn write_controls(&mut self, sie: u32) {
        self.sie = sie & !EVENTS;
        self.notes.host += u64::from(sie & START_TRANS != 0);
        if sie & RESUME != 0 && self.is_suspended {
            self.wakes = WAKES_FOR;
        }
    }
}

impl Block for Usb {
    fn read(&mut self, offset: u64) -> Option<u32> {
        Some(match offset {
            ADDR_ENDP..=ADDR_ENDP15 => self.addresses[offset as usize / 4],
            MAIN_CTRL => self.main,
            SOF_RD => {
                self.changes &= !DEV_SOF;
                self.frame
            }
            SIE_CTRL => self.sie,
            SIE_STATUS => self.status(),
            INT_EP_CTRL => self.polls,
            BUFF_STATUS => self.done,
            BUFF_CPU_SHOULD_HANDLE => self.second & self.done,
            EP_ABORT => self.abort,
            EP_ABORT_DONE => self.aborted,
            EP_STALL_ARM => self.arms,
            NAK_POLL => self.pauses,
            EP_STATUS_STALL_NAK => self.refused,
            USB_MUXING => self.muxing,
            USB_PWR => self.power,
            USBPHY_DIRECT => {
                let (plus, minus) = self.wires();
                let flag = |is_set: bool, bit: u32| if is_set { bit } else { 0 };
                self.direct | flag(plus, RX_DP | RX_DD) | flag(minus, RX_DM)
            }
            USBPHY_DIRECT_OVERRIDE => self.overrides,
            USBPHY_TRIM => self.trim,
            INTR => self.causes(),
            INTE => self.enabled,
            INTF => self.forced,
            INTS => self.interrupts(),
            _ => return None,
        })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        let before = self.pull();
        let of = |old: u32, mask: u32| change.of(old, data) & mask;
        match offset {
            ADDR_ENDP => self.addresses[0] = of(self.addresses[0], DEVICE),
            ADDR_ENDP1..=ADDR_ENDP15 => {
                let at = offset as usize / 4;
                self.addresses[at] = of(self.addresses[at], POLLED);
            }
            MAIN_CTRL => {
                let was = self.main;
                self.main = of(was, MAIN);
                self.notes.host += u64::from(self.main & !was & HOST_NDEVICE != 0);
            }
            SOF_WR => {}
            SIE_CTRL => self.write_controls(of(self.sie, SIE)),
            SIE_STATUS => {
                self.status &= !data;
                if data & CONNECTED != 0 {
                    self.changes &= !DEV_CONN_DIS;
                }
                if data & SUSPENDED != 0 {
                    self.changes &= !DEV_SUSPEND;
                }
            }
            INT_EP_CTRL => self.polls = of(self.polls, POLLS),
            BUFF_STATUS => self.dealt_with(data),
            EP_ABORT => {
                let was = self.abort;
                self.abort = of(was, u32::MAX);
                self.stopping = (self.stopping | !was) & self.abort;
            }
            EP_ABORT_DONE => self.aborted &= !data,
            EP_STALL_ARM => self.arms = of(self.arms, ARMS),
            NAK_POLL => self.pauses = of(self.pauses, PAUSES),
            EP_STATUS_STALL_NAK => self.refused &= !data,
            USB_MUXING => self.muxing = of(self.muxing, MUXING),
            USB_PWR => self.power = of(self.power, POWER),
            USBPHY_DIRECT => self.direct = of(self.direct, DIRECT),
            USBPHY_DIRECT_OVERRIDE => self.overrides = of(self.overrides, OVERRIDE),
            USBPHY_TRIM => self.trim = of(self.trim, TRIM),
            INTE => self.enabled = of(self.enabled, CAUSES),
            INTF => self.forced = of(self.forced, CAUSES),
            _ => return None,
        }
        self.settles(before);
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
