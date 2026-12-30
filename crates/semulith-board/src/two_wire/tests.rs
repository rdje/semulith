//! The two wires, moved by hand: a master for the tests of the devices that listen on them, and what a listener does with
//! single levels.
use super::*;

/// A device whose wires and whose time a test moves.
pub trait Listens {
    /// The wires have these levels now.
    fn sees(&mut self, scl: bool, sda: bool);
    /// Whether it lets SDA go.
    fn sda(&self) -> bool;
}

/// SDA is 0 if one of the two makes it 0.
fn set(device: &mut impl Listens, scl: bool, sda: bool) -> bool {
    // The device may answer to the level of SCL, and then sees its own level too.
    for _ in 0..2 {
        let level = sda && device.sda();
        device.sees(scl, level);
    }
    sda && device.sda()
}

/// A START condition, also in the middle of a transfer.
pub fn start(device: &mut impl Listens) {
    set(device, false, true);
    set(device, true, true);
    set(device, true, false);
    set(device, false, false);
}

/// A STOP condition.
pub fn stop(device: &mut impl Listens) {
    set(device, false, false);
    set(device, true, false);
    set(device, true, true);
}

/// A bit, and what stood on SDA while SCL was 1.
fn bit(device: &mut impl Listens, level: bool) -> bool {
    set(device, false, level);
    let seen = set(device, true, level);
    set(device, false, level);
    seen
}

/// A byte goes to the device. Whether it answers.
pub fn send(device: &mut impl Listens, byte: u8) -> bool {
    for n in (0..8).rev() {
        bit(device, byte >> n & 1 != 0);
    }
    !bit(device, true)
}

/// A byte comes from the device, and the master `wants` another one or not.
pub fn receive(device: &mut impl Listens, wants: bool) -> u8 {
    let byte = (0..8).fold(0, |byte, _| byte << 1 | u8::from(bit(device, true)));
    bit(device, !wants);
    byte
}

/// Registers that write down what they are asked, with a byte more to give each time.
#[derive(Default)]
struct Diary {
    wires: Target,
    said: String,
    gives: u8,
    refuses: Option<u8>,
}

struct Pen<'a>(&'a mut String, &'a mut u8, Option<u8>);

impl Registers for Pen<'_> {
    fn is_called(&mut self, address: u8, is_read: bool) -> bool {
        *self.0 += &format!("S{address:02x}{} ", if is_read { 'r' } else { 'w' });
        address == 0x2A
    }

    fn takes(&mut self, byte: u8) -> bool {
        *self.0 += &format!("{byte:02x} ");
        self.2 != Some(byte)
    }

    fn gives(&mut self) -> u8 {
        *self.1 += 0x51;
        *self.0 += &format!("({:02x}) ", self.1);
        *self.1
    }
}

impl Listens for Diary {
    fn sees(&mut self, scl: bool, sda: bool) {
        let mut pen = Pen(&mut self.said, &mut self.gives, self.refuses);
        self.wires.sees(scl, sda, &mut pen);
    }

    fn sda(&self) -> bool {
        self.wires.sda()
    }
}

#[test]
fn bytes_go_in_and_come_out() {
    let mut diary = Diary::default();
    start(&mut diary);
    assert!(send(&mut diary, 0x54), "it answers to its address");
    assert!(send(&mut diary, 0x9D));
    assert!(send(&mut diary, 0x00));
    start(&mut diary);
    assert!(send(&mut diary, 0x55));
    assert_eq!(receive(&mut diary, true), 0x51);
    assert_eq!(receive(&mut diary, false), 0xA2);
    // The master wants no more, so nothing more is asked for, and the wire is free.
    assert_eq!(receive(&mut diary, true), 0xFF);
    stop(&mut diary);
    assert_eq!(diary.said, "S2aw 9d 00 S2ar (51) (a2) ");
}

/// A device that gets its power while nobody talks hears the first START condition.
#[test]
fn the_first_thing_it_sees_can_be_a_start() {
    let mut diary = Diary::default();
    diary.sees(true, false);
    set(&mut diary, false, false);
    assert!(send(&mut diary, 0x54));
    assert_eq!(diary.said, "S2aw ");
}

#[test]
fn others_are_none_of_its_business() {
    let mut diary = Diary {
        refuses: Some(0x33),
        ..Diary::default()
    };
    start(&mut diary);
    assert!(!send(&mut diary, 0x56), "another address");
    assert!(!send(&mut diary, 0x54), "a byte for another device");
    stop(&mut diary);
    // Levels without a START condition are nothing.
    assert!(!send(&mut diary, 0x54));
    assert_eq!(diary.said, "S2bw ");
    start(&mut diary);
    assert!(send(&mut diary, 0x54));
    assert!(!send(&mut diary, 0x33), "a byte that it refuses");
    assert!(send(&mut diary, 0x34));
    // A STOP condition in the middle of a byte ends the transfer.
    bit(&mut diary, true);
    stop(&mut diary);
    assert!(!send(&mut diary, 0x35));
    assert_eq!(diary.said, "S2bw S2aw 33 34 ");
    assert!(diary.sda());
}
