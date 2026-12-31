//! A computer at the other end of a USB cable. It gives a device an address, reads what it is, and opens the serial port
//! that it finds in it, as an operating system and a terminal program do together.
//!
//! It is laboratory equipment and no model of a certain computer. What it does stands in the standard of the bus
//! (USB 2.0) and in that of serial ports over it (CDC 1.2 with its subclass PSTN 1.2):
//!
//! - A device that pulls a wire up is left alone for 100 ms (§7.1.7.3), reset for 50 ms (§7.1.7.5), and left alone for
//!   10 ms more (§9.2.6.2).
//! - From then on a frame begins every millisecond (§8.4.3). An endpoint that puts the host off is asked again in the next one.
//! - It asks for the first eight bytes of what the device is, gives it the address 1, waits for 2 ms (§9.2.6.3), and asks
//!   for the rest, for the first configuration, and for the names of the maker and of the product. Then it sets the
//!   configuration.
//! - If there is a serial port (class 2, subclass 2), it sets it to 115,200 characters of 8 bits without parity, and says
//!   that a terminal is there. A program sees by this that somebody listens.
//! - A device that does not answer three times in a row (§10.2.6), or that refuses what it has to do, is given up. So is
//!   one that puts a request off for 5 seconds (§9.2.6.1).
//!
//! It never lets the bus sleep.
use crate::rp2040_usb::{Drive, Host, Packet, Pull, To};
use std::collections::VecDeque;

/// The bits of a frame, which takes a millisecond.
const FRAME: u32 = 12_000;
/// Before a device that has just come is reset, in frames.
const SETTLES: u32 = 100;
const RESETS: u32 = 50;
const RECOVERS: u32 = 10;
/// After it has its address.
const MOVES: u32 = 2;
/// The bits between two packets of the host (§7.1.18.1: 2 at least), and between one and its answer, as [`crate::rp2040_usb`] has it.
const GAP: u32 = 3;
const TURN: u32 = 4;
/// How long a silence is no answer (§7.1.19.1).
const SILENCE: u32 = 18;
/// What the longest exchange needs: three packets with 64 bytes in one of them.
const ROOM: u32 = 640;
const LONGEST: usize = 64;
/// The frames for which a request may be put off.
const PATIENCE: u32 = 5_000;
const ERRORS: u32 = 3;
const ADDRESS: u8 = 1;

// The kinds of a request, its codes, and what can be asked for (§9.4, §9.5).
const TO_HOST: u8 = 0x80;
const TO_PORT: u8 = 0x21;
const SET_ADDRESS: u8 = 5;
const GET_DESCRIPTOR: u8 = 6;
const SET_CONFIGURATION: u8 = 9;
const SET_LINE_CODING: u8 = 0x20;
const SET_CONTROL_LINE_STATE: u8 = 0x22;
const DEVICE: u8 = 1;
const CONFIGURATION: u8 = 2;
const STRING: u8 = 3;
const INTERFACE: u8 = 4;
const ENDPOINT: u8 = 5;
const OF_A_CLASS: u8 = 0x24;
const UNION: u8 = 6;
/// 115,200 characters in a second, one stop bit, no parity, 8 bits.
const CODING: [u8; 7] = [0x00, 0xC2, 0x01, 0x00, 0, 0, 8];
/// A terminal is there, and it hears.
const LINES: u16 = 3;

/// What a device says that it is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Device {
    /// The number of its maker.
    pub vendor: u16,
    /// The number that the maker has given to the product.
    pub product: u16,
    /// Who made it, in its own words. Empty if it does not say.
    pub maker: String,
    /// What it is, in its own words.
    pub name: String,
}

/// Why the computer has given a device up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// It did not answer, three times in a row.
    Silent,
    /// It put the host off for 5 seconds.
    TooSlow,
    /// It refused something that every device has to do.
    Refuses,
    /// What it says about itself does not fit together.
    Unreadable,
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Silent => "it did not answer, three times in a row",
            Self::TooSlow => "it put a request off for 5 seconds",
            Self::Refuses => "it refused a request that every device has to serve",
            Self::Unreadable => "what it tells about itself does not fit together",
        })
    }
}

/// How far the computer is with what is at the cable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Away,
    Settles,
    Resets,
    Runs,
}

/// What the computer wants to know or to have done, in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ask {
    Size,
    Address,
    Device,
    Head,
    Configuration,
    Language,
    Maker,
    Name,
    Configure,
    Coding,
    Lines,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Setup,
    Data,
    Status,
}

/// A request to endpoint 0.
#[derive(Clone, Debug)]
struct Job {
    ask: Ask,
    setup: [u8; 8],
    /// What goes to the device, or what has come from it. What goes fits into one packet.
    data: Vec<u8>,
    part: Part,
    is_odd: bool,
    /// The frames for which it was put off.
    waited: u32,
}

/// An endpoint of the serial port.
#[derive(Clone, Copy, Debug)]
struct Pipe {
    endpoint: u8,
    size: usize,
    is_odd: bool,
}

/// The serial port of a device.
#[derive(Clone, Copy, Debug)]
struct Port {
    interface: u8,
    /// Where it tells changes of its lines, and after how many frames it wants to be asked again.
    notices: Option<(Pipe, u32)>,
    from: Pipe,
    to: Pipe,
}

/// With whom the computer speaks now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum With {
    Nobody,
    Control,
    Notices,
    From,
    /// So many characters go to the port.
    To(usize),
}

/// The computer, with a terminal program that waits for a serial port.
#[derive(Clone, Debug)]
pub struct Computer {
    stage: Stage,
    /// What it does next with the wires.
    plan: VecDeque<Drive>,
    /// The number of the frame, and the bits of it that are over.
    number: u16,
    used: u32,
    /// The frames for which it leaves the device alone.
    rests: u32,
    address: u8,
    size: usize,
    job: Option<Job>,
    with: With,
    /// Who has put it off in this frame: endpoint 0, the notices, and the two directions of the port.
    is_put_off: [bool; 4],
    errors: u32,
    device: Device,
    /// The numbers of the two names, and their language.
    names: [u8; 2],
    language: u16,
    /// The number of the first configuration, and how many bytes tell what is in it.
    configuration: u8,
    total: u16,
    port: Option<Port>,
    is_open: bool,
    failure: Option<Failure>,
    said: Vec<u8>,
    typed: VecDeque<u8>,
}

impl Default for Computer {
    fn default() -> Self {
        Self::new()
    }
}

impl Computer {
    /// A computer with nothing at its cable.
    #[must_use]
    pub fn new() -> Self {
        Self {
            stage: Stage::Away,
            plan: VecDeque::new(),
            number: 0,
            used: 0,
            rests: 0,
            address: 0,
            size: LONGEST,
            job: None,
            with: With::Nobody,
            is_put_off: [false; 4],
            errors: 0,
            device: Device::default(),
            names: [0; 2],
            language: 0,
            configuration: 0,
            total: 0,
            port: None,
            is_open: false,
            failure: None,
            said: Vec::new(),
            typed: VecDeque::new(),
        }
    }

    /// What the device says that it is, as soon as the computer has set it up.
    #[must_use]
    pub fn device(&self) -> Option<&Device> {
        let is_known = self.address != 0 && self.job.is_none();
        (is_known && self.failure.is_none()).then_some(&self.device)
    }

    /// Whether the serial port of the device is open.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.is_open
    }

    /// Why the computer has given the device up, if it has.
    #[must_use]
    pub const fn failure(&self) -> Option<Failure> {
        self.failure
    }

    /// All that has come over the serial port, also from a device that is gone.
    #[must_use]
    pub fn said(&self) -> &[u8] {
        &self.said
    }

    /// Characters that the user types. They wait until a port is open.
    pub fn type_in(&mut self, characters: &[u8]) {
        self.typed.extend(characters);
    }

    /// How many of them have not gone yet.
    #[must_use]
    pub fn waiting(&self) -> usize {
        self.typed.len()
    }

    /// The device is gone. What has come, and what was typed, stays.
    fn forgets(&mut self) {
        *self = Self {
            said: std::mem::take(&mut self.said),
            typed: std::mem::take(&mut self.typed),
            ..Self::new()
        };
    }

    fn fails(&mut self, failure: Failure) {
        self.failure = Some(failure);
        self.job = None;
        self.port = None;
        self.is_open = false;
    }

    fn sends(&mut self, packet: Packet) {
        self.plan.extend([Drive::Rest(GAP), Drive::Send(packet)]);
    }

    /// The next stretch of a frame.
    fn goes_on(&mut self) -> Drive {
        if self.used >= FRAME {
            self.used = 0;
        }
        if self.used == 0 {
            self.number = (self.number + 1) % 2048;
            self.rests = self.rests.saturating_sub(1);
            self.is_put_off = [false; 4];
            return Drive::Send(Packet::Frame(self.number));
        }
        if FRAME - self.used >= ROOM {
            self.with = self.chooses();
            self.speaks();
        }
        self.plan
            .pop_front()
            .unwrap_or(Drive::Rest(FRAME - self.used))
    }

    /// With whom it speaks next in this frame.
    fn chooses(&self) -> With {
        let is_ready = |who: usize| !self.is_put_off[who];
        if self.job.is_some() {
            return if self.rests == 0 && is_ready(0) {
                With::Control
            } else {
                With::Nobody
            };
        }
        let Some(port) = self.port else {
            return With::Nobody;
        };
        let is_time = |frames: u32| u32::from(self.number) % frames == 0;
        if is_ready(1) && port.notices.is_some_and(|(_, frames)| is_time(frames)) {
            With::Notices
        } else if is_ready(2) {
            With::From
        } else if is_ready(3) && !self.typed.is_empty() {
            With::To(self.typed.len().min(port.to.size))
        } else {
            With::Nobody
        }
    }

    /// The first packets of an exchange.
    fn speaks(&mut self) {
        let to = |endpoint: u8| To {
            address: self.address,
            endpoint,
        };
        let zero = to(0);
        let packets = match (self.with, &self.job, self.port) {
            (With::Control, Some(job), _) => {
                let is_to_host = job.setup[0] & TO_HOST != 0;
                match job.part {
                    Part::Setup => {
                        vec![Packet::Setup(zero), Packet::Data(false, job.setup.to_vec())]
                    }
                    Part::Data if is_to_host => vec![Packet::In(zero)],
                    Part::Data => {
                        vec![Packet::Out(zero), Packet::Data(true, job.data.clone())]
                    }
                    Part::Status if is_to_host => {
                        vec![Packet::Out(zero), Packet::Data(true, Vec::new())]
                    }
                    Part::Status => vec![Packet::In(zero)],
                }
            }
            (
                With::Notices,
                _,
                Some(Port {
                    notices: Some((pipe, _)),
                    ..
                }),
            ) => {
                vec![Packet::In(to(pipe.endpoint))]
            }
            (With::From, _, Some(port)) => vec![Packet::In(to(port.from.endpoint))],
            (With::To(count), _, Some(port)) => {
                let bytes = self.typed.iter().take(count).copied().collect();
                vec![
                    Packet::Out(to(port.to.endpoint)),
                    Packet::Data(port.to.is_odd, bytes),
                ]
            }
            _ => Vec::new(),
        };
        packets.into_iter().for_each(|packet| self.sends(packet));
    }

    /// The device has put the host off, or said nothing.
    fn puts_off(&mut self) {
        let who = match self.with {
            With::Nobody => return,
            With::Control => 0,
            With::Notices => 1,
            With::From => 2,
            With::To(_) => 3,
        };
        self.is_put_off[who] = true;
        if let (With::Control, Some(job)) = (self.with, &mut self.job) {
            job.waited += 1;
            if job.waited == PATIENCE {
                self.fails(Failure::TooSlow);
            }
        }
    }

    /// The device has said nothing where it had to.
    fn is_left_alone(&mut self) {
        self.plan.push_back(Drive::Rest(SILENCE));
        self.errors += 1;
        if self.errors == ERRORS {
            self.fails(Failure::Silent);
        } else {
            self.puts_off();
        }
    }

    /// The device refuses. It may refuse to tell a name, and to have its serial port set (PSTN 1.2, Table 4).
    fn is_refused(&mut self) {
        match self.job.take().map(|job| job.ask) {
            Some(Ask::Language) => self.asks(Ask::Configure),
            Some(ask @ (Ask::Maker | Ask::Name | Ask::Coding | Ask::Lines)) => self.goes_past(ask),
            _ => self.fails(Failure::Refuses),
        }
    }

    /// Data has come, of the kind that was due. A packet of the other kind is one that has come before.
    fn takes(&mut self, bytes: &[u8]) {
        match (self.with, &mut self.job, &mut self.port) {
            (With::Control, Some(job), _) if job.part == Part::Data => {
                job.data.extend(bytes);
                job.is_odd = !job.is_odd;
                job.waited = 0;
                let wanted = usize::from(u16::from_le_bytes([job.setup[6], job.setup[7]]));
                if bytes.len() < self.size || job.data.len() >= wanted {
                    job.part = Part::Status;
                }
            }
            (With::Control, Some(_), _) => self.is_done(),
            (
                With::Notices,
                _,
                Some(Port {
                    notices: Some((pipe, _)),
                    ..
                }),
            ) => {
                pipe.is_odd = !pipe.is_odd;
                self.is_put_off[1] = true;
            }
            (With::From, _, Some(port)) => {
                port.from.is_odd = !port.from.is_odd;
                self.said.extend(bytes);
            }
            _ => {}
        }
    }

    /// Whether data that comes now is of the second kind. The end of a request always is (USB 2.0, §8.5.3), and no request of this computer gives
    /// the device more than the one packet before it, so the kind that is due after the request itself is still due then.
    fn is_odd_due(&self) -> bool {
        match (self.with, &self.job, self.port) {
            (With::Control, Some(job), _) => job.is_odd,
            (
                With::Notices,
                _,
                Some(Port {
                    notices: Some((pipe, _)),
                    ..
                }),
            ) => pipe.is_odd,
            (_, _, Some(port)) => port.from.is_odd,
            _ => false,
        }
    }

    /// The device has what was sent.
    fn has_gone(&mut self) {
        match (self.with, &mut self.job, &mut self.port) {
            (With::Control, Some(job), _) => {
                job.waited = 0;
                match job.part {
                    Part::Setup => {
                        job.is_odd = true;
                        let is_short = job.setup[6..] == [0, 0];
                        job.part = if is_short { Part::Status } else { Part::Data };
                    }
                    Part::Data => job.part = Part::Status,
                    Part::Status => self.is_done(),
                }
            }
            (With::To(count), _, Some(port)) => {
                port.to.is_odd = !port.to.is_odd;
                self.typed.drain(..count);
            }
            _ => {}
        }
    }

    fn asks(&mut self, ask: Ask) {
        let get = |what: u8, index: u8, language: u16, length: u16| {
            let ([a, b], [c, d]) = (language.to_le_bytes(), length.to_le_bytes());
            [TO_HOST, GET_DESCRIPTOR, index, what, a, b, c, d]
        };
        let interface = self.port.map_or(0, |port| port.interface);
        let mut data = Vec::new();
        let setup = match ask {
            Ask::Size => get(DEVICE, 0, 0, 8),
            Ask::Address => [0, SET_ADDRESS, ADDRESS, 0, 0, 0, 0, 0],
            Ask::Device => get(DEVICE, 0, 0, 18),
            Ask::Head => get(CONFIGURATION, 0, 0, 9),
            Ask::Configuration => get(CONFIGURATION, 0, 0, self.total),
            Ask::Language => get(STRING, 0, 0, 255),
            Ask::Maker => get(STRING, self.names[0], self.language, 255),
            Ask::Name => get(STRING, self.names[1], self.language, 255),
            Ask::Configure => [0, SET_CONFIGURATION, self.configuration, 0, 0, 0, 0, 0],
            Ask::Coding => {
                data = CODING.to_vec();
                [
                    TO_PORT,
                    SET_LINE_CODING,
                    0,
                    0,
                    interface,
                    0,
                    CODING.len() as u8,
                    0,
                ]
            }
            Ask::Lines => [
                TO_PORT,
                SET_CONTROL_LINE_STATE,
                LINES as u8,
                0,
                interface,
                0,
                0,
                0,
            ],
        };
        self.job = Some(Job {
            ask,
            setup,
            data,
            part: Part::Setup,
            is_odd: false,
            waited: 0,
        });
    }

    /// A request is over, and the next one follows from what it has brought.
    fn is_done(&mut self) {
        let Some(Job { ask, data, .. }) = self.job.take() else {
            return;
        };
        let is_right = match ask {
            Ask::Size => {
                self.size = data.get(7).map_or(0, |size| usize::from(*size));
                matches!(self.size, 8 | 16 | 32 | 64)
            }
            Ask::Address => {
                self.address = ADDRESS;
                self.rests = MOVES + 1;
                true
            }
            Ask::Device => {
                let is_whole = data.len() == 18 && data[1] == DEVICE;
                if is_whole {
                    self.device.vendor = u16::from_le_bytes([data[8], data[9]]);
                    self.device.product = u16::from_le_bytes([data[10], data[11]]);
                    self.names = [data[14], data[15]];
                }
                is_whole
            }
            Ask::Head => {
                let is_whole = data.len() == 9 && data[1] == CONFIGURATION && data[5] != 0;
                if is_whole {
                    self.total = u16::from_le_bytes([data[2], data[3]]);
                    self.configuration = data[5];
                }
                is_whole && self.total >= 9
            }
            Ask::Configuration => {
                self.port = port_of(&data);
                data.len() == usize::from(self.total)
            }
            Ask::Language => {
                self.language = data
                    .get(2..4)
                    .map_or(0, |two| u16::from_le_bytes([two[0], two[1]]));
                true
            }
            Ask::Maker => {
                self.device.maker = text(&data);
                true
            }
            Ask::Name => {
                self.device.name = text(&data);
                true
            }
            Ask::Configure | Ask::Coding | Ask::Lines => true,
        };
        if is_right {
            self.goes_past(ask);
        } else {
            self.fails(Failure::Unreadable);
        }
    }

    /// What comes after a request.
    fn goes_past(&mut self, ask: Ask) {
        let next = match ask {
            Ask::Size => Ask::Address,
            Ask::Address => Ask::Device,
            Ask::Device => Ask::Head,
            Ask::Head => Ask::Configuration,
            Ask::Configuration if self.names == [0; 2] => Ask::Configure,
            Ask::Configuration => Ask::Language,
            Ask::Language if self.names[0] != 0 => Ask::Maker,
            Ask::Language | Ask::Maker if self.names[1] != 0 => Ask::Name,
            Ask::Language | Ask::Maker | Ask::Name => Ask::Configure,
            Ask::Configure if self.port.is_some() => Ask::Coding,
            Ask::Coding => Ask::Lines,
            Ask::Configure => return,
            Ask::Lines => {
                self.is_open = true;
                return;
            }
        };
        self.asks(next);
    }
}

/// The text that a device sends for a name: two bytes for each character, behind a length and a kind (§9.6.7).
fn text(bytes: &[u8]) -> String {
    let end = bytes
        .first()
        .map_or(0, |length| bytes.len().min(usize::from(*length)));
    let units = bytes.get(2..end).unwrap_or_default().chunks_exact(2);
    let units: Vec<_> = units
        .map(|two| u16::from_le_bytes([two[0], two[1]]))
        .collect();
    String::from_utf16_lossy(&units)
}

/// The serial port in a configuration: an interface of class 2 and subclass 2, and one for its data, which a union names (CDC 1.2, §5.2.3.2)
/// or which follows.
fn port_of(configuration: &[u8]) -> Option<Port> {
    let mut rest = configuration;
    // The interface that is described now, if it is one that counts: its number and its class.
    let mut now = None;
    let (mut interface, mut data) = (None, None);
    let (mut notices, mut from, mut to) = (None, None, None);
    while let [length @ 2..=u8::MAX, kind, ..] = *rest {
        let one = rest.get(..usize::from(length))?;
        match (kind, one) {
            (INTERFACE, [_, _, number, alternate, _, class, subclass, ..]) => {
                now = None;
                if *alternate == 0 && (*class, *subclass) == (2, 2) && interface.is_none() {
                    interface = Some(*number);
                    now = Some((*number, 2));
                } else if *class == 10 && *alternate == 0 && data.is_none_or(|data| data == *number)
                {
                    data = Some(*number);
                    now = Some((*number, 10));
                }
            }
            (OF_A_CLASS, [_, _, UNION, first, second, ..]) if interface == Some(*first) => {
                data = Some(*second);
            }
            (ENDPOINT, [_, _, address, attributes, low, high, frames, ..]) => {
                let size = usize::from(u16::from_le_bytes([*low, *high]) & 0x7FF).clamp(1, LONGEST);
                let pipe = Pipe {
                    endpoint: address & 0xF,
                    size,
                    is_odd: false,
                };
                let is_to_host = address & TO_HOST != 0;
                match (now, attributes & 3, is_to_host) {
                    (Some((_, 2)), 3, true) => notices = Some((pipe, u32::from(*frames).max(1))),
                    (Some((_, 10)), 2, true) => from = Some(pipe),
                    (Some((_, 10)), 2, false) => to = Some(pipe),
                    _ => {}
                }
            }
            _ => {}
        }
        rest = &rest[usize::from(length)..];
    }
    Some(Port {
        interface: interface?,
        notices,
        from: from?,
        to: to?,
    })
}

impl Host for Computer {
    fn next(&mut self, pull: Pull) -> Drive {
        if pull == Pull::Nothing {
            self.forgets();
            return Drive::Rest(1_000 * FRAME);
        }
        let drive = match self.stage {
            Stage::Away => {
                self.stage = Stage::Settles;
                return Drive::Rest(SETTLES * FRAME);
            }
            Stage::Settles => {
                self.stage = Stage::Resets;
                return Drive::Reset(RESETS * FRAME);
            }
            Stage::Resets => {
                self.stage = Stage::Runs;
                self.rests = RECOVERS + 1;
                self.asks(Ask::Size);
                self.goes_on()
            }
            Stage::Runs => match self.plan.pop_front() {
                Some(drive) => drive,
                None => self.goes_on(),
            },
        };
        self.used += match &drive {
            Drive::Send(packet) => packet.bits(),
            Drive::Rest(bits) | Drive::Reset(bits) | Drive::Resume(bits) => *bits,
        };
        drive
    }

    fn hears(&mut self, answer: Option<Packet>) {
        let Some(answer) = answer else {
            return self.is_left_alone();
        };
        self.used += TURN + answer.bits();
        self.errors = 0;
        match answer {
            Packet::Data(is_odd, bytes) => {
                if is_odd == self.is_odd_due() {
                    self.takes(&bytes);
                }
                self.sends(Packet::Ack);
            }
            Packet::Ack => self.has_gone(),
            Packet::Stall => self.is_refused(),
            _ => self.puts_off(),
        }
    }
}

#[cfg(test)]
mod tests;
