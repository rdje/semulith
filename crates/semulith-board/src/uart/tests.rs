//! The UART against its dossier's expected values, then against the board's two decisions.
//!
//! The values come from the expectation files themselves, which were derived from the manual on
//! 2026-10-02, before this model existed. Only the stimulus, prose there, is written here.
use super::*;

const RESET: &str =
    include_str!("../../../../profiles/sifive-uart-lab-v0/expectations/reset.expected.sexp");
const TX_FIFO: &str =
    include_str!("../../../../profiles/sifive-uart-lab-v0/expectations/tx-fifo.expected.sexp");
const RX_WATERMARK: &str =
    include_str!("../../../../profiles/sifive-uart-lab-v0/expectations/rx-watermark.expected.sexp");

/// One step of an expectation file: its register, and the bits it pins with their values.
/// `None` is a step that pins nothing, on purpose.
type Pinned<'a> = Option<(&'a str, u32, u32)>;

/// The quoted text after `key` in `text`.
fn quoted<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.split_once(key)?.1.split('"').next()
}

/// The mask and bits a value pins: a whole word (`0x...`), or a list of `bitN=V`.
fn pins(value: &str) -> (u32, u32) {
    if let Some(hex) = value.strip_prefix("0x") {
        return (u32::MAX, u32::from_str_radix(hex, 16).unwrap());
    }
    let (mut mask, mut bits) = (0, 0);
    for (bit, value) in value
        .split("; ")
        .filter_map(|part| part.strip_prefix("bit")?.split_once('='))
    {
        let bit: u32 = bit.parse().unwrap();
        mask |= 1 << bit;
        bits |= value.parse::<u32>().unwrap() << bit;
    }
    assert_ne!(mask, 0, "a named register with no pinned bit: {value}");
    (mask, bits)
}

/// Every step of `file`, in order.
fn steps(file: &str) -> Vec<Pinned<'_>> {
    let mut steps = Vec::new();
    for text in file.split("(step (n ").skip(1) {
        let number = steps.len() + 1;
        assert!(
            text.starts_with(&format!("{number})")),
            "steps count from 1"
        );
        steps.push(quoted(text, "(reg \"").map(|register| {
            let (mask, bits) = pins(quoted(text, "(value \"").unwrap());
            (register, mask, bits)
        }));
    }
    steps
}

/// The offset of a register the expectation files name.
fn offset(register: &str) -> u64 {
    match register {
        "txdata" => TXDATA,
        "rxdata" => RXDATA,
        "txctrl" => TXCTRL,
        "rxctrl" => RXCTRL,
        "ie" => IE,
        "ip" => IP,
        "div" => DIV,
        other => panic!("no such register: {other}"),
    }
}

fn read(uart: &mut Uart, offset: u64) -> u32 {
    u32::try_from(uart.load(offset, AccessWidth::W).unwrap()).unwrap()
}

fn write(uart: &mut Uart, offset: u64, word: u32) {
    uart.store(offset, AccessWidth::W, u64::from(word)).unwrap();
}

/// Read the register a step names and hold it to the bits the step pins.
fn observe(uart: &mut Uart, number: usize, pinned: Pinned<'_>) {
    let (register, mask, bits) = pinned.expect("this step pins a value");
    let value = read(uart, offset(register));
    assert_eq!(
        value & mask,
        bits,
        "step {number}: {register} read {value:#010x}"
    );
}

#[test]
fn the_stated_reset_values() {
    let steps = steps(RESET);
    assert_eq!(steps.len(), 5);
    for (index, step) in steps[..4].iter().enumerate() {
        observe(&mut Uart::new(&[]), index + 1, *step);
    }
    assert_eq!(steps[4], None, "the X-marked flags stay unpinned");
}

#[test]
fn the_transmit_fifo_fills_and_ignores_the_ninth_character() {
    let steps = steps(TX_FIFO);
    assert_eq!(steps.len(), 4);
    let mut uart = Uart::new(&[]);
    write(&mut uart, TXDATA, 0x41);
    observe(&mut uart, 1, steps[0]);
    for character in 0x42..=0x47 {
        write(&mut uart, TXDATA, character);
        observe(&mut uart, 2, steps[1]);
    }
    write(&mut uart, TXDATA, 0x48);
    observe(&mut uart, 3, steps[2]);
    write(&mut uart, TXDATA, 0x49);
    observe(&mut uart, 4, steps[3]);
    assert_eq!(uart.notes().lost_characters, 1);
    write(&mut uart, TXCTRL, 1);
    assert_eq!(
        uart.finish(),
        b"ABCDEFGH",
        "the ignored character never surfaces"
    );
}

#[test]
fn received_characters_come_out_in_order_and_the_watermarks_follow() {
    let steps = steps(RX_WATERMARK);
    assert_eq!(steps.len(), 8);
    let mut uart = Uart::new(b"ABC");
    write(&mut uart, RXCTRL, 1);
    for _ in 0..3 {
        read(&mut uart, IP);
    }
    for number in 1..=5 {
        observe(&mut uart, number, steps[number - 1]);
    }
    assert_eq!(steps[5], None, "the drained FIFO's watermark is unpinned");
    write(&mut uart, TXCTRL, 0x0001_0000);
    observe(&mut uart, 7, steps[6]);
    write(&mut uart, TXDATA, 0x41);
    assert_eq!(
        steps[7], None,
        "occupancy equal to the threshold is unpinned"
    );
}

#[test]
fn a_polling_driver_sends_everything_and_meets_a_full_fifo() {
    let line = b"twenty-one characters";
    let mut uart = Uart::new(&[]);
    write(&mut uart, TXCTRL, 1);
    for _ in 0..8 {
        write(&mut uart, TXDATA, u32::from(b'.'));
    }
    let mut waits = 0;
    for character in line {
        while read(&mut uart, TXDATA) == FULL {
            waits += 1;
            assert!(waits < 100, "the FIFO never drains");
        }
        write(&mut uart, TXDATA, u32::from(*character));
    }
    assert!(waits > 0, "the driver's wait loop never ran");
    assert_eq!(uart.notes(), Notes::default());
    assert_eq!(uart.finish(), [b"........".as_slice(), line].concat());
}

#[test]
fn a_driver_that_ignores_full_loses_characters() {
    let mut uart = Uart::new(&[]);
    write(&mut uart, TXCTRL, 1);
    for character in b"0123456789" {
        write(&mut uart, TXDATA, u32::from(*character));
    }
    assert_eq!(uart.sent(), b"", "no access but a poll moves the wire");
    assert_eq!(uart.finish(), b"01234567");
    assert_eq!(uart.notes().lost_characters, 2);
}

#[test]
fn a_poll_answers_first_and_then_one_character_moves_each_way() {
    for poll in [TXDATA, RXDATA, IP] {
        let mut uart = Uart::new(b"xy");
        write(&mut uart, TXCTRL, 1);
        write(&mut uart, RXCTRL, 1);
        write(&mut uart, TXDATA, u32::from(b'a'));
        write(&mut uart, TXDATA, u32::from(b'b'));
        for register in [TXCTRL, RXCTRL, IE, DIV, 0x1C] {
            read(&mut uart, register);
        }
        assert_eq!(
            (uart.sent(), uart.rx.len()),
            (b"".as_slice(), 0),
            "not a poll"
        );
        let answer = read(&mut uart, poll);
        assert_eq!(
            answer,
            if poll == RXDATA { EMPTY } else { 0 },
            "the state it found"
        );
        assert_eq!(
            (uart.sent(), uart.rx.len()),
            (b"a".as_slice(), 1),
            "one each way"
        );
    }
}

#[test]
fn a_channel_that_is_off_moves_nothing() {
    let mut uart = Uart::new(b"held");
    write(&mut uart, TXDATA, u32::from(b'q'));
    for _ in 0..20 {
        assert_eq!(read(&mut uart, RXDATA), EMPTY);
    }
    assert_eq!(uart.finish(), b"");
    write(&mut uart, RXCTRL, 1);
    read(&mut uart, IP);
    assert_eq!(
        read(&mut uart, RXDATA),
        u32::from(b'h'),
        "the recording waited"
    );
}

#[test]
fn a_full_receive_fifo_holds_the_wire_and_loses_nothing() {
    let recording = b"more than eight characters";
    let mut uart = Uart::new(recording);
    write(&mut uart, RXCTRL, 1);
    for _ in 0..20 {
        read(&mut uart, IP);
    }
    assert_eq!(uart.rx.len(), FIFO_DEPTH);
    let mut received = Vec::new();
    for _ in recording {
        received.push(u8::try_from(read(&mut uart, RXDATA)).unwrap());
    }
    assert_eq!(received, recording);
    assert_eq!(read(&mut uart, RXDATA), EMPTY);
}

#[test]
fn a_watermark_is_the_level_of_its_fifo() {
    for threshold in 0..8_u32 {
        for held in 0..=8_u32 {
            let mut uart = Uart::new(&[0x55; 8]);
            for _ in 0..held {
                write(&mut uart, TXDATA, 0);
            }
            write(&mut uart, TXCTRL, threshold << 16);
            write(&mut uart, RXCTRL, 1);
            for _ in 0..held {
                read(&mut uart, IP);
            }
            write(&mut uart, RXCTRL, threshold << 16);
            let expected = u32::from(held < threshold) | u32::from(held > threshold) << 1;
            assert_eq!(
                read(&mut uart, IP),
                expected,
                "{held} held, threshold {threshold}"
            );
        }
    }
}

#[test]
fn only_defined_bits_are_kept_and_the_others_are_noted() {
    for (register, fields) in [
        (TXCTRL, 0x0007_0003),
        (RXCTRL, 0x0007_0001),
        (IE, 3),
        (DIV, 0x000F_FFFF),
    ] {
        let mut uart = Uart::new(&[]);
        write(&mut uart, register, fields);
        assert_eq!(
            (read(&mut uart, register), uart.notes().undefined_bits),
            (fields, 0)
        );
        write(&mut uart, register, u32::MAX);
        assert_eq!(
            (read(&mut uart, register), uart.notes().undefined_bits),
            (fields, 1)
        );
        write(&mut uart, register, 0);
        assert_eq!(
            (read(&mut uart, register), uart.notes().undefined_bits),
            (0, 1)
        );
    }
    let mut uart = Uart::new(&[]);
    write(&mut uart, TXDATA, FULL | 0x41);
    write(&mut uart, TXDATA, 0xFFFF_FF42);
    write(&mut uart, TXCTRL, 1);
    assert_eq!(uart.finish(), b"AB");
    assert_eq!(
        uart.notes().undefined_bits,
        1,
        "the full flag is defined, bits 30 to 8 are not"
    );
}

#[test]
fn read_only_registers_ignore_writes() {
    let mut uart = Uart::new(b"k");
    write(&mut uart, RXCTRL, 1);
    read(&mut uart, IP);
    let before = uart.clone();
    write(&mut uart, RXDATA, u32::MAX);
    write(&mut uart, IP, u32::MAX);
    assert_eq!(uart, before);
}

#[test]
fn an_offset_with_no_register_reads_zero_and_is_noted() {
    let mut uart = Uart::new(b"k");
    write(&mut uart, RXCTRL, 1);
    let mut expected = uart.clone();
    for offset in [0x1C, 0x20, 0x100, 0xFFC] {
        assert_eq!(read(&mut uart, offset), 0);
        write(&mut uart, offset, u32::MAX);
        expected.notes.off_map += 2;
        assert_eq!(
            uart, expected,
            "nothing but the note changed at {offset:#x}"
        );
    }
}

#[test]
fn a_refused_access_changes_nothing() {
    let mut uart = Uart::new(b"k");
    write(&mut uart, TXCTRL, 1);
    write(&mut uart, RXCTRL, 1);
    write(&mut uart, TXDATA, u32::from(b'a'));
    read(&mut uart, IP);
    write(&mut uart, TXDATA, u32::from(b'b'));
    let before = uart.clone();
    for offset in [TXDATA, RXDATA, TXCTRL, RXCTRL, IE, IP, DIV, 0x20] {
        for width in [AccessWidth::B, AccessWidth::H, AccessWidth::D] {
            assert_eq!(uart.load(offset, width), Err(Failure::AccessFault));
            assert_eq!(uart.store(offset, width, 0x5A), Err(Failure::AccessFault));
        }
        for skew in 1..4 {
            assert_eq!(
                uart.load(offset + skew, AccessWidth::W),
                Err(Failure::Misaligned)
            );
            assert_eq!(
                uart.store(offset + skew, AccessWidth::W, 1),
                Err(Failure::Misaligned)
            );
        }
    }
    assert_eq!(uart, before);
}

#[test]
fn a_store_uses_its_low_word_only() {
    let mut uart = Uart::new(&[]);
    uart.store(DIV, AccessWidth::W, 0xFFFF_FFFF_0000_0010)
        .unwrap();
    assert_eq!(
        (read(&mut uart, DIV), uart.notes()),
        (0x10, Notes::default())
    );
}
