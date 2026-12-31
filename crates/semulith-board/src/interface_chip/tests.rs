//! The second microcontroller, asked over its two wires, as the maker's description says and as its published program does.
use super::*;
use crate::two_wire::tests::{receive, send, start, stop, Listens};

impl Listens for InterfaceChip {
    fn sees(&mut self, scl: bool, sda: bool) {
        self.sees(scl, sda);
    }

    fn sda(&self) -> bool {
        self.sda()
    }
}

/// These bytes go to the address. The answer is how many of them were taken, if anybody is there.
fn writes(chip: &mut InterfaceChip, address: u8, bytes: &[u8]) -> Option<usize> {
    start(chip);
    let is_there = send(chip, address << 1);
    let taken = bytes.iter().take_while(|byte| send(chip, **byte)).count();
    stop(chip);
    is_there.then_some(taken)
}

fn reads(chip: &mut InterfaceChip, address: u8, count: usize) -> Vec<u8> {
    start(chip);
    assert!(send(chip, address << 1 | 1), "somebody answers");
    let bytes = (0..count).map(|n| receive(chip, n + 1 < count)).collect();
    stop(chip);
    bytes
}

/// The microseconds until the chip calls.
fn waits(chip: &mut InterfaceChip) -> u64 {
    let mut time = 0;
    while !chip.calls() {
        chip.passes(MICROSECOND);
        time += 1;
        assert!(time < 10_000_000, "it never calls");
    }
    time
}

/// A question and its answer, of so many bytes.
fn asks(chip: &mut InterfaceChip, address: u8, question: &[u8], count: usize) -> Vec<u8> {
    assert_eq!(writes(chip, address, question), Some(question.len()));
    assert!(!chip.calls(), "it has to think");
    waits(chip);
    let answer = reads(chip, address, count);
    assert!(!chip.calls(), "one answer for one question");
    answer
}

const NOTHING_YET: [u8; 3] = [0x20, 0x39, 0];

#[test]
fn every_property() {
    let mut chip = InterfaceChip::default();
    for (property, wanted) in [
        (1, [0x11, 1, 2, 0x04, 0x99].as_slice()),
        (2, &[0x11, 2, 2, 2, 0]),
        (3, &[0x11, 3, 2, 1, 1]),
        (4, &[0x11, 4, 1, 1]),
        (5, &[0x11, 5, 8, 0, 0, 0, 0, 0x40, 0x4B, 0x4C, 0]),
        (6, &[0x11, 6, 1, 2]),
        (7, &[0x20, 0x36]),
        (8, &[0x20, 0x34]),
        (9, &[0x20, 0x34]),
        (10, &[0x20, 0x34]),
        (0, &[0x20, 0x34]),
        (11, &[0x20, 0x34]),
    ] {
        let answer = asks(&mut chip, 0x70, &[0x10, property], wanted.len() + 2);
        assert_eq!(answer[..wanted.len()], *wanted, "property {property}");
        assert_eq!(answer[wanted.len()..], [0, 0], "property {property}");
    }
}

#[test]
fn what_can_be_set_and_what_not() {
    let mut chip = InterfaceChip::default();
    for (question, wanted) in [
        ([0x12, 1, 1, 0].as_slice(), [0x20, 0x37]),
        (&[0x12, 6, 1, 0], [0x20, 0x37]),
        (&[0x12, 7, 1, 8], [0x13, 7]),
        (&[0x12, 7, 1, 7], [0x20, 0x38]),
        (&[0x12, 7, 2, 8, 8], [0x20, 0x35]),
        (&[0x12, 8, 1, 0], [0x13, 8]),
        (&[0x12, 8, 1, 200], [0x13, 8]),
        (&[0x12, 8, 0], [0x20, 0x35]),
        (&[0x12, 9, 1, 1], [0x20, 0x34]),
        (&[0x12, 10, 1, 1], [0x13, 10]),
        (&[0x12, 10], [0x20, 0x35]),
        (&[0x12, 11, 1, 1], [0x20, 0x34]),
        (&[0x12, 0, 1, 1], [0x20, 0x34]),
        // An answer, and what is no command.
        (&[0x11, 1], [0x20, 0x33]),
        (&[0x13, 1], [0, 0]),
        (&[0x20, 1], [0, 0]),
        (&[0x14, 1], [0x20, 0x32]),
        (&[0xFF], [0x20, 0x32]),
    ] {
        assert_eq!(asks(&mut chip, 0x70, question, 2), wanted, "{question:x?}");
    }
}

/// It answers to two addresses. Whoever comes too early reads that it is busy.
#[test]
fn an_answer_needs_its_time() {
    let mut chip = InterfaceChip::default();
    for address in 0..0x80 {
        let is_there = writes(&mut chip, address, &[]).is_some();
        assert_eq!(is_there, address == 0x70 || address == 0x72, "{address:#x}");
    }
    for address in [0x70, 0x72] {
        assert_eq!(reads(&mut chip, address, 3), NOTHING_YET);
        // Nothing but the address, and the command that only wakes it up.
        for nothing in [[].as_slice(), &[0], &[0, 5]] {
            writes(&mut chip, address, nothing);
            chip.passes(1_000 * MICROSECOND);
            assert!(!chip.calls(), "{nothing:?}");
            assert_eq!(reads(&mut chip, address, 3), NOTHING_YET);
        }
    }
    writes(&mut chip, 0x70, &[0x10, 6]);
    chip.passes(50 * MICROSECOND - 1);
    assert_eq!(reads(&mut chip, 0x70, 3), NOTHING_YET);
    chip.passes(1);
    chip.passes(1_000 * MICROSECOND);
    assert!(chip.calls(), "it waits for whoever asked");
    assert_eq!(reads(&mut chip, 0x70, 4), [0x11, 6, 1, 2]);
    assert_eq!(reads(&mut chip, 0x70, 3), NOTHING_YET);
    // A START instead of a STOP ends a question too.
    start(&mut chip);
    assert!(send(&mut chip, 0xE0) && send(&mut chip, 0x10) && send(&mut chip, 4));
    start(&mut chip);
    assert_eq!(waits(&mut chip), 50);
    assert_eq!(reads(&mut chip, 0x70, 4), [0x11, 4, 1, 1]);
}

/// The examples of the description, and what the memory does with bits.
#[test]
fn the_memory_is_written_read_and_erased() {
    let mut chip = InterfaceChip::default();
    let write = [0x0B, 0, 0, 0x10, 0, 0, 0, 4, 0x31, 0x32, 0x33, 0x34];
    assert_eq!(asks(&mut chip, 0x72, &write, 12), write);
    assert_eq!(
        chip.memory()[0x0F..0x15],
        [0xFF, 0x31, 0x32, 0x33, 0x34, 0xFF]
    );
    let read = [0x0A, 0, 0, 0x10, 0, 0, 0, 4];
    let wanted = [read.as_slice(), &[0x31, 0x32, 0x33, 0x34, 0]].concat();
    assert_eq!(asks(&mut chip, 0x72, &read, 13), wanted);
    // A 0 stays: the bytes are not there afterwards, and that is an error.
    let write = [0x0B, 0, 0, 0x10, 0, 0, 0, 4, 0xF0, 0x32, 0x33, 0x34];
    assert_eq!(asks(&mut chip, 0x72, &write, 3), NOTHING_YET);
    assert_eq!(chip.memory()[0x10..0x14], [0x30, 0x32, 0x33, 0x34]);
    let last = SIZE - 4;
    let [_, high, middle, low] = (last as u32).to_be_bytes();
    let write = [0x0B, high, middle, low, 0, 0, 0, 4, 1, 2, 3, 4];
    assert_eq!(asks(&mut chip, 0x72, &write, 12), write);
    assert_eq!(chip.memory()[last..], [1, 2, 3, 4]);
    let read = [0x0A, 0, 0, 0x10, 1, 0, 0, 4];
    let wanted = [read.as_slice(), &[0, 0]].concat();
    assert_eq!(
        asks(&mut chip, 0x72, &read, 10),
        wanted,
        "more than there is"
    );
    // The first two sectors, and then the last one. The byte between the two places means nothing.
    chip.inside.memory[2 * SECTOR] = 7;
    assert_eq!(
        asks(&mut chip, 0x72, &[0x0C, 0, 0, 0, 0, 0, 4, 0], 3),
        [0x0C, 0x39, 0]
    );
    assert!(chip.memory()[..2 * SECTOR].iter().all(|byte| *byte == 0xFF));
    assert_eq!((chip.memory()[2 * SECTOR], chip.memory()[last]), (7, 1));
    let [_, high, middle, low] = ((SIZE - SECTOR) as u32).to_be_bytes();
    let erase = [0x0C, high, middle, low, 0xFF, high, middle, low];
    assert_eq!(asks(&mut chip, 0x72, &erase, 3), [0x0C, 0x39, 0]);
    assert_eq!((chip.memory()[2 * SECTOR], chip.memory()[last]), (7, 0xFF));
}

#[test]
fn what_the_memory_refuses() {
    let mut chip = InterfaceChip::default();
    let end = (SIZE as u32).to_be_bytes();
    let last = ((SIZE - 4) as u32).to_be_bytes();
    let before = chip.memory().to_vec();
    for question in [
        [0x0B, 0, 0, 0x10, 0, 0, 0, 4, 1, 2, 3].as_slice(),
        &[0x0B, 0, 0, 0x10, 0, 0, 0, 4, 1, 2, 3, 4, 5],
        &[0x0B, 0, 0, 0x12, 0, 0, 0, 4, 1, 2, 3, 4],
        &[0x0B, 0, 0, 0x10, 0, 0, 0, 2, 1, 2],
        &[0x0B, end[1], end[2], end[3], 0, 0, 0, 4, 1, 2, 3, 4],
        &[
            0x0B, last[1], last[2], last[3], 0, 0, 0, 8, 1, 2, 3, 4, 5, 6, 7, 8,
        ],
        &[0x0B, 0, 0, 0x10, 0, 0, 0],
        &[0x0A, end[1], end[2], end[3], 0, 0, 0, 4],
        &[0x0A, 0, 0, 0, 0, 0, 4],
        &[0x0C, 0, 1, 0, 0, 0, 4, 0],
        &[0x0C, 0, 0, 0, 0, 0, 1, 0],
        &[0x0C, 0, 4, 0, 0, 0, 0, 0],
        &[0x0C, 0, 0, 0, 0, end[1], end[2], end[3]],
        &[0x0C, 0, 0, 0],
        &[0x0C, 0, 0, 0, 0, 0, 4],
        &[0x0D, 0, 0, 0x10, 0, 0, 0, 4, 1, 2, 3, 4],
        &[0x01, 1],
        &[0x02, 1, 2, 3],
        &[0x03, 1, 1],
        &[0x09, 1, 2, 3, 4],
        &[0x0D],
        &[0x20],
    ] {
        assert_eq!(
            asks(&mut chip, 0x72, question, 3),
            NOTHING_YET,
            "{question:x?}"
        );
    }
    assert_eq!(
        (chip.memory(), chip.file()),
        (before.as_slice(), &File::FIRST)
    );
}

/// An answer has what fits into one transfer, and a question no more than that.
#[test]
fn as_much_as_a_transfer_can_have() {
    let mut chip = InterfaceChip::default();
    let bytes: Vec<u8> = (0..=255).cycle().take(SECTOR).collect();
    chip.inside.memory[SECTOR..2 * SECTOR].copy_from_slice(&bytes);
    let answer = asks(&mut chip, 0x72, &[0x0A, 0, 4, 0, 0, 0, 4, 0], MOST + 2);
    assert_eq!(answer[8..MOST], bytes);
    assert_eq!(answer[MOST..], [0, 0]);
    let answer = asks(&mut chip, 0x72, &[0x0A, 0, 4, 0, 0, 0, 4, 1], 12);
    assert_eq!(answer, [0x0A, 0, 4, 0, 0, 0, 4, 1, 0, 0, 0, 0]);
    let [_, high, middle, low] = ((SIZE - 4) as u32).to_be_bytes();
    let answer = asks(&mut chip, 0x72, &[0x0A, high, middle, low, 0, 0, 0, 5], 10);
    assert_eq!(answer[8..], [0, 0], "it goes over the end");
    let answer = asks(&mut chip, 0x72, &[0x0A, high, middle, low, 0, 0, 0, 4], 13);
    assert_eq!(answer[8..], [0xFF, 0xFF, 0xFF, 0xFF, 0]);
    let write = [[0x0B, 0, 0, 0, 0, 0, 4, 0].as_slice(), &bytes, &[1, 2]].concat();
    assert_eq!(writes(&mut chip, 0x72, &write), Some(MOST));
    waits(&mut chip);
    assert_eq!(reads(&mut chip, 0x72, 2), [0x0B, 0]);
    assert_eq!(chip.memory()[..SECTOR], bytes);
}

#[test]
fn the_file_is_what_a_program_makes_it() {
    let mut chip = InterfaceChip::default();
    let mut ask = |question: &[u8], count| asks(&mut chip, 0x72, question, count);
    assert_eq!(ask(&[1], 13), *b"\x01DATA    BIN\0");
    assert_eq!(ask(&[2], 6), [2, 0, 1, 0xF8, 0, 0]);
    assert_eq!(ask(&[3], 3), [3, 0, 0]);
    assert_eq!(ask(&[9], 10), [9, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(ask(&[6], 3), [6, 127, 0]);
    assert_eq!(ask(&[7], 4), [7, 4, 0, 0]);
    assert_eq!(ask(&[8], 2), [8, 0x39]);

    assert_eq!(ask(b"\x01MY_DATA0HTM", 13), *b"\x01MY_DATA0HTM\0");
    assert_eq!(ask(&[2, 0, 1, 0xFC, 0], 6), [2, 0, 1, 0xFC, 0, 0]);
    assert_eq!(ask(&[2, 0, 1, 0xFC, 1], 2), [0x20, 0x39]);
    assert_eq!(ask(&[3, 5], 3), [3, 5, 0]);
    let window = [9, 0, 0, 4, 0, 0, 0, 8, 0];
    assert_eq!(ask(&window, 9), window);
    assert_eq!(ask(&[9, 0, 0, 4, 1, 0, 0, 4, 0], 2), [0x20, 0x39]);
    let file = File {
        name: *b"MY_DATA0HTM",
        is_visible: true,
        size: 0x1_FC00,
        window: [0x400, 0x800],
    };
    assert_eq!(ask(&[1], 12), *b"\x01MY_DATA0HTM");
    assert_eq!(ask(&[2], 5), [2, 0, 1, 0xFC, 0]);
    assert_eq!(ask(&[3], 2), [3, 1]);
    assert_eq!(ask(&[9], 9), window);
    assert_eq!(
        ask(&[9, 0, 0, 4, 0, 0, 0, 4, 0], 2),
        [9, 0],
        "an empty window"
    );
    assert_eq!(
        ask(&[9, 0, 0, 0, 1, 1, 0, 0, 0], 2),
        [9, 0],
        "the highest byte counts"
    );
    ask(&window, 9);
    assert_eq!(*chip.file(), file);
    asks(&mut chip, 0x72, &[5], 1);
    assert_eq!(*chip.file(), File::FIRST);
}

/// What a computer finds on the drive of the board.
#[test]
fn a_computer_sees_the_file_when_it_may() {
    let mut chip = InterfaceChip::default();
    chip.inside.memory[..8].copy_from_slice(&[0x41, 0x42, 0x4B, 0xF0, 0x09, 0x43, 0x44, 0x45]);
    assert_eq!(chip.shown(), None);
    asks(&mut chip, 0x72, &[3, 1], 1);
    let (name, bytes) = chip.shown().expect("it is visible");
    assert_eq!((name.as_str(), bytes.len()), ("DATA.BIN", SIZE - SECTOR));
    assert_eq!(bytes, chip.memory()[..SIZE - SECTOR]);
    // Three bytes as digits, and two behind them.
    asks(&mut chip, 0x72, b"\x01MY_DATA HTM", 1);
    asks(&mut chip, 0x72, &[2, 0, 0, 0, 7], 1);
    asks(&mut chip, 0x72, &[9, 0, 0, 0, 2, 0, 0, 0, 5], 1);
    assert_eq!(
        chip.shown(),
        Some(("MY_DATA.HTM".to_owned(), b"AB4BF009CD".to_vec()))
    );
    // All of it, and a window that goes over the end.
    asks(&mut chip, 0x72, &[2, 0, 1, 0xFC, 0], 1);
    asks(
        &mut chip,
        0x72,
        &[9, 0, 1, 0xFB, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF],
        1,
    );
    let (_, bytes) = chip.shown().expect("it is visible");
    assert_eq!(
        (bytes.len(), &bytes[SIZE - 1..]),
        (SIZE + 1, b"FF".as_slice())
    );
}

#[test]
fn the_name_of_the_file() {
    let mut chip = InterfaceChip::default();
    for (name, wanted) in [
        (b"LOG     TXT", Some(b"LOG     TXT")),
        (b"A_9Z    CSV", Some(b"A_9Z    CSV")),
        (b"SOUND   WAV", Some(b"SOUND   WAV")),
        (b"PAGE    HTM", Some(b"PAGE    HTM")),
        (b"DATA    BIN", Some(b"DATA    BIN")),
        (b"IMAGE   PNG", Some(b"IMAGE   BIN")),
        (b" LOG    TXT", None),
        (b"log     TXT", None),
        (b"LO.G    TXT", None),
        (b"LOG     TX\0", None),
    ] {
        let before = chip.file().name;
        let question = [&[1], name.as_slice()].concat();
        let answer = asks(&mut chip, 0x72, &question, 2);
        assert_eq!(answer[0] == 1, wanted.is_some(), "{name:?}");
        assert_eq!(chip.file().name, *wanted.unwrap_or(&before), "{name:?}");
    }
}

/// The assumed times to write and to erase. The file is written only if it is another one.
#[test]
fn how_long_it_works() {
    let mut chip = InterfaceChip::default();
    let words = |count: u8| {
        [
            vec![0x0B, 0, 0, 0, 0, 0, 0, 4 * count],
            vec![0xFF; 4 * usize::from(count)],
        ]
        .concat()
    };
    let [_, high, middle, low] = ((SIZE - SECTOR) as u32).to_be_bytes();
    for (question, wanted, is_right) in [
        (vec![1], 50, true),
        (words(0), 50, true),
        (words(1), 115, true),
        (words(9), 635, true),
        (vec![0x0C, 0, 4, 0, 0, 0, 4, 0], 14_050, true),
        (vec![0x0C, 0, 4, 0, 0xFF, 0, 4, 0], 14_050, true),
        (vec![0x0C, 0, 4, 0, 0, 0, 0x10, 0], 56_050, true),
        (vec![0x0C, 0, 4, 0, 0, 0, 0, 0], 50, false),
        (vec![0x0C, 0, 0, 0, 0, high, middle, low], 1_778_050, true),
        (vec![0x0C, 0, 0, 0, 0, 0xFF, 0, 0], 1_778_050, false),
        (vec![0x0C, 0, 0], 50, false),
        (vec![4], 50, true),
        (vec![3, 1], 50, true),
        (vec![4], 14_050, true),
        (vec![4], 50, true),
        (vec![5], 14_050, true),
        (vec![4], 50, true),
    ] {
        assert_eq!(writes(&mut chip, 0x72, &question), Some(question.len()));
        assert_eq!(waits(&mut chip), wanted, "{question:x?}");
        let answer = reads(&mut chip, 0x72, 1);
        assert_eq!(
            answer,
            [if is_right { question[0] } else { 0x20 }],
            "{question:x?}"
        );
    }
    // The other address has no memory.
    writes(&mut chip, 0x70, &[4]);
    assert_eq!(waits(&mut chip), 50);
}

/// What is said about it has no room for its memory.
#[test]
fn it_says_little() {
    assert!(format!("{:?}", InterfaceChip::default()).len() < 500);
}
