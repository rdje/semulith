//! The table of each board against its models: what is in the table answers, and nothing else does.
use super::*;
use crate::computer::{self, Computer};
use crate::netboard::{self, Netboard};
use crate::virtboard::{self, Virtboard};
use crate::virtio_blk::VirtioBlk;
use semulith_core::env::{AccessWidth, Environment, Failure, Request, Response};

const WIDTHS: [AccessWidth; 4] = [
    AccessWidth::B,
    AccessWidth::H,
    AccessWidth::W,
    AccessWidth::D,
];

/// How often a device noted that an access was none of a register's, and whether an access against a
/// register's direction is such a one. The serial port of `virtboard-lab-v0` has only the latter.
trait Noted {
    fn noted(&self, device: &str) -> (u64, bool);
}

impl Noted for Netboard {
    fn noted(&self, device: &str) -> (u64, bool) {
        match device {
            "uart0" => (self.uart0().notes().off_map, false),
            "eth0" => (self.eth0().notes().off_map, false),
            _ => panic!("{device}"),
        }
    }
}

impl Noted for Virtboard {
    fn noted(&self, device: &str) -> (u64, bool) {
        match device {
            "uart0" => (self.uart0().notes().status_writes, true),
            "clint0" => (self.clint0().off_map(), true),
            "test0" => (self.test0().ignored(), true),
            _ => panic!("{device}"),
        }
    }
}

impl Noted for Computer {
    fn noted(&self, device: &str) -> (u64, bool) {
        match device {
            "plic0" => (self.plic0().off_map(), true),
            "disk0" => (self.disk0().forbidden(), true),
            "net0" => (self.net0().forbidden(), true),
            _ => self.base().noted(device),
        }
    }
}

/// Where to look in `size` bytes for a register of `width`: everywhere in a block of 4 KiB that has one or is
/// beside such a block, and at every 61st word of the others.
fn places(size: u64, registers: &[Register], width: AccessWidth) -> Vec<u64> {
    let spans = registers.iter().map(|register| {
        let arrays = register.each.iter().map(|each| each.apart * each.count);
        register.at..register.at + arrays.sum::<u64>() + register.bytes
    });
    let spans: Vec<_> = spans.collect();
    let mut places = Vec::new();
    for block in (0..size).step_by(0x1000) {
        let is_near =
            |span: &std::ops::Range<u64>| span.start < block + 0x2000 && block < span.end + 0x1000;
        let step = match (spans.iter().any(is_near), width) {
            (true, _) => width.bytes(),
            (false, AccessWidth::W) => 61 * 4,
            (false, _) => continue,
        };
        places.extend((block..size.min(block + 0x1000)).step_by(step as usize));
    }
    places.retain(|offset| offset + width.bytes() <= size);
    places
}

/// Load from or store to a device wherever a register could be. The widths other than a word's are tried at the
/// registers and beside them.
fn every_place<B: Environment + Noted>(board: &mut B, device: &Device, writes: bool) {
    let Device {
        name,
        region,
        registers,
    } = device;
    let mut answered = 0;
    for width in WIDTHS {
        for offset in places(region.size, registers, width) {
            let addr = region.base + offset;
            let here: Vec<_> = registers
                .iter()
                .filter(|register| register.has(offset))
                .collect();
            let beside = |register: &Register| {
                [offset.wrapping_sub(8), offset + 8]
                    .iter()
                    .any(|offset| register.has(*offset))
            };
            let is_far = || here.is_empty() && !registers.iter().any(beside);
            if width != AccessWidth::W && is_far() {
                continue;
            }
            let (before, _) = board.noted(name);
            let answer = board.request(if writes {
                // The test device takes this word alone, and the others take a 0.
                let data = if *name == "test0" { 0x5555 } else { 0 };
                Request::Store { width, addr, data }
            } else {
                Request::Load { width, addr }
            });
            let (after, counts_directions) = board.noted(name);
            let what = || {
                format!(
                    "{name}+{offset:#x}, {} bits, writes: {writes}",
                    width.bits()
                )
            };
            if !here.is_empty() {
                let takes = here
                    .iter()
                    .any(|register| register.widths.contains(&width.bits()));
                assert_eq!(answer.is_ok(), takes, "{}: {answer:?}", what());
            }
            let Ok(answer) = answer else { continue };
            let against = if writes { Access::Read } else { Access::Write };
            // The test device's upper half has only the number that a program ends with, and asks for nothing.
            let asks = *name != "test0" || offset == 0;
            let right = asks && here.iter().any(|register| register.access != against);
            let expected = if counts_directions {
                right
            } else {
                !here.is_empty()
            };
            // Nothing says that a load from the test device was none of its register's, but its value is 0.
            if *name == "test0" && !writes {
                assert_eq!(answer, Response::Load(0));
            // The queue has to be there before a driver can notify a device of it.
            } else if here.iter().any(|register| register.name == "queue_notify") && writes {
                assert_eq!(after, before + 1);
            } else {
                assert_eq!(after, before + u64::from(!expected), "{}", what());
            }
            answered += u64::from(expected);
        }
    }
    assert!(answered > 0, "{name} has none, writes: {writes}");
}

fn every_device<B: Environment + Noted>(devices: &[Device], names: &[&str], new: impl Fn() -> B) {
    assert!(devices
        .iter()
        .map(|device| device.name)
        .eq(names.iter().copied()));
    for device in devices {
        for writes in [false, true] {
            every_place(&mut new(), device, writes);
        }
    }
}

#[test]
fn the_first_board_answers_where_its_registers_are() {
    let new = || {
        let mut board = Netboard::new(b"", &[]);
        // The network chip hears no write before a driver has read BYTE_TEST.
        let addr = netboard::map::ETH0.base + crate::lan9118::BYTE_TEST;
        let width = AccessWidth::W;
        board.request(Request::Load { width, addr }).unwrap();
        board
    };
    every_device(netboard::map::DEVICES, &["uart0", "eth0"], new);
}

#[test]
fn the_second_board_answers_where_its_registers_are() {
    every_device(
        virtboard::map::DEVICES,
        &["uart0", "clint0", "test0"],
        || Virtboard::new(b""),
    );
}

#[test]
fn the_third_board_answers_where_its_registers_are() {
    let names = ["uart0", "clint0", "test0", "plic0", "disk0", "net0"];
    every_device(computer::map::DEVICES, &names, || {
        Computer::new(b"", VirtioBlk::new(vec![0; 512]))
    });
}

/// The registers in a part's own file, for a part that no board has yet. Each is reached by an access of
/// its own width, and an array has a fixed number of them.
pub(crate) fn of_part(text: &str) -> Vec<Register> {
    let number = |text: &str| match text.strip_prefix("0x") {
        Some(digits) => u64::from_str_radix(digits, 16).unwrap(),
        None => text.parse().unwrap(),
    };
    let mut registers = Vec::new();
    for row in text.split("(register (id \"").skip(1) {
        let (name, row) = row.split_once("\") (at ").unwrap();
        let (at, row) = row.split_once(") (width_bits ").unwrap();
        let (bits, row) = row.split_once(") (access_bits ").unwrap();
        let (same, row) = row.split_once(") (access ").unwrap();
        assert_eq!(bits, same, "{name}");
        let (access, row) = row.split_once(')').unwrap();
        let count = row.split_once("(apart ").map(|(_, rest)| {
            let (apart, rest) = rest.split_once(") (count ").unwrap();
            let count = number(rest.split(')').next().unwrap());
            let apart = number(apart);
            Each { apart, count }
        });
        registers.push(Register {
            name: name.to_owned().leak(),
            at: number(at),
            bytes: number(bits) / 8,
            widths: vec![number(bits) as u32].leak(),
            access: match access {
                "read" => Access::Read,
                "write" => Access::Write,
                "read-write" => Access::ReadWrite,
                other => panic!("{other}"),
            },
            each: Vec::from_iter(count).leak(),
        });
    }
    assert!(!registers.is_empty());
    registers
}

/// Every place of a block of `size` bytes, both ways. `access` makes one access to a new block and says whether
/// it reached a register: a word does where the table has one that goes that way, and nothing else is answered.
pub(crate) fn every_place_of(
    registers: &[Register],
    size: u64,
    access: impl Fn(Access, u64, AccessWidth) -> Result<bool, Failure>,
) {
    for (way, against) in [(Access::Read, Access::Write), (Access::Write, Access::Read)] {
        for width in WIDTHS {
            for offset in 0..size {
                let is_there =
                    |register: &Register| register.has(offset) && register.access != against;
                let wanted = match width {
                    _ if !offset.is_multiple_of(width.bytes()) => Err(Failure::Misaligned),
                    AccessWidth::W => Ok(registers.iter().any(is_there)),
                    _ => Err(Failure::AccessFault),
                };
                let answer = access(way, offset, width);
                assert_eq!(answer, wanted, "{way:?} {width:?} at {offset:#x}");
            }
        }
    }
}
