//! The computer against a toy that knows the standard, packet by packet, and against a program that drives the model of the RP2040's controller
//! by its registers.
use super::*;
use crate::rp2040_bus::Block;
use crate::rp2040_usb::{self as chip, Usb};
use semulith_core::env::AccessWidth::W;

// The numbers of the standards (USB 2.0, Table 9-5; CDC 1.2, Tables 12 and 13), and not those that the model has.
const DEVICE: u8 = 1;
const CONFIGURATION: u8 = 2;
const STRING: u8 = 3;
const INTERFACE: u8 = 4;
const ENDPOINT: u8 = 5;
const OF_A_CLASS: u8 = 0x24;
const UNION: u8 = 6;
const TO_HOST: u8 = 0x80;

/// What a serial port says of itself: an interface for its control with an endpoint for notices, and one for its data.
fn serial(interface: u8, notices: u8, from: u8, to: u8) -> Vec<u8> {
    let second = interface + 1;
    let mut all = vec![8, 11, interface, 2, 2, 2, 0, 0];
    all.extend([9, INTERFACE, interface, 0, 1, 2, 2, 0, 0]);
    all.extend([5, OF_A_CLASS, 0, 0x20, 1]);
    all.extend([5, OF_A_CLASS, UNION, interface, second]);
    all.extend([7, ENDPOINT, TO_HOST | notices, 3, 8, 0, 16]);
    all.extend([9, INTERFACE, second, 0, 2, 10, 0, 0, 0]);
    all.extend([7, ENDPOINT, to, 2, 64, 0, 0]);
    all.extend([7, ENDPOINT, TO_HOST | from, 2, 64, 0, 0]);
    all
}

/// An interface that no terminal wants.
fn other(interface: u8, endpoint: u8) -> Vec<u8> {
    let mut all = vec![9, INTERFACE, interface, 0, 2, 0xFF, 0, 0, 0];
    all.extend([7, ENDPOINT, endpoint, 2, 32, 0, 0]);
    all.extend([7, ENDPOINT, TO_HOST | endpoint, 2, 32, 0, 0]);
    all
}

fn configuration(number: u8, parts: &[Vec<u8>]) -> Vec<u8> {
    let parts = parts.concat();
    let [low, high] = (9 + parts.len() as u16).to_le_bytes();
    let mut all = vec![9, CONFIGURATION, low, high, 2, number, 0, 0x80, 50];
    all.extend(parts);
    all
}

fn device(size: u8, names: [u8; 2]) -> Vec<u8> {
    let [maker, name] = names;
    vec![
        18, DEVICE, 0, 2, 0, 0, 0, size, 0x34, 0x12, 0x78, 0x56, 0, 1, maker, name, 0, 1,
    ]
}

fn string(text: &str) -> Vec<u8> {
    let units: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
    [vec![2 + units.len() as u8, STRING], units].concat()
}

/// A device that knows the standard.
struct Toy {
    size: usize,
    device: Vec<u8>,
    configuration: Vec<u8>,
    strings: Vec<Vec<u8>>,
    /// Requests that it refuses, by their second, third and fourth byte.
    refuses: Vec<[u8; 3]>,
    /// How often it puts the host off before each answer.
    slow: u32,
    address: u8,
    /// The address that counts after this request.
    moves: Option<u8>,
    asked: Vec<[u8; 8]>,
    gives: Vec<u8>,
    given: usize,
    is_odd: bool,
    /// The kinds that are due on its port: from it, and to it.
    odds: [bool; 2],
    delays: u32,
    /// What it waits for: whom the data is for.
    due: Option<u8>,
    token: Option<Packet>,
    says: VecDeque<u8>,
    /// What it has sent and nobody has acknowledged.
    sent: usize,
    heard: Vec<u8>,
    /// Which endpoint has just sent data.
    sender: Option<u8>,
    /// The numbers of its endpoints for notices, from it, and to it.
    ports: [u8; 3],
    notices: VecDeque<Vec<u8>>,
    is_notice_odd: bool,
    /// How many bytes the last request brings or wants, and which of both.
    wanted: usize,
    is_to_host: bool,
    frame: u16,
    log: Vec<Asked>,
}

/// An exchange that the host began: the frame, the endpoint with `TO_HOST` if the host asks for something, how many bytes the host gave, and
/// whether the toy put it off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Asked {
    frame: u16,
    endpoint: u8,
    given: usize,
    is_off: bool,
}

impl Toy {
    fn new(size: u8, parts: &[Vec<u8>]) -> Self {
        Self {
            size: size.into(),
            device: device(size, [1, 2]),
            configuration: configuration(1, parts),
            strings: vec![
                vec![4, STRING, 9, 4],
                string("A maker"),
                string("A thing: ß"),
            ],
            refuses: Vec::new(),
            slow: 0,
            address: 0,
            moves: None,
            asked: Vec::new(),
            gives: Vec::new(),
            given: 0,
            is_odd: false,
            odds: [false; 2],
            delays: 0,
            due: None,
            token: None,
            says: VecDeque::new(),
            sent: 0,
            heard: Vec::new(),
            sender: None,
            ports: [1, 2, 3],
            notices: VecDeque::new(),
            is_notice_odd: false,
            wanted: 0,
            is_to_host: false,
            frame: 0,
            log: Vec::new(),
        }
    }

    fn is_off(&mut self) -> bool {
        self.delays += 1;
        let is_off = self.delays <= self.slow;
        if !is_off {
            self.delays = 0;
        }
        is_off
    }

    fn is_asked(&mut self, setup: [u8; 8]) -> bool {
        self.asked.push(setup);
        (self.gives, self.given, self.is_odd) = (Vec::new(), 0, true);
        let whole = match (setup[1], setup[3]) {
            (GET_DESCRIPTOR, DEVICE) => self.device.clone(),
            (GET_DESCRIPTOR, CONFIGURATION) => self.configuration.clone(),
            (GET_DESCRIPTOR, STRING) => self.strings[usize::from(setup[2])].clone(),
            (SET_ADDRESS, _) => {
                self.moves = Some(setup[2]);
                Vec::new()
            }
            (SET_CONFIGURATION | SET_LINE_CODING | SET_CONTROL_LINE_STATE, _) => Vec::new(),
            _ => panic!("nobody asks {setup:x?}"),
        };
        self.wanted = usize::from(u16::from_le_bytes([setup[6], setup[7]]));
        self.is_to_host = setup[0] & TO_HOST != 0;
        self.gives.extend(whole.into_iter().take(self.wanted));
        !self.refuses.contains(&[setup[1], setup[2], setup[3]])
    }

    /// What it says to a packet. Whoever was put off must not be asked again before the next frame.
    fn answers(&mut self, packet: &Packet) -> Option<Packet> {
        let (endpoint, given) = match (packet, self.due) {
            (Packet::In(to), _) if to.address == self.address => (TO_HOST | to.endpoint, 0),
            (Packet::Data(_, bytes), Some(endpoint)) => (endpoint, bytes.len()),
            _ => return self.replies(packet),
        };
        let answer = self.replies(packet);
        let asked = Asked {
            frame: self.frame,
            endpoint,
            given,
            is_off: answer == Some(Packet::Nak),
        };
        let earlier = self.log.iter().rev();
        let mut earlier = earlier.take_while(|one| one.frame == asked.frame);
        assert!(
            !earlier.any(|one| one.endpoint == endpoint && one.is_off),
            "asked again at once: {asked:?}"
        );
        self.log.push(asked);
        answer
    }

    fn replies(&mut self, packet: &Packet) -> Option<Packet> {
        let sender = self.sender.take();
        match packet {
            Packet::Setup(to) | Packet::Out(to) => {
                self.due = (to.address == self.address).then_some(to.endpoint);
                self.token = Some(packet.clone());
                None
            }
            Packet::Data(is_odd, bytes) => {
                let endpoint = self.due.take()?;
                if matches!(self.token, Some(Packet::Setup(_))) {
                    assert!(!is_odd && endpoint == 0);
                    let is_fine = self.is_asked(bytes[..].try_into().unwrap());
                    if !is_fine {
                        self.given = usize::MAX;
                    }
                    return Some(Packet::Ack);
                }
                if endpoint == 0 && self.given == usize::MAX {
                    return Some(Packet::Stall);
                }
                if self.is_off() {
                    return Some(Packet::Nak);
                }
                if endpoint == 0 && bytes.is_empty() {
                    // The end of a request that brought something. It is always of the second kind (§8.5.3).
                    assert!(*is_odd && self.is_to_host && self.given == self.gives.len());
                } else if endpoint == 0 {
                    if *is_odd == self.is_odd {
                        self.is_odd = !self.is_odd;
                        self.heard.extend(bytes.iter().map(|byte| byte ^ 0x80));
                    }
                } else if endpoint != self.ports[2] {
                    panic!("nobody hears at endpoint {endpoint}");
                } else if *is_odd == self.odds[1] {
                    self.odds[1] = !self.odds[1];
                    self.heard.extend(bytes);
                }
                Some(Packet::Ack)
            }
            Packet::In(to) if to.address == self.address => {
                if to.endpoint == 0 && self.given == usize::MAX {
                    return Some(Packet::Stall);
                }
                if self.is_off() {
                    return Some(Packet::Nak);
                }
                self.sender = Some(to.endpoint);
                if to.endpoint == 0 {
                    assert!(self.given < self.wanted || !self.is_to_host, "it has all");
                    let end = self.gives.len().min(self.given + self.size);
                    let bytes = self.gives[self.given..end].to_vec();
                    // The end of a request that brings nothing is always of the second kind (§8.5.3).
                    return Some(Packet::Data(self.is_odd || !self.is_to_host, bytes));
                }
                if to.endpoint == self.ports[0] {
                    let notice = self.notices.front().cloned();
                    self.sender = notice.as_ref().map(|_| to.endpoint);
                    return Some(
                        notice.map_or(Packet::Nak, |bytes| Packet::Data(self.is_notice_odd, bytes)),
                    );
                }
                assert_eq!(to.endpoint, self.ports[1]);
                self.sent = self.says.len().min(64);
                if self.sent == 0 {
                    self.sender = None;
                    return Some(Packet::Nak);
                }
                let bytes = self.says.iter().take(self.sent).copied().collect();
                Some(Packet::Data(self.odds[0], bytes))
            }
            Packet::Ack => {
                match sender {
                    Some(0) => {
                        self.given = self.gives.len().min(self.given + self.size);
                        self.is_odd = !self.is_odd;
                        if let Some(address) = self.moves.take() {
                            self.address = address;
                        }
                    }
                    Some(notices) if notices == self.ports[0] => {
                        self.notices.pop_front();
                        self.is_notice_odd = !self.is_notice_odd;
                    }
                    Some(_) => {
                        self.says.drain(..self.sent);
                        self.odds[0] = !self.odds[0];
                    }
                    None => {}
                }
                None
            }
            _ => None,
        }
    }
}

/// A generator of numbers that look random, always the same ones.
struct Dice(u64);

impl Dice {
    fn is_one_of(&mut self, n: u64) -> bool {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        n != 0 && (self.0 >> 20).is_multiple_of(n)
    }
}

/// Let them speak for so many frames, on wires that lose one of `loses` packets. When each frame began, in bits.
fn speak(computer: &mut Computer, toy: &mut Toy, frames: u32, loses: u64) -> Vec<u64> {
    let mut dice = Dice(0x9E37_79B9_7F4A_7C15);
    let (mut now, mut began) = (0u64, Vec::new());
    while began.len() < frames as usize {
        let drive = computer.next(Pull::Up);
        let packet = match drive {
            Drive::Send(packet) => packet,
            Drive::Reset(bits) => {
                (toy.address, toy.moves) = (0, None);
                now += u64::from(bits);
                continue;
            }
            Drive::Rest(bits) | Drive::Resume(bits) => {
                now += u64::from(bits);
                continue;
            }
        };
        if let Packet::Frame(number) = packet {
            assert_eq!(usize::from(number), (began.len() + 1) % 2048);
            began.push(now);
            toy.frame = number;
        }
        now += u64::from(packet.bits());
        let is_lost = dice.is_one_of(loses);
        let answer = if is_lost { None } else { toy.answers(&packet) };
        if matches!(packet, Packet::In(_) | Packet::Data(..)) {
            let answer = answer.filter(|_| !dice.is_one_of(loses));
            now += answer
                .as_ref()
                .map_or(0, |answer| u64::from(4 + answer.bits()));
            computer.hears(answer);
        }
    }
    began
}

const TEXT: &[u8] = b"The quick brown fox jumps over the lazy dog, and then it does so once more, because sixty-four are not enough.";

#[test]
fn it_opens_a_serial_port() {
    for (size, slow) in [(64, 0), (32, 1), (16, 2), (8, 3)] {
        // With 128 bytes, the last packet of the configuration is as long as the others.
        let filling = vec![[&[39, 0xFF][..], &[0; 37]].concat()];
        let parts = [vec![other(0, 4), serial(1, 1, 2, 3)], filling].concat();
        let mut toy = Toy::new(size, &parts);
        toy.configuration[5] = 3;
        toy.slow = slow;
        toy.says.extend(TEXT);
        let mut computer = Computer::new();
        computer.type_in(TEXT);
        let began = speak(&mut computer, &mut toy, 260, 0);
        // The first frame comes when the device has settled and was reset, and then one each millisecond.
        let first = u64::from((SETTLES + RESETS) * FRAME);
        assert!(began
            .iter()
            .enumerate()
            .all(|(n, at)| *at == first + 12_000 * n as u64));
        assert!(computer.is_open(), "{size}: {computer:?}");
        assert_eq!(computer.said(), TEXT);
        // 115,200 characters in a second, one stop bit, no parity, 8 bits (PSTN 1.2, Table 17).
        let coding = [0x00, 0xC2, 0x01, 0x00, 0, 0, 8].map(|byte| byte ^ 0x80);
        assert_eq!(toy.heard, [&coding[..], TEXT].concat());
        assert_eq!(computer.waiting(), 0);
        let device = Device {
            vendor: 0x1234,
            product: 0x5678,
            maker: "A maker".into(),
            name: "A thing: ß".into(),
        };
        assert_eq!(
            (computer.device(), computer.failure()),
            (Some(&device), None)
        );
        let total = toy.configuration.len() as u8;
        let asked: Vec<[u8; 8]> = vec![
            [0x80, 6, 0, 1, 0, 0, 8, 0],
            [0, 5, 1, 0, 0, 0, 0, 0],
            [0x80, 6, 0, 1, 0, 0, 18, 0],
            [0x80, 6, 0, 2, 0, 0, 9, 0],
            [0x80, 6, 0, 2, 0, 0, total, 0],
            [0x80, 6, 0, 3, 0, 0, 255, 0],
            [0x80, 6, 1, 3, 9, 4, 255, 0],
            [0x80, 6, 2, 3, 9, 4, 255, 0],
            [0, 9, 3, 0, 0, 0, 0, 0],
            [0x21, 0x20, 0, 0, 1, 0, 7, 0],
            [0x21, 0x22, 3, 0, 1, 0, 0, 0],
        ];
        assert_eq!((total, toy.asked), (128, asked));
    }
}

/// One packet of 150 is lost, and each character arrives once. Three losses in a row would end it, as the standard has it.
#[test]
fn wires_that_lose_packets() {
    let mut toy = Toy::new(64, &[serial(0, 1, 2, 3)]);
    let text: Vec<u8> = TEXT.iter().cycle().take(20_000).copied().collect();
    toy.says.extend(&text);
    let mut computer = Computer::new();
    computer.type_in(&text);
    speak(&mut computer, &mut toy, 1_500, 150);
    assert!(toy.log.iter().all(|asked| asked.given <= 64));
    assert_eq!(computer.failure(), None);
    assert!(
        computer.said() == text,
        "{} have come",
        computer.said().len()
    );
    assert!(toy.heard[7..] == text, "{} have gone", toy.heard.len());
}

/// It finds the port behind other interfaces, by the union or by its class, and takes none that is not whole.
#[test]
fn where_the_port_is() {
    let find = |parts: &[Vec<u8>]| port_of(&configuration(1, parts));
    let port = find(&[other(0, 3), serial(1, 4, 5, 6), other(3, 7)]).unwrap();
    assert_eq!(
        (port.interface, port.from.endpoint, port.to.endpoint),
        (1, 5, 6)
    );
    let (notices, frames) = port.notices.unwrap();
    assert_eq!((notices.endpoint, notices.size, frames), (4, 8, 16));
    // The first of two.
    assert_eq!(
        find(&[serial(0, 1, 2, 3), serial(2, 3, 4, 5)])
            .unwrap()
            .from
            .endpoint,
        2
    );
    assert_eq!(
        find(&[serial(2, 3, 4, 5), serial(0, 1, 2, 3)])
            .unwrap()
            .from
            .endpoint,
        4
    );
    // Without the union the next interface for data counts, and no notices are needed.
    let whole = serial(0, 1, 2, 3);
    let without = [&whole[..22], &whole[27..]].concat();
    assert_eq!(find(&[without]).unwrap().to.endpoint, 3);
    let without = [&whole[..27], &whole[34..]].concat();
    assert!(find(&[without]).unwrap().notices.is_none());
    // One direction is not enough.
    assert!(find(&[whole[..whole.len() - 7].to_vec()]).is_none());
    assert!(find(&[[&whole[..43], &whole[50..]].concat()]).is_none());
    assert!(find(&[other(0, 1)]).is_none());
    // Something that ends too early, and lengths that lead nowhere.
    assert!(find(&[whole[..whole.len() - 1].to_vec()]).is_none());
    assert!(find(&[vec![0, 4, 0], whole.clone()]).is_none());
    assert!(find(&[vec![1, 4, 0], whole]).is_none());
    assert!(port_of(&[]).is_none());
}

/// Descriptors that look like those of the port and are not.
#[test]
fn what_is_no_port() {
    let find = |parts: &[Vec<u8>]| port_of(&configuration(1, parts));
    let whole = serial(0, 1, 2, 3);
    let with = |changes: &[(usize, u8)]| {
        let mut one = whole.clone();
        changes.iter().for_each(|(at, byte)| one[*at] = *byte);
        find(&[one])
    };
    let sizes = |port: Port| (port.from.size, port.to.size);
    assert_eq!(sizes(with(&[]).unwrap()), (64, 64));
    // A size of 512 bytes, one of 0, and the two bits above a size, which are none of it.
    let port = with(&[(47, 0), (48, 2), (54, 0)]).unwrap();
    assert_eq!(sizes(port), (1, 64));
    let port = with(&[(47, 8), (48, 0x18), (54, 16)]).unwrap();
    assert_eq!(sizes(port), (16, 8));
    // Notices without a pause between them, by an endpoint for much data, and by one from the host.
    let notices = |port: Option<Port>| port.unwrap().notices.map(|(_, frames)| frames);
    assert_eq!(notices(with(&[])), Some(16));
    assert_eq!(notices(with(&[(33, 0)])), Some(1));
    assert_eq!(notices(with(&[(30, 2)])), None);
    assert_eq!(notices(with(&[(29, 1)])), None);
    // Data by an endpoint for notices.
    assert!(with(&[(46, 3)]).is_none());
    assert!(with(&[(53, 3)]).is_none());
    // Another subclass, and another setting of each interface.
    assert!(with(&[(14, 6)]).is_none());
    assert!(with(&[(11, 1)]).is_none());
    assert!(with(&[(37, 1)]).is_none());
    // The union names the interface with the data, whichever comes first.
    let mut data = whole[34..].to_vec();
    (data[2], data[11], data[18]) = (7, 9, TO_HOST | 8);
    let before = find(&[whole[..27].to_vec(), data.clone(), whole[34..].to_vec()]).unwrap();
    assert_eq!((before.from.endpoint, before.to.endpoint), (2, 3));
    let mut named = whole[..27].to_vec();
    named[26] = 7;
    let after = find(&[named, whole[34..].to_vec(), data]).unwrap();
    assert_eq!((after.from.endpoint, after.to.endpoint), (8, 9));
}

#[test]
fn a_device_without_a_serial_port() {
    let mut toy = Toy::new(64, &[other(0, 1)]);
    let mut computer = Computer::new();
    speak(&mut computer, &mut toy, 100, 0);
    assert_eq!(computer.device().unwrap().name, "A thing: ß");
    assert_eq!((computer.is_open(), computer.failure()), (false, None));
    assert_eq!(toy.asked.last(), Some(&[0, 9, 1, 0, 0, 0, 0, 0]));
}

/// Notices are asked for as often as the device wants it, and once each time. They are no text.
#[test]
fn notices() {
    let mut toy = Toy::new(64, &[serial(0, 1, 2, 3)]);
    let notice = vec![0xA1, 0x20, 0, 0, 0, 0, 2, 0];
    toy.notices.extend([notice.clone(), notice.clone(), notice]);
    toy.says.extend(b"text");
    let mut computer = Computer::new();
    speak(&mut computer, &mut toy, 200, 0);
    let frames = |endpoint: u8| {
        let asked = toy.log.iter().filter(move |one| one.endpoint == endpoint);
        asked.map(|one| one.frame).collect::<Vec<_>>()
    };
    let asked = frames(TO_HOST | 1);
    let every: Vec<u16> = (1..=12).map(|n| 16 * n).collect();
    assert_eq!(asked, every[every.len() - asked.len()..]);
    assert!(asked.len() > 6 && toy.notices.is_empty());
    // The port is asked in each frame, also in those with notices.
    let port = frames(TO_HOST | 2);
    assert!(asked.iter().all(|frame| port.contains(frame)));
    assert_eq!((computer.said(), computer.failure()), (&b"text"[..], None));
}

/// A packet for the port is not longer than its endpoint, and one that was put off goes again in the next frame.
#[test]
fn a_port_with_short_packets() {
    let mut parts = serial(0, 1, 2, 3);
    parts[47] = 8;
    let mut toy = Toy::new(64, &[parts]);
    toy.slow = 1;
    let mut computer = Computer::new();
    computer.type_in(TEXT);
    speak(&mut computer, &mut toy, 400, 0);
    assert_eq!(toy.heard[7..], *TEXT);
    let given = toy.log.iter().filter(|one| one.endpoint == 3);
    let given: Vec<usize> = given
        .filter(|one| !one.is_off)
        .map(|one| one.given)
        .collect();
    let mut expected = vec![8; TEXT.len() / 8];
    expected.push(TEXT.len() % 8);
    assert_eq!(given, expected);
}

/// The times in which the computer leaves a device alone.
#[test]
fn pauses() {
    let mut toy = Toy::new(64, &[serial(0, 1, 2, 3)]);
    let mut computer = Computer::new();
    speak(&mut computer, &mut toy, 100, 0);
    // 10 whole frames after the reset, and 2 after the address. An exchange that begins a request is not in the list, its end is.
    let first = toy.log[0].frame;
    let moved = toy
        .log
        .iter()
        .position(|one| one.endpoint == TO_HOST && one.frame > first);
    assert_eq!(first, 11);
    assert_eq!(toy.log[moved.unwrap()].frame, first + 3);
    // Somebody who says nothing is waited for: 18 bits.
    let mut computer = Computer::new();
    loop {
        if let Drive::Send(Packet::Data(..)) = computer.next(Pull::Up) {
            computer.hears(None);
            break;
        }
    }
    assert!(matches!(computer.next(Pull::Up), Drive::Rest(18)));
}

/// Nobody knows the device before it is set up.
#[test]
fn what_is_known_and_when() {
    let mut toy = Toy::new(64, &[serial(0, 1, 2, 3)]);
    let mut computer = Computer::new();
    while !computer.is_open() {
        assert_eq!(computer.device(), None, "{:?}", toy.asked);
        speak_on(&mut computer, &mut toy);
        assert!(toy.frame < 100);
    }
    assert!(computer.device().is_some());
}

/// A device need not have names, and may refuse to tell them, and to have its serial port set.
#[test]
fn what_a_device_may_refuse() {
    let run = |refuses: &[[u8; 3]], names: [u8; 2]| {
        let mut toy = Toy::new(64, &[serial(0, 1, 2, 3)]);
        toy.refuses = refuses.to_vec();
        toy.device = device(64, names);
        let mut computer = Computer::new();
        speak(&mut computer, &mut toy, 150, 0);
        let is_asked = toy.asked.iter().any(|one| one[3] == STRING);
        assert_eq!(is_asked, names != [0; 2]);
        let texts = computer
            .device()
            .map(|device| (device.maker.clone(), device.name.clone()));
        (computer.is_open(), computer.failure(), texts)
    };
    let texts = |maker: &str, name: &str| Some((maker.to_owned(), name.to_owned()));
    assert_eq!(run(&[], [0, 0]), (true, None, texts("", "")));
    assert_eq!(run(&[], [0, 2]), (true, None, texts("", "A thing: ß")));
    assert_eq!(run(&[], [1, 0]), (true, None, texts("A maker", "")));
    assert_eq!(run(&[[6, 0, 3]], [1, 2]), (true, None, texts("", "")));
    assert_eq!(
        run(&[[6, 1, 3]], [1, 2]),
        (true, None, texts("", "A thing: ß"))
    );
    assert_eq!(
        run(&[[6, 2, 3]], [1, 2]),
        (true, None, texts("A maker", ""))
    );
    for settings in [
        &[[0x20, 0, 0]][..],
        &[[0x22, 3, 0]],
        &[[0x20, 0, 0], [0x22, 3, 0]],
    ] {
        assert_eq!(run(settings, [0, 0]), (true, None, texts("", "")));
    }
    for needed in [[6, 0, 1], [6, 0, 2], [5, 1, 0], [9, 1, 0]] {
        assert_eq!(
            run(&[needed], [0, 0]),
            (false, Some(Failure::Refuses), None)
        );
    }
}

#[test]
fn devices_that_are_given_up() {
    let run = |change: &dyn Fn(&mut Toy), frames: u32| {
        let mut toy = Toy::new(64, &[serial(0, 1, 2, 3)]);
        change(&mut toy);
        let mut computer = Computer::new();
        speak(&mut computer, &mut toy, frames, 0);
        assert!(!computer.is_open() || computer.failure().is_none());
        if computer.failure().is_some() {
            // From then on it only counts the frames.
            let before = toy.log.len();
            speak_on(&mut computer, &mut toy);
            speak_on(&mut computer, &mut toy);
            assert_eq!(toy.log.len(), before);
        }
        (computer.failure(), toy.asked.len())
    };
    // The first request is put off 5,000 times, or once less. Then all requests take their time, and none has too much of it.
    let slow = |times: u32| run(&|toy| toy.slow = times, 5_100);
    assert_eq!(slow(5_000), (Some(Failure::TooSlow), 1));
    assert_eq!(slow(4_999).0, None);
    assert_eq!(run(&|toy| toy.slow = 2_600, 22 * 2_610), (None, 11));
    let run = |change: &dyn Fn(&mut Toy), frames: u32| run(change, frames).0;
    let unreadable = Some(Failure::Unreadable);
    assert_eq!(run(&|toy| toy.device[7] = 7, 100), unreadable);
    assert_eq!(run(&|toy| toy.device[1] = 2, 100), unreadable);
    assert_eq!(run(&|toy| toy.device.truncate(17), 100), unreadable);
    assert_eq!(run(&|toy| toy.configuration[1] = 1, 100), unreadable);
    assert_eq!(run(&|toy| toy.configuration[5] = 0, 100), unreadable);
    assert_eq!(run(&|toy| toy.configuration[2] = 8, 100), unreadable);
    assert_eq!(run(&|toy| toy.configuration[2] += 1, 100), unreadable);
    // The first nine bytes are eight: it does not ask for the rest.
    let mut toy = Toy::new(64, &[serial(0, 1, 2, 3)]);
    toy.configuration.truncate(8);
    let mut computer = Computer::new();
    speak(&mut computer, &mut toy, 100, 0);
    assert_eq!((computer.failure(), toy.asked.len()), (unreadable, 4));
    assert_eq!(run(&|toy| toy.strings[0].truncate(2), 100), None);
    assert_eq!(run(&|toy| toy.strings[1] = vec![], 100), None);
    assert_eq!(run(&|toy| toy.strings[2] = vec![9, 3, 65], 100), None);
    // A name that is shorter than what comes.
    let mut toy = Toy::new(64, &[serial(0, 1, 2, 3)]);
    toy.strings[2] = vec![4, 3, 65, 0, 66, 0];
    let mut computer = Computer::new();
    speak(&mut computer, &mut toy, 100, 0);
    assert_eq!(computer.device().unwrap().name, "A");
    // One that does not answer at all, as if it had another address.
    toy.address = 9;
    let mut frames = 0;
    while computer.failure().is_none() {
        speak_on(&mut computer, &mut toy);
        frames += 1;
    }
    assert_eq!((computer.failure(), frames), (Some(Failure::Silent), 3));
    assert_eq!((computer.is_open(), computer.device()), (false, None));
    // From then on it only counts the frames, whoever comes.
    (toy.address, toy.asked) = (1, Vec::new());
    let before = toy.log.len();
    speak_on(&mut computer, &mut toy);
    speak_on(&mut computer, &mut toy);
    assert_eq!((toy.log.len(), toy.asked.len()), (before, 0));
}

/// Until the next frame.
fn speak_on(computer: &mut Computer, toy: &mut Toy) {
    loop {
        if let Drive::Send(packet) = computer.next(Pull::Up) {
            let answer = toy.answers(&packet);
            match packet {
                Packet::Frame(number) => {
                    toy.frame = number;
                    return;
                }
                Packet::In(_) | Packet::Data(..) => computer.hears(answer),
                _ => {}
            }
        }
    }
}

/// The device goes away and comes again. What it has said stays, and all begins anew.
#[test]
fn a_device_that_comes_again() {
    let mut toy = Toy::new(64, &[serial(0, 1, 2, 3)]);
    toy.says.extend(b"one ");
    let mut computer = Computer::new();
    speak(&mut computer, &mut toy, 100, 0);
    assert!(computer.is_open());
    computer.type_in(b"keys");
    assert!(matches!(computer.next(Pull::Nothing), Drive::Rest(_)));
    assert_eq!(
        (computer.is_open(), computer.device(), computer.waiting()),
        (false, None, 4)
    );
    let mut toy = Toy::new(64, &[serial(0, 1, 2, 3)]);
    toy.says.extend(b"two");
    speak(&mut computer, &mut toy, 100, 0);
    assert_eq!(computer.said(), b"one two");
    assert_eq!(toy.heard[7..], *b"keys");
}

/// A program on the RP2040, as far as it has to do with the controller: it works by the registers and by the memory, as the maker's kit does.
struct Program {
    usb: Usb,
    /// The address that counts after the request that is under way.
    moves: Option<u32>,
    gives: Vec<u8>,
    /// The kind of the next data of each line.
    odds: [bool; 32],
    is_open: bool,
    /// It repeats what it hears.
    echoes: VecDeque<u8>,
    is_sending: bool,
}

/// The lines of endpoint 0 and of the two endpoints of its port: to the host, and from it.
const LINE_0: usize = 0;
const PORT: usize = 4;
const FROM_PLACE: usize = 0x200;
const TO_PLACE: usize = 0x180;

impl Program {
    fn begins() -> Self {
        let mut usb = Usb::new();
        for at in (0..chip::MEMORY as u64).step_by(4) {
            usb.store_memory(at, W, 0).unwrap();
        }
        let on = [
            (chip::USB_MUXING, 9),
            (chip::USB_PWR, 0xC),
            (chip::MAIN_CTRL, 1),
            (chip::SIE_CTRL, 1 << 29),
            (chip::INTE, 0x1_1010),
            // The pull-up last.
            (chip::SIE_CTRL + 0x2000, 1 << 16),
        ];
        on.iter()
            .for_each(|(at, data)| usb.store(*at, W, *data).unwrap());
        // Endpoint 1 tells notices, and never has one. Endpoint 2 has the data.
        usb.store_memory(8, W, 0xAC00_0140).unwrap();
        usb.store_memory(16, W, 0xA800_0000 | FROM_PLACE as u64)
            .unwrap();
        usb.store_memory(20, W, 0xA800_0000 | TO_PLACE as u64)
            .unwrap();
        Self {
            usb,
            moves: None,
            gives: Vec::new(),
            odds: [false; 32],
            is_open: false,
            echoes: VecDeque::new(),
            is_sending: false,
        }
    }

    /// Hand a buffer over: first all but `AVAILABLE`, and then that.
    fn gives(&mut self, line: usize, place: usize, bytes: Option<&[u8]>) {
        for (n, byte) in bytes.unwrap_or_default().iter().enumerate() {
            let width = semulith_core::env::AccessWidth::B;
            self.usb
                .store_memory((place + n) as u64, width, (*byte).into())
                .unwrap();
        }
        let full = bytes.map_or(64, |bytes| 0x8000 | bytes.len() as u64);
        let word = full | if self.odds[line] { 0x2000 } else { 0 };
        self.odds[line] = !self.odds[line];
        let at = (chip::BUFFER_CONTROL + 4 * line) as u64;
        self.usb.store_memory(at, W, word).unwrap();
        self.usb.store_memory(at, W, word | 0x400).unwrap();
    }

    fn gives_more(&mut self) {
        let bytes: Vec<u8> = self.gives.drain(..self.gives.len().min(64)).collect();
        self.gives(LINE_0, chip::BUFFER_0, Some(&bytes));
    }

    fn is_asked(&mut self) {
        let setup: [u8; 8] = self.usb.memory()[..8].try_into().unwrap();
        (self.odds[0], self.odds[1]) = (true, true);
        let wanted = usize::from(u16::from_le_bytes([setup[6], setup[7]]));
        self.gives = match (setup[1], setup[3]) {
            (GET_DESCRIPTOR, DEVICE) => device(64, [0, 0]),
            (GET_DESCRIPTOR, CONFIGURATION) => configuration(1, &[serial(0, 1, 2, 2)]),
            (SET_ADDRESS, _) => {
                self.moves = Some(setup[2].into());
                Vec::new()
            }
            (SET_CONFIGURATION, _) => {
                self.gives(PORT + 1, TO_PLACE, None);
                Vec::new()
            }
            (SET_CONTROL_LINE_STATE, _) => {
                self.is_open = setup[2] & 1 != 0;
                Vec::new()
            }
            _ => Vec::new(),
        };
        self.gives.truncate(wanted);
        if setup[1] == SET_LINE_CODING {
            self.gives(LINE_0 + 1, chip::BUFFER_0, None);
        } else {
            self.gives_more();
            if wanted != 0 {
                // The host ends a request for data with a packet that has none.
                self.gives(LINE_0 + 1, chip::BUFFER_0, None);
            }
        }
    }

    /// What it does at an interrupt.
    fn works(&mut self) {
        let causes = self.usb.load(chip::INTS, W).unwrap();
        if causes & 1 << 12 != 0 {
            self.usb.store(chip::SIE_STATUS, W, 1 << 19).unwrap();
            self.usb.store(chip::ADDR_ENDP, W, 0).unwrap();
        }
        if causes & 1 << 4 != 0 {
            let done = self.usb.load(chip::BUFF_STATUS, W).unwrap() as usize;
            self.usb.store(chip::BUFF_STATUS, W, done as u64).unwrap();
            for line in (0..32).filter(|line| done >> line & 1 != 0) {
                self.is_done(line);
            }
        }
        if causes & 1 << 16 != 0 {
            self.usb.store(chip::SIE_STATUS, W, 1 << 17).unwrap();
            self.is_asked();
        }
        if self.is_open && !self.is_sending && !self.echoes.is_empty() {
            let count = self.echoes.len().min(64);
            let bytes: Vec<u8> = self.echoes.drain(..count).collect();
            self.is_sending = true;
            self.gives(PORT, FROM_PLACE, Some(&bytes));
        }
    }

    fn is_done(&mut self, line: usize) {
        match line {
            LINE_0 => {
                if let Some(address) = self.moves.take() {
                    self.usb.store(chip::ADDR_ENDP, W, address.into()).unwrap();
                }
                if !self.gives.is_empty() {
                    self.gives_more();
                }
            }
            1 => {
                let setup = self.usb.memory()[1];
                if setup == SET_LINE_CODING {
                    self.gives_more();
                }
            }
            PORT => self.is_sending = false,
            _ => {
                let at = chip::BUFFER_CONTROL + 4 * line;
                let length = usize::from(self.usb.memory()[at] & 0x7F);
                self.echoes
                    .extend(&self.usb.memory()[TO_PLACE..TO_PLACE + length]);
                self.gives(line, TO_PLACE, None);
            }
        }
    }
}

/// The computer with the model of the controller and a program: it finds the port, and hears each character again that it sends.
/// A frame has always 48,000 cycles.
#[test]
fn a_program_that_repeats_what_it_hears() {
    let (mut program, mut computer) = (Program::begins(), Computer::new());
    let text: Vec<u8> = TEXT.iter().cycle().take(5_000).copied().collect();
    computer.type_in(&text);
    // A program looks each ten microseconds. The first frame begins after 150 ms.
    let run = |program: &mut Program, computer: &mut Computer, cycles: u64| {
        for _ in 0..cycles / 480 {
            program.usb.advance(480, computer);
            if program.usb.is_requested() || !program.echoes.is_empty() {
                program.works();
            }
        }
    };
    run(&mut program, &mut computer, 150 * 48_000 + 480);
    for frame in 1..=400 {
        assert_eq!(program.usb.load(chip::SOF_RD, W), Ok(frame));
        run(&mut program, &mut computer, 48_000);
        assert_eq!(computer.failure(), None, "in frame {frame}");
    }
    assert!(program.is_open && computer.is_open());
    assert!(
        computer.said() == text,
        "{} have come",
        computer.said().len()
    );
    let chip::Notes {
        at_once,
        host,
        exchanges,
    } = program.usb.notes();
    assert_eq!((at_once, host), (0, 0));
    assert!(exchanges > 400, "only {exchanges}");
    assert_eq!(program.usb.off_map(), 0);
}
