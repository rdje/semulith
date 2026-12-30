//! The commands of a serial NOR flash memory, against the W25Q128JV's data sheet (revision F, §8).
use super::*;
use crate::expectations::steps;

const READING: &str =
    include_str!("../../../../profiles/spi-nor-lab-v0/expectations/reading.expected.sexp");
const WRITING: &str =
    include_str!("../../../../profiles/spi-nor-lab-v0/expectations/writing.expected.sexp");
const GOING_ON: &str =
    include_str!("../../../../profiles/spi-nor-lab-v0/expectations/going-on.expected.sexp");
const RESET_FILE: &str =
    include_str!("../../../../profiles/spi-nor-lab-v0/expectations/reset.expected.sexp");

/// A frame of 8 bits over one line.
fn one(sent: u8) -> Frame {
    over(1, Some(sent))
}

fn over(lanes: u32, sent: Option<u8>) -> Frame {
    Frame {
        mode: 0,
        lanes,
        bits: 8,
        sent,
    }
}

/// One command from the fall of the select pin to its rise: what came back with each frame.
fn say(flash: &mut Flash, frames: &[Frame]) -> Vec<u8> {
    flash.select(0);
    let answers = frames.iter().map(|frame| flash.transfer(*frame)).collect();
    flash.select(1);
    answers
}

fn send(flash: &mut Flash, bytes: &[u8]) -> Vec<u8> {
    let frames: Vec<Frame> = bytes.iter().map(|byte| one(*byte)).collect();
    say(flash, &frames)
}

fn status(flash: &mut Flash) -> u8 {
    send(flash, &[0x05, 0])[1]
}

/// A clock with a cycle in each microsecond.
const MHZ: u64 = 1_000_000;

/// Let the memory finish what it does.
fn wait(flash: &mut Flash) {
    while flash.left != 0 {
        flash.passes(100);
    }
}

/// Let so many microseconds pass, in as few cycles as can be.
fn pass(flash: &mut Flash, microseconds: u64) {
    for (hz, count) in [(100, microseconds / 10_000), (MHZ, microseconds % 10_000)] {
        for _ in 0..count {
            flash.passes(hz);
        }
    }
}

/// Enable writing, give the command, and wait until it is over.
fn write(flash: &mut Flash, bytes: &[u8]) {
    send(flash, &[0x06]);
    send(flash, bytes);
    wait(flash);
}

/// A memory whose first bytes count up, with something at the end.
fn filled() -> Flash {
    let mut flash = Flash::new();
    let bytes: Vec<u8> = (0..=255).collect();
    assert!(flash.put(0, &bytes) && flash.put(0x1_2300, &bytes));
    assert!(flash.put(SIZE - 2, &[0xE1, 0xE2]));
    flash
}

// ---- the dossier's expected reads: only the stimulus, prose there, is written here ------------------------------------

/// Hold every read that a step names to its value.
fn observe(flash: &mut Flash, bytes: &[u8], number: usize, pinned: &[(&str, &str)]) {
    assert!(!pinned.is_empty(), "step {number}");
    for (name, wanted) in pinned {
        let found = match *name {
            "status" => vec![status(flash)],
            "first" => send(flash, &[0x03, 0, 0x10, 0, 0]).split_off(4),
            "bytes" => bytes.to_vec(),
            other => panic!("{other}"),
        };
        let found: String = found.iter().map(|byte| format!("{byte:02x}")).collect();
        assert_eq!(format!("0x{found}"), *wanted, "step {number}: {name}");
    }
}

fn with_four_bytes() -> Flash {
    let mut flash = Flash::new();
    assert!(flash.put(0x1000, &[0x10, 0x32, 0x54, 0x76]));
    flash
}

#[test]
fn five_ways_to_read() {
    let mut flash = with_four_bytes();
    let pause = |lanes, clocks| {
        vec![
            Frame {
                bits: lanes,
                ..over(lanes, None)
            };
            clocks
        ]
    };
    let bytes = |lanes, bytes: &[u8]| -> Vec<Frame> {
        bytes.iter().map(|byte| over(lanes, Some(*byte))).collect()
    };
    let ways = [
        (0x03, bytes(1, &[0, 0x10, 0]), vec![], 1, 4),
        (0x0B, bytes(1, &[0, 0x10, 1]), pause(1, 8), 1, 2),
        (0x3B, bytes(1, &[0, 0x10, 3]), pause(1, 8), 2, 2),
        (0xBB, bytes(2, &[0, 0x10, 2, 0xF0]), vec![], 2, 2),
        (0xEB, bytes(4, &[0, 0x10, 0, 0xF0]), pause(4, 4), 4, 1),
    ];
    let steps = steps(READING);
    assert_eq!(steps.len(), ways.len());
    for (number, (code, address, between, data, count)) in ways.into_iter().enumerate() {
        let frames = [
            vec![one(code)],
            address,
            between,
            vec![over(data, None); count],
        ]
        .concat();
        let mut answers = say(&mut flash, &frames);
        let came = answers.split_off(frames.len() - count);
        observe(&mut flash, &came, number + 1, &steps[number]);
    }
}

#[test]
fn a_block_is_erased_and_a_page_programmed() {
    let mut flash = with_four_bytes();
    let stimulus: [(&[&[u8]], u64); 6] = [
        (&[], 0),
        (&[&[0x06]], 0),
        (&[&[0x20, 0, 0x12, 0x34]], 0),
        (&[], 45_000),
        (&[&[0x02, 0, 0x10, 0, 0x5A]], 0),
        (&[&[0x06], &[0x02, 0, 0x10, 0xFF, 0xA1, 0xB2]], 400),
    ];
    let steps = steps(WRITING);
    assert_eq!(steps.len(), stimulus.len());
    for (number, (commands, time)) in stimulus.iter().enumerate() {
        for command in *commands {
            send(&mut flash, command);
        }
        pass(&mut flash, *time);
        observe(&mut flash, &[], number + 1, &steps[number]);
    }
    assert_eq!(flash.bytes()[0x10FF], 0xA1);
}

#[test]
fn the_two_commands_of_a_reset() {
    let mut flash = Flash::new();
    let stimulus: [(&[u8], u64); 3] = [
        (&[0x06, 0x66, 0x99], 0),
        (&[], 30),
        (&[0x06, 0x66, 0x04, 0x06, 0x99], 0),
    ];
    let steps = steps(RESET_FILE);
    assert_eq!(steps.len(), stimulus.len());
    for (number, (commands, time)) in stimulus.iter().enumerate() {
        for command in *commands {
            send(&mut flash, &[*command]);
        }
        pass(&mut flash, *time);
        observe(&mut flash, &[], number + 1, &steps[number]);
    }
}

// ---- each command, its form and its time ---------------------------------------------------------------------------------

#[test]
fn a_new_memory_is_erased() {
    let flash = Flash::new();
    assert_eq!(flash.bytes().len(), 4 * 1024 * 1024, "32 Mbit");
    assert!(flash.bytes().iter().all(|byte| *byte == 0xFF));
    assert_eq!(flash.notes(), Notes::default());
}

#[test]
fn an_image_that_does_not_fit_is_not_taken() {
    let mut flash = Flash::new();
    assert!(flash.put(SIZE - 2, &[1, 2]));
    assert!(!flash.put(SIZE - 1, &[3, 4]));
    assert!(!flash.put(usize::MAX, &[3, 4]));
    assert_eq!(flash.bytes()[SIZE - 2..], [1, 2]);
}

#[test]
fn each_read_command_has_its_lines_and_its_pause() {
    // §8.1.2 and §8.1.3: the command, the lines of the address, the clocks of the pause, the lines of the data.
    for (command, address, pause, data) in [
        (0x03, 1, 0, 1),
        (0x0B, 1, 8, 1),
        (0x3B, 1, 8, 2),
        (0x6B, 1, 8, 4),
        (0xBB, 2, 4, 2),
        (0xEB, 4, 6, 4),
    ] {
        let mut flash = filled();
        let mut frames = vec![one(command)];
        frames.extend([0x01, 0x23, 0x42].map(|byte| over(address, Some(byte))));
        // The pause in frames as short as the lines allow.
        for _ in 0..pause {
            frames.push(Frame {
                bits: address,
                ..over(address, Some(0))
            });
        }
        frames.extend([over(data, None); 3]);
        let answers = say(&mut flash, &frames);
        let at = answers.len() - 3;
        assert_eq!(answers[at..], [0x42, 0x43, 0x44], "{command:#x}");
        assert!(answers[..at].iter().all(|answer| *answer == 0xFF));
        assert_eq!(flash.notes(), Notes::default(), "{command:#x}");
        // One clock less, and the first frame of data does not fit into what is left of the pause.
        if pause > 0 {
            frames.remove(4);
            assert_eq!(
                say(&mut flash, &frames),
                [0xFF].repeat(at + 2),
                "{command:#x}"
            );
            assert_eq!(flash.notes().out_of_form, 1);
        }
    }
}

#[test]
fn a_read_goes_on_to_the_end_and_then_from_the_start() {
    let mut flash = filled();
    let [_, high, middle, low] = (SIZE as u32 - 2).to_be_bytes();
    let answers = send(&mut flash, &[0x03, high, middle, low, 0, 0, 0, 0]);
    assert_eq!(answers[4..], [0xE1, 0xE2, 0, 1]);
}

#[test]
fn a_write_has_to_be_enabled_each_time() {
    let mut flash = filled();
    assert_eq!(status(&mut flash), 0);
    send(&mut flash, &[0x02, 0x01, 0x23, 0x07, 0x00]);
    assert_eq!(flash.bytes()[0x1_2307], 0x07);
    assert_eq!(flash.notes().not_enabled, 1);
    send(&mut flash, &[0x06]);
    assert_eq!(status(&mut flash), 0b10);
    send(&mut flash, &[0x02, 0x01, 0x23, 0x07, 0x00]);
    wait(&mut flash);
    assert_eq!(flash.bytes()[0x1_2307], 0x00);
    assert_eq!(status(&mut flash), 0, "used up");
    send(&mut flash, &[0x02, 0x01, 0x23, 0x08, 0x00]);
    assert_eq!(flash.bytes()[0x1_2308], 0x08);
    assert_eq!(flash.notes().not_enabled, 2);
    // And it can be taken back.
    send(&mut flash, &[0x06]);
    send(&mut flash, &[0x04]);
    assert_eq!(status(&mut flash), 0);
}

#[test]
fn the_status_repeats() {
    let mut flash = Flash::new();
    send(&mut flash, &[0x06]);
    assert_eq!(send(&mut flash, &[0x05, 0, 0, 0]), [0xFF, 2, 2, 2]);
}

#[test]
fn programming_only_clears_bits() {
    let mut flash = Flash::new();
    for (byte, left) in [(0xF0, 0xF0), (0x3C, 0x30), (0xFF, 0x30)] {
        write(&mut flash, &[0x02, 0, 0, 5, byte]);
        assert_eq!(flash.bytes()[4..7], [0xFF, left, 0xFF]);
    }
}

#[test]
fn programming_stays_in_its_page() {
    // §8.2.13: the addressing wraps to the beginning of the page.
    let mut flash = Flash::new();
    write(&mut flash, &[0x02, 0, 1, 0xFE, 1, 2, 3, 4]);
    assert_eq!(flash.bytes()[0x1FE..0x200], [1, 2]);
    assert_eq!(flash.bytes()[0x100..0x103], [3, 4, 0xFF]);
    assert_eq!(flash.bytes()[0x200], 0xFF);
    // Of more than 256 bytes the later ones take the places of the earlier.
    let mut long = vec![0x02, 0, 3, 0];
    long.extend((0..258).map(|n| if n < 2 { 0x00 } else { n as u8 }));
    write(&mut flash, &long);
    assert_eq!(flash.bytes()[0x300..0x304], [0, 1, 2, 3]);
    let mut other = vec![0x02, 0, 4, 0];
    other.extend([0x0F, 0x0F]);
    other.extend([0xFF; 254]);
    other.extend([0xF0, 0xF0]);
    write(&mut flash, &other);
    assert_eq!(flash.bytes()[0x400..0x403], [0xF0, 0xF0, 0xFF]);
}

#[test]
fn a_program_command_without_data_does_nothing() {
    let mut flash = filled();
    send(&mut flash, &[0x06]);
    send(&mut flash, &[0x02, 0, 0, 1]);
    assert_eq!(flash.bytes(), filled().bytes());
    assert_eq!(status(&mut flash), 0b10, "and uses nothing up");
}

#[test]
fn each_erase_command_has_its_size() {
    for (command, size) in [(0x20, 0x1000), (0x52, 0x8000), (0xD8, 0x1_0000)] {
        let mut flash = Flash::new();
        assert!(flash.put(0, &vec![0; 0x4_0000]));
        // An address in the middle of a block, not at its start.
        write(&mut flash, &[command, 0x01, 0x9A, 0xBC]);
        let from = 0x1_9ABC / size * size;
        for (at, byte) in flash.bytes()[..0x4_0000].iter().enumerate() {
            let is_erased = (from..from + size).contains(&at);
            assert_eq!(*byte == 0xFF, is_erased, "{command:#x} {at:#x}");
        }
        assert_eq!(status(&mut flash), 0);
        // Without a whole address it is no command, and with more than that neither.
        for address in [&[0; 2][..], &[0; 4]] {
            write(&mut flash, &[&[command], address].concat());
            assert_eq!(flash.bytes()[0], 0);
            assert_eq!(status(&mut flash), 0b10);
        }
        assert_eq!(flash.notes().out_of_form, 1);
    }
    for command in [0xC7, 0x60] {
        let mut flash = filled();
        send(&mut flash, &[command]);
        assert_eq!(flash.bytes()[1], 1, "not enabled");
        write(&mut flash, &[command, 0]);
        assert_eq!(
            flash.bytes()[1],
            1,
            "§8.2.18: the select pin has to rise after the eighth bit"
        );
        write(&mut flash, &[command]);
        assert!(flash.bytes().iter().all(|byte| *byte == 0xFF));
    }
}

#[test]
fn a_command_without_data_ends_with_its_code() {
    for (first, code, left) in [(0x04, 0x06, 0), (0x06, 0x04, 0b10), (0x66, 0x99, 0)] {
        let mut flash = Flash::new();
        send(&mut flash, &[first]);
        send(&mut flash, &[code, 0]);
        assert_eq!((status(&mut flash), flash.left), (left, 0), "{code:#x}");
        assert_eq!(flash.notes().out_of_form, 1);
    }
}

#[test]
fn a_write_takes_its_time_and_only_the_status_is_answered() {
    // §9.6, the typical times in microseconds. The last is of a memory four times as large.
    for (command, time) in [
        (&[0x02, 0, 0, 0, 0x55][..], 400),
        (&[0x20, 0, 0, 0], 45_000),
        (&[0x52, 0, 0, 0], 120_000),
        (&[0xD8, 0, 0, 0], 150_000),
        (&[0xC7], 10_000_000),
        (&[0x60], 10_000_000),
    ] {
        let mut flash = filled();
        send(&mut flash, &[0x06]);
        send(&mut flash, command);
        pass(&mut flash, time - 1);
        assert_eq!(status(&mut flash), 0b11, "{command:x?}");
        assert_eq!(flash.notes().too_early, 0);
        // Reads, writes and a reset are not heard.
        assert_eq!(send(&mut flash, &[0x03, 0x01, 0x23, 7, 0]), [0xFF; 5]);
        for other in [
            &[0x04][..],
            &[0x06],
            &[0x20, 1, 0x23, 0],
            &[0x66],
            &[0x99],
            &[0x9F],
        ] {
            send(&mut flash, other);
        }
        assert_eq!(flash.notes().too_early, 7);
        assert_eq!(status(&mut flash), 0b11, "{command:x?}");
        // A status that is read on and on shows the end.
        flash.select(0);
        flash.transfer(one(0x05));
        assert_eq!(flash.transfer(one(0)), 0b11);
        flash.passes(MHZ);
        assert_eq!(flash.transfer(one(0)), 0);
        flash.select(1);
        if command[0] < 0xC0 && command[0] != 0x60 {
            assert_eq!(send(&mut flash, &[0x03, 0x01, 0x23, 7, 0])[4], 7);
        }
        assert_eq!((flash.notes().unknown, flash.notes().not_enabled), (0, 0));
    }
}

#[test]
fn time_is_counted_with_the_clock_that_passes() {
    let mut flash = Flash::new();
    send(&mut flash, &[0x06]);
    send(&mut flash, &[0x02, 0, 0, 0, 0]);
    // 5 cycles of 32,768 Hz are 152.6 microseconds, and 247.4 are 3,959 cycles of 16 MHz.
    for _ in 0..5 {
        flash.passes(32_768);
    }
    for _ in 0..3_958 {
        flash.passes(16 * MHZ);
    }
    assert_eq!(status(&mut flash), 0b11);
    flash.passes(16 * MHZ);
    assert_eq!(status(&mut flash), 0);
    // Time alone does nothing to a memory that is ready.
    send(&mut flash, &[0x06]);
    flash.passes(1);
    assert_eq!(status(&mut flash), 0b10);
}

#[test]
fn after_a_reset_nothing_is_heard_for_30_microseconds() {
    // §6.4
    let mut flash = filled();
    send(&mut flash, &[0x66]);
    send(&mut flash, &[0x99]);
    pass(&mut flash, 29);
    assert_eq!(status(&mut flash), 0xFF);
    assert_eq!(send(&mut flash, &[0x03, 0, 0, 7, 0])[4], 0xFF);
    assert_eq!(flash.notes().too_early, 2);
    flash.passes(MHZ);
    assert_eq!(status(&mut flash), 0);
    assert_eq!(send(&mut flash, &[0x03, 0, 0, 7, 0])[4], 7);
    // And the next write says its status again.
    send(&mut flash, &[0x06]);
    send(&mut flash, &[0x20, 0, 0, 0]);
    assert_eq!(status(&mut flash), 0b11);
}

#[test]
fn a_reset_takes_two_commands_in_a_row() {
    // §8.2.37
    for (between, left) in [(vec![], 0), (vec![0x05], 0b10), (vec![0x9F], 0b10)] {
        let mut flash = Flash::new();
        send(&mut flash, &[0x06]);
        send(&mut flash, &[0x66]);
        if !between.is_empty() {
            send(&mut flash, &between);
        }
        send(&mut flash, &[0x99]);
        wait(&mut flash);
        assert_eq!(status(&mut flash), left, "{between:x?}");
    }
    let mut flash = Flash::new();
    send(&mut flash, &[0x06]);
    send(&mut flash, &[0x99]);
    assert_eq!(status(&mut flash), 0b10, "alone it is nothing");
}

#[test]
fn an_unknown_command_is_noted_and_not_guessed() {
    let mut flash = filled();
    assert_eq!(send(&mut flash, &[0x9F, 0, 0, 0]), [0xFF; 4]);
    let notes = Notes {
        unknown: 1,
        last_unknown: Some(0x9F),
        ..Notes::default()
    };
    assert_eq!(flash.notes(), notes);
    // What comes after it is no command.
    assert_eq!(send(&mut flash, &[0x90, 0x03, 0, 0, 7, 0]), [0xFF; 6]);
    assert_eq!(flash.notes().unknown, 2);
    assert_eq!(send(&mut flash, &[0x03, 0, 0, 7, 0])[4], 7);
}

#[test]
fn a_memory_that_is_not_selected_says_nothing() {
    let mut flash = filled();
    for frame in [0x03, 0, 0, 7, 0] {
        assert_eq!(flash.transfer(one(frame)), 0xFF);
    }
    assert_eq!(flash.notes(), Notes::default());
    // Another pin's select is not its own.
    flash.select(0b10);
    for frame in [0x03, 0, 0, 7] {
        flash.transfer(one(frame));
    }
    assert_eq!(flash.transfer(one(0)), 7);
    flash.select(0b01);
    assert_eq!(flash.transfer(one(0)), 0xFF);
}

#[test]
fn a_frame_in_another_form_ends_the_command() {
    let wrong = [
        over(2, Some(0)),
        Frame { bits: 7, ..one(0) },
        Frame { mode: 1, ..one(0) },
        Frame { mode: 2, ..one(0) },
    ];
    for frame in wrong {
        // As the command itself.
        let mut flash = filled();
        send(&mut flash, &[0x06]);
        let command = Frame {
            sent: Some(0xC7),
            ..frame
        };
        say(&mut flash, &[command]);
        assert_eq!(flash.bytes()[1], 1);
        assert_eq!((flash.notes().out_of_form, flash.notes().unknown), (1, 0));
        // In an address, and in the data of a write: it does not happen.
        for before in [vec![0x20, 0, 0], vec![0x02, 0, 0, 1, 0]] {
            let mut frames: Vec<Frame> = before.iter().map(|byte| one(*byte)).collect();
            frames.push(frame);
            frames.push(one(0));
            say(&mut flash, &frames);
            assert_eq!(flash.bytes()[1], 1, "{before:x?} {frame:?}");
            assert_eq!(status(&mut flash), 0b10);
        }
        assert_eq!(flash.notes().out_of_form, 3);
    }
    // In the pause of a read: 4 clocks over two lines.
    for (frame, is_right) in [
        (over(2, Some(0)), true),
        (over(4, Some(0)), true),
        (over(1, Some(0)), false),
        (
            Frame {
                mode: 1,
                ..over(2, Some(0))
            },
            false,
        ),
    ] {
        let mut flash = filled();
        let mut frames = vec![one(0xBB)];
        frames.extend([over(2, Some(0)), over(2, Some(0)), over(2, Some(9))]);
        frames.extend(vec![frame; if frame.lanes == 4 { 2 } else { 1 }]);
        frames.push(over(2, None));
        let answers = say(&mut flash, &frames);
        assert_eq!(answers.last() == Some(&9), is_right, "{frame:?}");
        assert_eq!(flash.notes().out_of_form, u64::from(!is_right));
    }
    // Mode 3 samples at the same edge as mode 0.
    let mut flash = filled();
    let frames = [0x03, 0, 0, 9, 0].map(|byte| Frame {
        mode: 3,
        ..one(byte)
    });
    assert_eq!(say(&mut flash, &frames)[4], 9);
}

// ---- reads without their command -------------------------------------------------------------------------------------------

/// The type of memory that has all of it.
const GOING: Part = Part {
    size: 2 << 20,
    goes_on: true,
    has_second_status: true,
};

/// The clocks between the mode bits and the data of `EBh`.
fn four_clocks() -> Vec<Frame> {
    let frame = Frame {
        bits: 4,
        ..over(4, None)
    };
    vec![frame; 4]
}

fn driven(lanes: u32, bytes: &[u8]) -> Vec<Frame> {
    bytes.iter().map(|byte| over(lanes, Some(*byte))).collect()
}

#[test]
fn a_read_without_its_command() {
    let mut flash = Flash::of(GOING);
    assert!(flash.put(0x1000, &[0x10, 0x32, 0x54, 0x76]));
    let released = |count| vec![over(4, None); count];
    let stimulus = [
        (
            vec![
                [driven(1, &[0xEB]), driven(4, &[0, 0x10, 0, 0xA0])].concat(),
                four_clocks(),
                released(1),
            ],
            1,
        ),
        (
            vec![driven(4, &[0, 0x10, 2, 0xA0]), four_clocks(), released(2)],
            2,
        ),
    ];
    let steps = steps(GOING_ON);
    assert_eq!(steps.len(), 3);
    for (number, (frames, count)) in stimulus.into_iter().enumerate() {
        let mut answers = say(&mut flash, &frames.concat());
        let came = answers.split_off(answers.len() - count);
        observe(&mut flash, &came, number + 1, &steps[number]);
    }
    say(&mut flash, &released(16));
    send(&mut flash, &[0xFF, 0xFF]);
    let came = send(&mut flash, &[0x03, 0, 0x10, 1, 0]).split_off(4);
    observe(&mut flash, &came, 3, &steps[2]);
}

/// A second account, clock by clock: what comes back, and whether the next read has no command.
fn account(bytes: &[u8], lines: u32, frames: &[Frame]) -> (Vec<u8>, bool) {
    let (mut heard, mut clock, mut is_lost) = (Vec::new(), 0, false);
    let data_begin = 32 / lines + if lines == 4 { 4 } else { 0 };
    let mut answers = Vec::new();
    let number = |levels: &[bool]| {
        levels
            .iter()
            .fold(0_usize, |sum, level| 2 * sum + usize::from(*level))
    };
    let mut count = 0;
    for frame in frames {
        let mut answer = 0xFF;
        if clock < data_begin {
            for at in 0..frame.bits.div_ceil(frame.lanes) {
                for line in (0..lines).rev() {
                    let bit = 7 - (at * frame.lanes + frame.lanes - 1 - line.min(frame.lanes - 1));
                    let is_driven = line < frame.lanes && frame.sent.is_some();
                    heard.push(!is_driven || frame.sent.unwrap() >> bit & 1 != 0);
                }
                clock += 1;
            }
            is_lost = clock > data_begin;
        } else if !is_lost && frame.lanes == lines && frame.bits == 8 {
            answer = bytes[(number(&heard[..24]) + count) % bytes.len()];
            count += 1;
        } else {
            is_lost = true;
        }
        answers.push(answer);
    }
    (answers, heard.len() < 32 || number(&heard[24..32]) == 0xA0)
}

#[test]
fn random_reads_without_their_command() {
    let mut seed = 0x2545_F491_4F6C_DD1D_u64;
    let mut random = |below: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 16) % below
    };
    let mut flash = Flash::of(GOING);
    let content: Vec<u8> = (0..GOING.size)
        .map(|at| (at ^ at >> 7 ^ at >> 13) as u8)
        .collect();
    assert!(flash.put(0, &content));
    let (mut without, mut ended, mut lost) = (0, 0, 0);
    let mut open = None;
    for _ in 0..40_000 {
        let lines = open.unwrap_or(if random(2) == 0 { 2 } else { 4 });
        let mode = [0xA0, 0xA0, 0xA0, 0xA0, 0xF0, 0xFF, 0xA5, 0x20][random(8) as usize];
        let address = [
            random(256) as u8,
            random(256) as u8,
            random(256) as u8,
            mode,
        ];
        let mut frames = driven(lines, &address);
        if lines == 4 {
            frames.extend(four_clocks());
        }
        frames.extend(vec![over(lines, None); random(4) as usize]);
        if open.is_some() && random(4) == 0 {
            // Whatever a host sends that means something else.
            frames = (0..random(24))
                .map(|_| {
                    let lanes = 1 << random(3);
                    let sent =
                        [None, Some(0xFF), Some(0xA0), Some(random(256) as u8)][random(4) as usize];
                    let bits = if random(4) == 0 { lanes } else { 8 };
                    Frame {
                        bits,
                        ..over(lanes, sent)
                    }
                })
                .collect();
        }
        let (answers, goes_on) = account(&content, lines, &frames);
        let mut all = frames.clone();
        let code = if lines == 2 { 0xBB } else { 0xEB };
        if open.is_none() {
            all.insert(0, one(code));
        }
        let before = flash.notes().out_of_form;
        let mut came = say(&mut flash, &all);
        if open.is_none() {
            assert_eq!(came.remove(0), 0xFF);
        }
        assert_eq!(came, answers, "{open:?} {all:x?}");
        without += u32::from(open.is_some());
        ended += u32::from(!goes_on);
        lost += u32::from(flash.notes().out_of_form != before);
        open = goes_on.then_some(lines);
        assert_eq!(flash.goes_on.map(|shape| shape.address), open);
    }
    assert!(
        without > 10_000 && ended > 5_000 && lost > 1_000,
        "{without} {ended} {lost}"
    );
}

#[test]
fn the_mode_bits_of_a_memory_that_cannot_go_on() {
    for (code, lines) in [(0xBB, 2), (0xEB, 4)] {
        let mut flash = filled();
        say(
            &mut flash,
            &[driven(1, &[code]), driven(lines, &[0, 0, 5, 0xA0])].concat(),
        );
        assert_eq!(send(&mut flash, &[0x03, 0, 0, 7, 0])[4], 7);
        assert_eq!(flash.notes(), Notes::default());
    }
}

#[test]
fn the_other_reads_have_no_mode_bits() {
    let mut flash = Flash::of(GOING);
    assert!(flash.put(0, &[1, 2, 3]));
    for code in [0x0B, 0x3B, 0x6B] {
        // The pause has the same bits as the mode that goes on.
        send(&mut flash, &[code, 0, 0, 0, 0xA0]);
        assert_eq!(send(&mut flash, &[0x03, 0, 0, 1, 0])[4], 2, "{code:#x}");
    }
}

#[test]
fn a_clock_mode_that_it_does_not_have() {
    let mut flash = Flash::of(GOING);
    let first = [driven(1, &[0xEB]), driven(4, &[0, 0, 0, 0xA0])].concat();
    say(&mut flash, &first);
    let other: Vec<Frame> = driven(4, &[0, 0, 0, 0xFF])
        .into_iter()
        .map(|frame| Frame { mode: 1, ..frame })
        .collect();
    assert_eq!(say(&mut flash, &other), [0xFF; 4]);
    assert_eq!(flash.notes().out_of_form, 1);
    assert!(flash.goes_on.is_some(), "no mode bits have come");
}

#[test]
fn another_size_and_the_second_status() {
    let mut flash = Flash::of(GOING);
    assert_eq!(flash.bytes().len(), 2 * 1024 * 1024);
    assert!(flash.put(5, &[0x77]) && !flash.put(GOING.size, &[0]));
    // An address behind the end counts from the start.
    assert_eq!(send(&mut flash, &[0x03, 0x20, 0, 5, 0])[4], 0x77);
    assert_eq!(send(&mut flash, &[0x35, 0, 0])[1..], [2, 2]);
    // The time for everything goes by the size.
    send(&mut flash, &[0x06]);
    send(&mut flash, &[0xC7]);
    pass(&mut flash, 4_999_999);
    assert_eq!(send(&mut flash, &[0x35, 0])[1], 2, "also while it writes");
    assert_eq!(status(&mut flash), 0b11);
    pass(&mut flash, 1);
    assert_eq!(status(&mut flash), 0);
    assert_eq!(flash.bytes()[5], 0xFF);
    // While a reset is under way it gives none.
    send(&mut flash, &[0x66]);
    send(&mut flash, &[0x99]);
    assert_eq!(send(&mut flash, &[0x35, 0])[1], 0xFF);
}

#[test]
fn an_address_in_another_form() {
    for (code, lines) in [(0x03, 1), (0x20, 1), (0xBB, 2), (0xEB, 4)] {
        let right = over(lines, Some(0));
        let others = [1, 2, 4].into_iter().filter(|lanes| *lanes != lines);
        let forms = others.map(|lanes| over(lanes, Some(0)));
        for form in forms.chain([Frame { bits: 7, ..right }]) {
            for place in 0..3 {
                let mut flash = filled();
                let mut frames = vec![right; 3];
                frames[place] = form;
                frames.insert(0, one(code));
                frames.extend(vec![over(lines, None); 8]);
                assert_eq!(say(&mut flash, &frames), [0xFF; 12], "{code:#x} {form:?}");
                assert_eq!(flash.notes().out_of_form, 1);
            }
        }
    }
}

#[test]
fn the_pin_of_another_device_changes_nothing() {
    let mut flash = filled();
    flash.select(0b10);
    for byte in [0x03, 0, 0] {
        flash.transfer(one(byte));
        flash.select(0b00);
        flash.select(0b10);
    }
    flash.transfer(one(0x21));
    assert_eq!(flash.transfer(one(0)), 0x21);
    flash.select(0b11);
    flash.select(0b01);
    assert_eq!(flash.transfer(one(0x9F)), 0xFF);
    assert_eq!(flash.notes(), Notes::default());
}
