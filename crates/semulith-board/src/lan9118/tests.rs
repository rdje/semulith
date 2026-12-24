//! The LAN9118 against its dossier's expected values and the datasheet's own examples, then
//! against the board's decisions.
use super::narrow::Narrow;
use super::*;
use crate::expectations::{pins, steps, Pinned};

const RESET: &str =
    include_str!("../../../../profiles/lan9118-lab-v0/expectations/reset.expected.sexp");
const TX_SPACE: &str =
    include_str!("../../../../profiles/lan9118-lab-v0/expectations/tx-fifo-space.expected.sexp");
const RX_REPLAY: &str =
    include_str!("../../../../profiles/lan9118-lab-v0/expectations/rx-replay.expected.sexp");

/// `MAC_CR` with both directions on, in full duplex, filtering by address.
const ON: u32 = 1 << 20 | TXEN | RXEN;
/// The modes of `MAC_CR` that take every frame, all but this station's, and what the hash table
/// has.
const PRMS: u32 = 1 << 18;
const INVFILT: u32 = 1 << 17;
const HO: u32 = 1 << 15;
/// The station address the tests program.
pub(super) const STATION: [u8; 6] = [0x02, 0x00, 0x5E, 0x10, 0x20, 0x30];
pub(super) const EVERYONE: [u8; 6] = [0xFF; 6];
/// Command A: a packet's first and last buffer.
const FIRST: u32 = 1 << 13;
const LAST: u32 = 1 << 12;

fn read(chip: &mut Lan9118, offset: u64) -> u32 {
    u32::try_from(chip.load(offset, AccessWidth::W).unwrap()).unwrap()
}

fn store(chip: &mut Lan9118, offset: u64, word: u32) -> Result<(), Failure> {
    chip.store(offset, AccessWidth::W, u64::from(word))
}

fn write(chip: &mut Lan9118, offset: u64, word: u32) {
    store(chip, offset, word).unwrap();
}

fn read_mac(chip: &mut Lan9118, index: u32) -> u32 {
    write(chip, MAC_CSR_CMD, BUSY | MAC_READ | index);
    assert_eq!(read(chip, MAC_CSR_CMD) & BUSY, 0, "the operation is over");
    read(chip, MAC_CSR_DATA)
}

fn try_mac(chip: &mut Lan9118, index: u32, word: u32) -> Result<(), Failure> {
    write(chip, MAC_CSR_DATA, word);
    store(chip, MAC_CSR_CMD, BUSY | index)
}

fn write_mac(chip: &mut Lan9118, index: u32, word: u32) {
    try_mac(chip, index, word).unwrap();
}

fn read_phy(chip: &mut Lan9118, index: u32) -> u32 {
    write_mac(chip, 6, 1 << 11 | index << 6 | 1);
    assert_eq!(read_mac(chip, 6) & 1, 0, "the cycle is over");
    read_mac(chip, 7)
}

fn try_phy(chip: &mut Lan9118, index: u32, value: u32) -> Result<(), Failure> {
    write_mac(chip, 7, value);
    try_mac(chip, 6, 1 << 11 | index << 6 | 0b11)
}

/// The value of a register the expectation files name, read the way a driver reads it.
fn value_of(chip: &mut Lan9118, register: &str) -> u32 {
    let offset = match register {
        "id_rev" => ID_REV,
        "byte_test" => BYTE_TEST,
        "int_sts" => INT_STS,
        "int_en" => INT_EN,
        "irq_cfg" => IRQ_CFG,
        "fifo_int" => FIFO_INT,
        "rx_cfg" => RX_CFG,
        "tx_cfg" => TX_CFG,
        "rx_dp_ctl" => RX_DP_CTL,
        "afc_cfg" => AFC_CFG,
        "hw_cfg" => HW_CFG,
        "rx_fifo_inf" => RX_FIFO_INF,
        "tx_fifo_inf" => TX_FIFO_INF,
        "pmt_ctrl" => PMT_CTRL,
        "gpt_cfg" => GPT_CFG,
        "gpt_cnt" => GPT_CNT,
        "word_swap" => WORD_SWAP,
        "rx_drop" => RX_DROP,
        "free_run" => FREE_RUN,
        "e2p_cmd" => E2P_CMD,
        "rx_status_fifo_port" => RX_STATUS,
        "rx_status_fifo_peek" => RX_STATUS_PEEK,
        "mac_cr" => return read_mac(chip, 1),
        "hashh" => return read_mac(chip, 4),
        "hashl" => return read_mac(chip, 5),
        "mii_acc" => return read_mac(chip, 6),
        "flow" => return read_mac(chip, 8),
        "phy_basic_status" => return read_phy(chip, 1),
        "phy_id1" => return read_phy(chip, 2),
        "phy_id2" => return read_phy(chip, 3),
        other => panic!("no such register: {other}"),
    };
    read(chip, offset)
}

/// Read each register the step `number` names, and hold it to the bits the step pins.
fn observe(chip: &mut Lan9118, number: usize, pinned: &[Pinned<'_>]) {
    assert!(!pinned.is_empty(), "step {number} pins a value");
    for (register, value) in pinned {
        let (mask, bits) = pins(value);
        let found = value_of(chip, register);
        assert_eq!(
            found & mask,
            bits,
            "step {number}: {register} read {found:#010x}"
        );
    }
}

/// A frame for `to`, whole and intact, with `data` after its length or type field.
pub(crate) fn ethernet(to: [u8; 6], kind: u16, data: &[u8]) -> Vec<u8> {
    let mut frame = [to, [0x02, 0, 0, 0, 0, 9]].concat();
    frame.extend(kind.to_be_bytes());
    frame.extend(data);
    let check = frame::check_sequence(&frame);
    frame.extend(check);
    frame
}

/// A chip that has been read, with its station address set, and `control` in `MAC_CR`.
fn started(frames: &[Vec<u8>], control: u32) -> Lan9118 {
    let mut chip = Lan9118::new(frames);
    read(&mut chip, BYTE_TEST);
    write(&mut chip, HW_CFG, MBO | 5 << 16);
    write_mac(&mut chip, 2, 0x3020);
    write_mac(&mut chip, 3, 0x105E_0002);
    write_mac(&mut chip, 1, control);
    write(&mut chip, TX_CFG, TX_ON);
    chip
}

/// Queue `packet` in one buffer, the way a driver does.
fn queue(chip: &mut Lan9118, tag: u32, packet: &[u8]) {
    let length = u32::try_from(packet.len()).unwrap();
    write(chip, TX_DATA, FIRST | LAST | length);
    write(chip, TX_DATA, tag << 16 | length);
    words(chip, packet);
}

/// Write `bytes` to the transmit port, in words filled up with ones.
fn words(chip: &mut Lan9118, bytes: &[u8]) {
    for chunk in bytes.chunks(4) {
        let mut word = [0xFF; 4];
        word[..chunk.len()].copy_from_slice(chunk);
        write(chip, TX_DATA, u32::from_le_bytes(word));
    }
}

/// Counting bytes, so that a lost or moved one shows.
pub(super) fn counting(length: usize) -> Vec<u8> {
    (0..length).map(|n| (n % 251) as u8).collect()
}

/// Take the oldest frame: its status word, and the bytes that word says it has.
fn take(chip: &mut Lan9118) -> (u32, Vec<u8>) {
    let status = read(chip, RX_STATUS);
    let length = (status >> 16 & 0x3FFF) as usize;
    let mut bytes: Vec<u8> = (0..length.div_ceil(4))
        .flat_map(|_| read(chip, RX_DATA).to_le_bytes())
        .collect();
    bytes.truncate(length);
    (status, bytes)
}

#[test]
fn the_stated_reset_values() {
    let steps = steps(RESET);
    assert_eq!(steps.len(), 14);
    let mut chip = Lan9118::new(&[]);
    for (index, pinned) in steps.iter().enumerate() {
        if index == 11 {
            assert!(pinned.is_empty(), "the station address is unpinned");
        } else {
            observe(&mut chip, index + 1, pinned);
        }
    }
    assert_eq!(chip.notes(), Notes::default());
}

#[test]
fn the_transmit_fifo_counts_its_free_space() {
    let steps = steps(TX_SPACE);
    assert_eq!(steps.len(), 6);
    let mut chip = Lan9118::new(&[]);
    observe(&mut chip, 1, &steps[0]);
    for word in [0x0000_303C, 0x0000_003C] {
        write(&mut chip, TX_DATA, word);
    }
    words(&mut chip, &counting(60));
    observe(&mut chip, 2, &steps[1]);
    for word in [0x0000_3004, 0x0000_0004, 0x5A5A_5A5A] {
        write(&mut chip, TX_DATA, word);
    }
    observe(&mut chip, 3, &steps[2]);
    write(&mut chip, TX_DATA, 0x0000_2040);
    write(&mut chip, TX_DATA, 0x0000_0064);
    words(&mut chip, &counting(64));
    write(&mut chip, TX_DATA, 0x0000_1024);
    write(&mut chip, TX_DATA, 0x0000_0064);
    words(&mut chip, &counting(36));
    observe(&mut chip, 4, &steps[3]);
    assert_eq!(
        read(&mut chip, INT_STS) & interrupt::TXE,
        0,
        "three good packets"
    );
    write(&mut chip, TX_CFG, 0x0000_4000);
    observe(&mut chip, 5, &steps[4]);
    // One packet in three buffers of 2000 bytes, for a FIFO of 4608: only the overrun is wrong.
    for first in [FIRST, 0, 0] {
        write(&mut chip, TX_DATA, first | 2000);
        write(&mut chip, TX_DATA, 2000);
        words(&mut chip, &counting(2000));
    }
    observe(&mut chip, 6, &steps[5]);
    assert_ne!(read(&mut chip, INT_STS) & interrupt::TDFO, 0);
    assert_eq!(chip.finish(), [] as [Vec<u8>; 0], "TX_ON was never set");
}

#[test]
fn a_recorded_frame_is_received_word_by_word() {
    let steps = steps(RX_REPLAY);
    assert_eq!(steps.len(), 7);
    // An 802.3 frame of 46 data bytes: the file's status word has no type bit.
    let recorded = ethernet(EVERYONE, 46, &counting(46));
    assert_eq!(recorded.len(), 64);
    let mut chip = Lan9118::new(std::slice::from_ref(&recorded));
    read(&mut chip, BYTE_TEST);
    let control = read_mac(&mut chip, 1);
    write_mac(&mut chip, 1, control | RXEN);
    assert_eq!(read(&mut chip, INT_STS), 0, "the poll that lets it arrive");
    for number in 1..=4 {
        observe(&mut chip, number, &steps[number - 1]);
    }
    assert!(steps[4][0].1.contains("bytes 4n..4n+3"));
    for bytes in recorded.chunks(4) {
        assert_eq!(read(&mut chip, RX_DATA).to_le_bytes(), bytes);
    }
    observe(&mut chip, 6, &steps[5]);
    assert_eq!(read(&mut chip, INT_STS) & interrupt::RXE, 0);
    assert_eq!(read(&mut chip, RX_DATA), 0);
    observe(&mut chip, 7, &steps[6]);
}

#[test]
fn the_datasheet_s_first_example_is_one_packet_of_111_bytes() {
    // §3.12.6.1: three buffers, each padded to 16 bytes at its end.
    let packet = counting(111);
    let mut chip = started(&[], ON);
    let parts = [
        (FIRST, 7, &packet[..79], 10),
        (0, 0, &packet[79..94], 1),
        (LAST, 10, &packet[94..], 5),
    ];
    for (segment, offset, payload, end) in parts {
        let size = u32::try_from(payload.len()).unwrap();
        write(&mut chip, TX_DATA, 1 << 24 | offset << 16 | segment | size);
        write(&mut chip, TX_DATA, 0xBEEF_006F);
        let buffer = [
            vec![0xEE; offset as usize],
            payload.to_vec(),
            vec![0xEE; end],
        ]
        .concat();
        assert_eq!(buffer.len() % 16, 0, "the example's own padding");
        words(&mut chip, &buffer);
    }
    // Three commands A, one command B, and 21, 4 and 5 words that carry payload (§3.12.5).
    assert_eq!(read(&mut chip, TX_FIFO_INF), 4608 - 4 * (4 + 21 + 4 + 5));
    assert_eq!(chip.sent().len(), 1, "that poll let the packet leave");
    let (bytes, check) = chip.sent()[0].split_at(111);
    assert_eq!(bytes, packet);
    assert_eq!(check, frame::check_sequence(&packet));
    assert_eq!(read(&mut chip, TX_FIFO_INF), 1 << 16 | 4608);
    assert_eq!(read(&mut chip, TX_STATUS_PEEK), 0xBEEF_0000);
    assert_eq!(read(&mut chip, TX_STATUS), 0xBEEF_0000);
    assert_eq!(read(&mut chip, TX_FIFO_INF), 4608);
    assert_eq!(chip.notes(), Notes::default());
}

#[test]
fn the_datasheet_s_second_example_starts_inside_its_second_word() {
    // §3.12.6.2, with the offset its figure gives: 6 bytes, and 3 of padding.
    let packet = counting(183);
    let mut chip = started(&[], ON);
    write(&mut chip, TX_DATA, 6 << 16 | FIRST | LAST | 183);
    write(&mut chip, TX_DATA, 183);
    words(
        &mut chip,
        &[vec![0xEE; 6], packet.clone(), vec![0xEE; 3]].concat(),
    );
    assert_eq!(
        read(&mut chip, TX_FIFO_INF),
        4608 - 4 * (2 + 47),
        "the first word holds no payload"
    );
    assert_eq!(chip.sent()[0][..183], packet);
}

#[test]
fn a_buffer_ends_on_the_boundary_its_command_names() {
    for (code, boundary) in [(0, 4), (1, 16), (2, 32)] {
        for (offset, size) in [(0, 1), (3, 13), (31, 32), (0, 64), (17, 0)] {
            let mut chip = started(&[], ON);
            write(
                &mut chip,
                TX_DATA,
                code << 24 | offset << 16 | FIRST | LAST | size,
            );
            write(&mut chip, TX_DATA, size);
            let whole = (offset + size).next_multiple_of(boundary);
            words(&mut chip, &counting(whole as usize));
            // If the chip still expected data, this would not be taken as a packet.
            queue(&mut chip, 7, &counting(80));
            assert_eq!(chip.finish().len(), 2, "{boundary}: {offset} and {size}");
            let start = offset as usize;
            assert_eq!(
                chip.sent()[0][..size as usize],
                counting(whole as usize)[start..start + size as usize]
            );
        }
    }
}

#[test]
fn the_check_sequence_is_the_one_of_ieee_802_3() {
    // The published check value of this CRC, and one computed by another implementation.
    assert_eq!(
        frame::check_sequence(b"123456789"),
        0xCBF4_3926_u32.to_le_bytes()
    );
    let request = [EVERYONE.as_slice(), &STATION, &[0x08, 0x06], &[0; 46]].concat();
    assert_eq!(frame::check_sequence(&request), [0x0E, 0xDE, 0xC1, 0x34]);
}

#[test]
fn a_short_packet_is_filled_and_a_long_one_is_checked_as_its_command_says() {
    const NO_CHECK: u32 = 1 << 13;
    const NO_FILL: u32 = 1 << 12;
    // The packet's length, its command, and the lengths of the frame, the fill and the check.
    for (length, command, fill, check) in [
        (20, 0, 40, 4),
        (59, 0, 1, 4),
        (60, 0, 0, 4),
        (20, NO_CHECK, 40, 4),
        (62, NO_CHECK, 0, 4),
        (64, NO_CHECK, 0, 0),
        (20, NO_FILL, 0, 4),
        (20, NO_FILL | NO_CHECK, 0, 0),
        (1514, 0, 0, 4),
    ] {
        let packet = counting(length);
        let mut chip = started(&[], ON);
        let size = u32::try_from(length).unwrap();
        write(&mut chip, TX_DATA, FIRST | LAST | size);
        write(&mut chip, TX_DATA, command | size);
        words(&mut chip, &packet);
        let sent = &chip.finish()[0];
        let filled = [packet, vec![0; fill]].concat();
        assert_eq!(sent.len(), filled.len() + check, "{length} {command:#x}");
        assert_eq!(sent[..filled.len()], filled);
        assert_eq!(frame::is_intact(sent), check != 0);
    }
}

#[test]
fn each_direction_moves_one_frame_when_the_guest_asks_about_it() {
    // The read, whether a packet leaves, and whether a frame arrives.
    let polls = [
        (INT_STS, 1, 1),
        (RX_FIFO_INF, 0, 1),
        (RX_STATUS, 0, 1),
        (RX_STATUS_PEEK, 0, 1),
        (TX_FIFO_INF, 1, 0),
        (TX_STATUS, 1, 0),
        (TX_STATUS_PEEK, 1, 0),
    ];
    for (poll, leaves, arrives) in polls {
        let arriving = vec![ethernet(STATION, 0x0800, &counting(46)); 3];
        let mut chip = started(&arriving, ON);
        for tag in 1..4 {
            queue(&mut chip, tag, &counting(100));
        }
        for register in (0..0x100).step_by(4) {
            if polls.iter().all(|(poll, ..)| *poll != register) {
                read(&mut chip, register);
            }
        }
        write(&mut chip, INT_STS, interrupt::RXE);
        let moved = |chip: &Lan9118| (chip.sent().len(), 3 - chip.unread_frames());
        assert_eq!(moved(&chip), (0, 0), "not a poll");
        let answer = read(&mut chip, poll);
        let found = if poll == TX_FIFO_INF {
            4608 - 3 * 108
        } else {
            0
        };
        assert_eq!(answer, found, "{poll:#x} answers from the state it found");
        assert_eq!(moved(&chip), (leaves, arrives), "{poll:#x}");
        // A status location that holds a word gives it, and asks nothing.
        for (port, holds) in [
            (RX_STATUS_PEEK, arrives),
            (RX_STATUS, arrives),
            (TX_STATUS_PEEK, leaves),
            (TX_STATUS, leaves),
        ] {
            if holds == 1 {
                assert_ne!(read(&mut chip, port), 0);
                assert_eq!(moved(&chip), (leaves, arrives), "{port:#x} held a word");
            }
        }
    }
}

#[test]
fn a_frame_leaves_only_with_both_transmitters_on() {
    for (mac, transmitter, leaves) in [
        (ON, TX_ON, 1),
        (ON & !TXEN, TX_ON, 0),
        (ON, 0, 0),
        (ON, TX_ON | STOP_TX, 0),
    ] {
        let mut chip = started(&[], mac);
        write(&mut chip, TX_CFG, transmitter);
        queue(&mut chip, 1, &counting(80));
        read(&mut chip, INT_STS);
        assert_eq!(chip.finish().len(), leaves);
        // What did not leave is still there, and does once both are on (§3.12.8).
        write(&mut chip, TX_CFG, TX_ON);
        write_mac(&mut chip, 1, ON);
        assert_eq!(chip.finish().len(), 1);
    }
}

#[test]
fn stopping_a_side_raises_its_interrupt() {
    let mut chip = started(&[], ON);
    assert_eq!(read(&mut chip, INT_STS), 0);
    write(&mut chip, TX_CFG, TX_ON | STOP_TX);
    assert_eq!(read(&mut chip, TX_CFG), 0, "both bits clear themselves");
    assert_eq!(read(&mut chip, INT_STS), interrupt::TXSTOP);
    write(&mut chip, INT_STS, interrupt::TXSTOP);
    write_mac(&mut chip, 1, ON & !RXEN);
    assert_eq!(read(&mut chip, INT_STS), interrupt::RXSTOP);
    write(&mut chip, INT_STS, interrupt::RXSTOP);
    write_mac(&mut chip, 1, ON & !RXEN);
    assert_eq!(read(&mut chip, INT_STS), 0, "it was already off");
}

#[test]
fn a_contradicted_packet_is_not_sent_and_raises_the_error() {
    let buffer = |chip: &mut Lan9118, a: u32, b: u32, size: usize| {
        write(chip, TX_DATA, a | u32::try_from(size).unwrap());
        write(chip, TX_DATA, b);
        words(chip, &counting(size));
    };
    type Broken<'a> = (&'a str, bool, &'a dyn Fn(&mut Lan9118));
    let cases: [Broken<'_>; 8] = [
        ("shorter than stated", true, &|c| {
            buffer(c, FIRST | LAST, 81, 80)
        }),
        ("longer than stated", true, &|c| {
            buffer(c, FIRST | LAST, 79, 80)
        }),
        ("two commands B", true, &|c| {
            buffer(c, FIRST, 0x0001_00A0, 80);
            buffer(c, LAST, 0x0002_00A0, 80);
        }),
        ("no first buffer", true, &|c| buffer(c, LAST, 80, 80)),
        ("no last buffer", true, &|c| buffer(c, FIRST, 80, 80)),
        ("a middle buffer of three bytes", false, &|c| {
            buffer(c, FIRST, 163, 80);
            buffer(c, 0, 163, 3);
            buffer(c, LAST, 163, 80);
        }),
        ("nothing, with no first buffer", false, &|c| {
            buffer(c, LAST, 0, 0)
        }),
        ("over 2036 bytes in the MAC layer", false, &|c| {
            buffer(c, FIRST | LAST, 2037, 2037)
        }),
    ];
    for (what, error, packet) in cases {
        let mut chip = started(&[], ON);
        packet(&mut chip);
        queue(&mut chip, 9, &counting(80));
        assert_eq!(
            read(&mut chip, INT_STS),
            if error { interrupt::TXE } else { 0 },
            "{what}"
        );
        assert_eq!(
            chip.finish().len(),
            1,
            "{what}: only the good packet leaves"
        );
        assert_eq!(chip.notes().unsendable, 1, "{what}");
        assert_eq!(
            read(&mut chip, TX_STATUS),
            9 << 16,
            "{what}: and only it has a status"
        );
        assert_eq!(
            read(&mut chip, TX_FIFO_INF),
            4608,
            "{what}: both gave their space back"
        );
    }
}

#[test]
fn a_packet_may_fill_the_mac_layer() {
    let mut chip = started(&[], ON);
    queue(&mut chip, 1, &counting(2036));
    assert_eq!(chip.finish()[0].len(), 2036 + 4);
    assert_eq!(chip.notes(), Notes::default());
}

#[test]
fn a_repeated_command_b_needs_no_room() {
    let mut chip = started(&[], ON);
    // 2008, 2004 and 592 bytes leave room for one command A.
    for (first, size) in [(FIRST, 2000), (0, 2000), (0, 588)] {
        write(&mut chip, TX_DATA, first | size);
        write(&mut chip, TX_DATA, 1500);
        words(&mut chip, &counting(size as usize));
    }
    write(&mut chip, TX_DATA, 4);
    write(&mut chip, TX_DATA, 1500);
    assert_eq!(read(&mut chip, INT_STS) & interrupt::TDFO, 0);
    assert_eq!(read(&mut chip, TX_FIFO_INF), 0);
    write(&mut chip, TX_DATA, 0);
    assert_ne!(read(&mut chip, INT_STS) & interrupt::TDFO, 0);
}

#[test]
fn a_command_s_reserved_bits_are_noticed() {
    // Tables 3-11 and 3-12: every bit of the two words, and whether it is reserved.
    for bit in 0..32 {
        let mut chip = started(&[], ON);
        let reserved = matches!(bit, 26..=30 | 21..=23 | 14 | 15 | 11);
        write(&mut chip, TX_DATA, 1 << bit);
        assert_eq!(chip.notes().undefined_bits, u64::from(reserved), "A {bit}");
        let mut chip = started(&[], ON);
        write(&mut chip, TX_DATA, FIRST | LAST | 4);
        let reserved = matches!(bit, 14 | 15 | 11);
        write(&mut chip, TX_DATA, 1 << bit);
        assert_eq!(chip.notes().undefined_bits, u64::from(reserved), "B {bit}");
    }
    let mut chip = started(&[], ON);
    write(&mut chip, TX_DATA, 0b11 << 24);
    assert_eq!(chip.notes().undefined_bits, 1, "the fourth end alignment");
}

#[test]
fn a_full_status_fifo_stops_the_transmitter_or_loses_status() {
    for overrun_allowed in [false, true] {
        let mut chip = started(&[], ON);
        write(&mut chip, FIFO_INT, 0xFF7F_0000);
        write(
            &mut chip,
            TX_CFG,
            TX_ON | if overrun_allowed { TXSAO } else { 0 },
        );
        for tag in 0..127 {
            queue(&mut chip, tag, &counting(8));
            read(&mut chip, INT_STS);
        }
        assert_eq!(read(&mut chip, INT_STS), 0, "127 words are not above 127");
        for tag in 127..130 {
            queue(&mut chip, tag, &counting(8));
        }
        read(&mut chip, INT_STS);
        assert_eq!(read(&mut chip, TX_FIFO_INF) >> 16, 128);
        let levels = interrupt::TSFF | interrupt::TSFL;
        assert_eq!(read(&mut chip, INT_STS) & levels, levels);
        read(&mut chip, INT_STS);
        if overrun_allowed {
            assert_eq!(chip.sent().len(), 130, "the frames leave all the same");
            assert_eq!(
                read(&mut chip, TX_FIFO_INF) >> 16,
                0,
                "and the count reads zero"
            );
            assert_eq!(read(&mut chip, INT_STS), levels | interrupt::TXSO);
        } else {
            assert_eq!(chip.sent().len(), 128);
            assert_eq!(read(&mut chip, INT_STS), levels);
        }
        assert_eq!(read(&mut chip, TX_STATUS), 0, "tag 0 is the oldest");
        read(&mut chip, TX_FIFO_INF);
        let (sent, held) = if overrun_allowed {
            (130, 127)
        } else {
            (130, 128)
        };
        read(&mut chip, TX_STATUS_PEEK);
        if !overrun_allowed {
            read(&mut chip, TX_STATUS);
        }
        read(&mut chip, INT_STS);
        assert_eq!(chip.sent().len(), sent, "room lets the rest leave");
        assert_eq!(read(&mut chip, TX_FIFO_INF) >> 16, held);
        write(&mut chip, TX_CFG, TX_ON | TXS_DUMP);
        assert_eq!(read(&mut chip, TX_FIFO_INF), 4608);
    }
}

#[test]
fn a_frame_waits_for_the_receiver_but_not_for_room() {
    let recorded: Vec<Vec<u8>> = (0..12)
        .map(|n| ethernet(STATION, 0x0800, &[n; 1000]))
        .collect();
    let mut chip = started(&recorded, ON & !RXEN);
    for _ in 0..20 {
        assert_eq!(read(&mut chip, RX_FIFO_INF), 0);
    }
    assert_eq!(chip.unread_frames(), 12, "the recording waited");
    write_mac(&mut chip, 1, ON);
    for _ in 0..12 {
        read(&mut chip, RX_FIFO_INF);
    }
    // 1018 bytes take 1020 of the FIFO, which counts as full 16 bytes before its 10560.
    assert_eq!(read(&mut chip, RX_FIFO_INF), 10 << 16 | 10_200);
    assert_eq!(chip.unread_frames(), 0);
    let raised = interrupt::RXDF | interrupt::RSFL;
    assert_eq!(read(&mut chip, INT_STS), raised);
    assert_eq!(read(&mut chip, RX_DROP), 2);
    assert_eq!(read(&mut chip, RX_DROP), 0, "reading it clears it");
    for expected in &recorded[..10] {
        let (status, bytes) = take(&mut chip);
        assert_eq!(status, 1018 << 16 | 1 << 5, "an intact frame with a type");
        assert_eq!(bytes, *expected);
    }
    assert_eq!(read(&mut chip, RX_FIFO_INF), 0);
}

#[test]
fn the_receive_fifo_is_full_four_words_before_its_end() {
    // Table 5-3: with 14 KB for the transmitter, 1920 bytes and 32 status words are left.
    for (data, fits) in [(1904 - 18, true), (1904 - 17, false)] {
        let mut chip = Lan9118::new(&[ethernet(STATION, 0x0800, &counting(data))]);
        read(&mut chip, BYTE_TEST);
        write(&mut chip, HW_CFG, MBO | 14 << 16);
        assert_eq!(read(&mut chip, TX_FIFO_INF), 13824);
        write_mac(&mut chip, 1, 1 << 18 | RXEN);
        read(&mut chip, INT_STS);
        assert_eq!(read(&mut chip, RX_DROP), u32::from(!fits));
        assert_eq!(
            read(&mut chip, RX_FIFO_INF),
            if fits { 1 << 16 | 1904 } else { 0 }
        );
    }
}

#[test]
fn a_full_receive_status_fifo_is_an_error() {
    let recorded = vec![ethernet(STATION, 0x0800, &counting(46)); 34];
    let mut chip = Lan9118::new(&recorded);
    read(&mut chip, BYTE_TEST);
    write(&mut chip, FIFO_INT, 0xFF00_0000);
    write(&mut chip, HW_CFG, MBO | 14 << 16);
    write_mac(&mut chip, 1, 1 << 18 | 1 << 16 | RXEN);
    // 32 words of status; the data is skipped, so that only the status fills up.
    for _ in 0..32 {
        assert_eq!(
            read(&mut chip, INT_STS) & (interrupt::RSFF | interrupt::RXE),
            0
        );
        write(&mut chip, RX_DP_CTL, 1 << 31);
    }
    assert_eq!(read(&mut chip, INT_STS), interrupt::RSFF | interrupt::RSFL);
    let raised = interrupt::RXE | interrupt::RXDF | interrupt::RSFF | interrupt::RSFL;
    assert_eq!(read(&mut chip, INT_STS), raised);
    assert_eq!(read(&mut chip, RX_FIFO_INF), 32 << 16);
    assert_eq!(chip.notes().broken_rules, 0);
}

#[test]
fn the_address_filter_follows_table_3_1() {
    const MCPAS: u32 = 1 << 19;
    const HPFILT: u32 = 1 << 13;
    const BCAST: u32 = 1 << 11;
    let other = [0x02, 0, 0, 0, 0, 1];
    let group = [0x01, 0x00, 0x5E, 0, 0, 1];
    let stranger = [0x01, 0x00, 0x5E, 0, 0, 0xFB];
    // The hash table holds `group` (index 31) and `other` (index 32), computed elsewhere.
    let everything = [STATION, other, group, stranger, EVERYONE];
    for (control, accepted) in [
        (0, [true, false, false, false, true]),
        (BCAST, [true, false, false, false, false]),
        (HPFILT, [true, false, true, false, true]),
        (HO, [false, true, true, false, true]),
        (HO | HPFILT, [false, true, true, false, true]),
        (INVFILT, [false, true, true, true, true]),
        (INVFILT | HPFILT, [true, false, true, false, true]),
        (PRMS, [true; 5]),
        (PRMS | BCAST, [true; 5]),
        (MCPAS, [true, false, true, true, true]),
        (MCPAS | HO | HPFILT, [false, true, true, true, true]),
    ] {
        for all in [0, 1 << 31] {
            for (to, accepted) in everything.iter().zip(accepted) {
                let mut chip = started(&[ethernet(*to, 0x0800, &counting(46))], 0);
                write_mac(&mut chip, 5, 1 << 31);
                write_mac(&mut chip, 4, 1);
                write_mac(&mut chip, 1, all | control | RXEN);
                read(&mut chip, INT_STS);
                let status = read(&mut chip, RX_STATUS_PEEK);
                let failed = status >> 30 & 1 != 0;
                assert_eq!(
                    (status != 0, failed),
                    (accepted || all != 0, !accepted && all != 0),
                    "{control:#x} {to:x?}"
                );
                assert_eq!(
                    read(&mut chip, RX_DROP),
                    0,
                    "a refused frame is not a dropped one"
                );
            }
        }
    }
}

#[test]
fn a_status_word_says_what_the_frame_is() {
    const PASSBAD: u32 = 1 << 16;
    const PADSTR: u32 = 1 << 8;
    let runt = ethernet(STATION, 0x0800, &counting(20));
    let mut spoiled = ethernet(STATION, 0x0800, &counting(100));
    spoiled[30] ^= 4;
    let group = [0x01, 0, 0x5E, 0, 0, 1];
    let long = |kind| ethernet(STATION, kind, &counting(1501));
    let (typed, error) = (1 << 5, 1 << 15);
    for (what, control, frame, status) in [
        (
            "a type",
            0,
            ethernet(STATION, 0x0800, &counting(46)),
            64 << 16 | typed,
        ),
        (
            "the largest length",
            0,
            ethernet(STATION, 1500, &counting(1500)),
            1518 << 16,
        ),
        (
            "the least type",
            0,
            ethernet(STATION, 1501, &counting(1500)),
            1518 << 16 | typed,
        ),
        (
            "a group",
            1 << 19,
            ethernet(group, 0x0800, &counting(46)),
            64 << 16 | typed | 1 << 10,
        ),
        (
            "everyone",
            0,
            ethernet(EVERYONE, 0x0800, &counting(46)),
            64 << 16 | typed | 1 << 13,
        ),
        (
            "filled up",
            0,
            ethernet(STATION, 10, &counting(46)),
            64 << 16,
        ),
        (
            "a wrong length",
            0,
            ethernet(STATION, 60, &counting(61)),
            79 << 16 | 1 << 12,
        ),
        (
            "a runt",
            PASSBAD,
            runt.clone(),
            38 << 16 | error | 1 << 11 | typed,
        ),
        (
            "a runt that says it is longer",
            PASSBAD,
            ethernet(STATION, 100, &counting(20)),
            38 << 16 | error | 1 << 11 | 1 << 12,
        ),
        (
            "a runt of the length it says",
            PASSBAD,
            ethernet(STATION, 20, &counting(20)),
            38 << 16 | error | 1 << 11,
        ),
        (
            "a runt, stripped",
            PASSBAD | PADSTR,
            ethernet(STATION, 10, &counting(20)),
            24 << 16 | error | 1 << 11 | 1 << 12,
        ),
        (
            "a runt without a length",
            PASSBAD,
            [&STATION[..], &counting(6)].concat(),
            12 << 16 | error | 1 << 11,
        ),
        ("an ignored runt", 0, runt, 0),
        (
            "a wrong check",
            0,
            spoiled,
            118 << 16 | error | typed | 1 << 1,
        ),
        (
            "too long",
            0,
            long(0x0800),
            1519 << 16 | error | 1 << 7 | typed,
        ),
        ("a tagged frame", 0, long(0x8100), 1519 << 16 | typed),
        (
            "a register at zero names no tag",
            0,
            long(0),
            1519 << 16 | error | 1 << 7 | 1 << 12,
        ),
        (
            "stripped",
            PADSTR,
            ethernet(STATION, 10, &counting(46)),
            24 << 16,
        ),
        (
            "not stripped",
            PADSTR,
            ethernet(STATION, 46, &counting(46)),
            64 << 16,
        ),
    ] {
        let mut chip = started(std::slice::from_ref(&frame), 0);
        write_mac(&mut chip, 9, 0x8100);
        write_mac(&mut chip, 1, control | RXEN);
        read(&mut chip, INT_STS);
        let (found, bytes) = take(&mut chip);
        assert_eq!(found, status, "{what}: {found:#010x} for {status:#010x}");
        assert_eq!(bytes, frame[..bytes.len()], "{what}");
        assert_eq!(read(&mut chip, RX_FIFO_INF), 0, "{what}");
    }
}

#[test]
fn a_frame_over_2048_bytes_expires_the_watchdog() {
    for (length, expired) in [(2048, false), (2049, true)] {
        let recorded = ethernet(STATION, 0x0800, &counting(length - 18));
        let mut chip = started(&[recorded], ON);
        read(&mut chip, INT_STS);
        assert_eq!(read(&mut chip, INT_STS) & interrupt::RWT != 0, expired);
        assert_eq!(read(&mut chip, RX_STATUS) >> 4 & 1 != 0, expired);
    }
}

#[test]
fn received_words_are_laid_out_as_the_host_asked() {
    for (code, boundary) in [(0_u32, 4_usize), (1, 16), (2, 32)] {
        for offset in [0_usize, 2, 4, 7, 31] {
            let recorded = [
                ethernet(STATION, 0x0800, &counting(47)),
                ethernet(STATION, 0x0800, &counting(64)),
            ];
            let mut chip = started(&recorded, ON);
            write(&mut chip, RX_CFG, code << 30 | (offset as u32) << 8);
            read(&mut chip, INT_STS);
            read(&mut chip, INT_STS);
            assert_eq!(read(&mut chip, RX_FIFO_INF), 2 << 16 | (68 + 84));
            for (frame, left) in recorded.iter().zip([84, 0]) {
                let whole = (offset + frame.len()).next_multiple_of(boundary);
                let read_back: Vec<u8> = (0..whole / 4)
                    .flat_map(|_| read(&mut chip, RX_DATA).to_le_bytes())
                    .collect();
                assert_eq!(read_back[offset..offset + frame.len()], *frame);
                assert_eq!(read(&mut chip, RX_FIFO_INF) & 0xFFFF, left);
            }
            assert_eq!(read(&mut chip, INT_STS) & interrupt::RXE, 0);
        }
    }
}

#[test]
fn the_used_space_falls_with_each_word_of_the_frame() {
    let mut chip = started(&[ethernet(STATION, 0x0800, &counting(46))], ON);
    write(&mut chip, RX_CFG, 8 << 8);
    read(&mut chip, INT_STS);
    let used: Vec<u32> = (0..18)
        .map(|_| {
            read(&mut chip, RX_DATA);
            read(&mut chip, RX_FIFO_INF) & 0xFFFF
        })
        .collect();
    let expected: Vec<u32> = [64, 64]
        .into_iter()
        .chain((0..16).rev().map(|n| n * 4))
        .collect();
    assert_eq!(used, expected, "the two offset words take no space");
}

#[test]
fn the_dma_count_falls_with_each_word_and_raises_its_interrupt() {
    let mut chip = started(&[ethernet(STATION, 0x0800, &counting(46))], ON);
    write(&mut chip, RX_CFG, 3 << 16);
    read(&mut chip, INT_STS);
    for left in [2, 1] {
        read(&mut chip, RX_DATA);
        assert_eq!(read(&mut chip, RX_CFG), left << 16);
        assert_eq!(read(&mut chip, INT_STS) & interrupt::RXD, 0);
    }
    read(&mut chip, RX_DATA);
    assert_ne!(read(&mut chip, INT_STS) & interrupt::RXD, 0);
    write(&mut chip, INT_STS, interrupt::RXD);
    read(&mut chip, RX_DATA);
    assert_eq!(read(&mut chip, RX_CFG), 0, "zero stays zero");
    assert_eq!(read(&mut chip, INT_STS) & interrupt::RXD, 0);
}

#[test]
fn a_fast_forward_skips_one_frame_and_a_dump_all() {
    let recorded: Vec<Vec<u8>> = (0..3)
        .map(|n| ethernet(STATION, 0x0800, &[n; 60]))
        .collect();
    let mut chip = started(&recorded, ON);
    for _ in 0..3 {
        read(&mut chip, INT_STS);
    }
    read(&mut chip, RX_DATA);
    write(&mut chip, RX_DP_CTL, 1 << 31);
    assert_eq!(read(&mut chip, RX_DP_CTL), 0, "it is over");
    assert_eq!(
        read(&mut chip, RX_FIFO_INF),
        3 << 16 | 160,
        "the status words stay"
    );
    read(&mut chip, RX_STATUS);
    assert_eq!(take(&mut chip).1, recorded[1]);
    for _ in 0..17 {
        read(&mut chip, RX_DATA);
    }
    assert_eq!(chip.notes().broken_rules, 0);
    write(&mut chip, RX_DP_CTL, 1 << 31);
    assert_eq!(
        chip.notes().broken_rules,
        1,
        "three words were left, not four"
    );
    write_mac(&mut chip, 1, ON & !RXEN);
    write(&mut chip, RX_CFG, RX_DUMP);
    assert_eq!(read(&mut chip, RX_CFG), 0);
    assert_eq!(read(&mut chip, RX_FIFO_INF), 0);
    assert_eq!(chip.notes().broken_rules, 1);
    write_mac(&mut chip, 1, ON);
    write(&mut chip, RX_CFG, RX_DUMP);
    assert_eq!(chip.notes().broken_rules, 2, "the receiver was on");
}

#[test]
fn reading_an_empty_fifo_is_an_error_but_looking_is_not() {
    for (port, error) in [
        (RX_DATA, true),
        (RX_DATA + 0x1C, true),
        (RX_STATUS, true),
        (RX_STATUS_PEEK, false),
        (TX_STATUS, false),
        (TX_STATUS_PEEK, false),
    ] {
        let mut chip = started(&[], ON);
        assert_eq!(read(&mut chip, port), 0);
        assert_eq!(
            read(&mut chip, INT_STS),
            if error { interrupt::RXE } else { 0 }
        );
        write(&mut chip, INT_STS, interrupt::RXE);
        assert_eq!(read(&mut chip, INT_STS), 0, "the error does not come back");
    }
}

#[test]
fn a_write_before_the_first_read_does_nothing() {
    let mut chip = Lan9118::new(&[]);
    write(&mut chip, FIFO_INT, 0x1200_0000);
    assert_eq!(chip.notes().deaf_writes, 1);
    assert_eq!(read(&mut chip, FIFO_INT), 0x4800_0000);
    write(&mut chip, FIFO_INT, 0x1200_0000);
    assert_eq!(read(&mut chip, FIFO_INT), 0x1200_0000);
    write(&mut chip, HW_CFG, SRST);
    write(&mut chip, FIFO_INT, 0x1200_0000);
    assert_eq!(chip.notes().deaf_writes, 2, "a reset asks for a read again");
    assert_eq!(read(&mut chip, FIFO_INT), 0x4800_0000);
}

#[test]
fn a_soft_reset_restores_all_but_the_bits_marked_nasr() {
    let mut chip = started(&[ethernet(STATION, 0x0800, &counting(46))], ON);
    let written = [
        (IRQ_CFG, 0x0100_0111, 0x11),
        (INT_EN, 0x4000, 0),
        (FIFO_INT, 0x1234_0056, 0x4800_0000),
        (RX_CFG, 0x4005_0000, 0),
        (TX_CFG, TXSAO | TX_ON, 0),
        (PMT_CTRL, 0x34E, 0x44),
        (GPIO_CFG, 0x7777_0718, 0),
        (GPT_CFG, TIMER_EN | 0x1234, 0xFFFF),
        (WORD_SWAP, 0x1357_9BDF, 0x1357_9BDF),
        (MAC_CSR_DATA, 0x55, 0),
        (AFC_CFG, 0x0012_3450, 0),
        (E2P_DATA, 0x55, 0),
    ];
    for (register, value, _) in written {
        write(&mut chip, register, value);
        assert_eq!(
            read(&mut chip, register) & !1,
            value & !1,
            "{register:#x} holds"
        );
    }
    queue(&mut chip, 1, &counting(80));
    queue(&mut chip, 2, &counting(80));
    read(&mut chip, INT_STS);
    assert_eq!(try_phy(&mut chip, 4, 0x0DE1), Ok(()));
    write(&mut chip, HW_CFG, SRST | 7 << 16);
    assert_eq!(read(&mut chip, HW_CFG), 0x0005_0004);
    for (register, _, reset) in written {
        let ready = u32::from(register == PMT_CTRL);
        assert_eq!(
            read(&mut chip, register),
            reset | ready,
            "{register:#x} after the reset"
        );
    }
    assert_eq!(read(&mut chip, GPT_CNT), 0xFFFF);
    assert_eq!(read(&mut chip, INT_STS), 0);
    assert_eq!(read(&mut chip, TX_FIFO_INF), 4608);
    assert_eq!(read(&mut chip, RX_FIFO_INF), 0);
    for (index, reset) in [(1, 0x0004_0000), (2, 0xFFFF), (3, u32::MAX), (6, 0), (7, 0)] {
        assert_eq!(read_mac(&mut chip, index), reset, "MAC register {index}");
    }
    assert_eq!(
        read_phy(&mut chip, 4),
        0x0DE1,
        "Table 3-10: the PHY is not reset"
    );
}

#[test]
fn the_phy_shows_the_declared_scene_and_keeps_what_is_written() {
    let mut chip = started(&[], ON);
    for (index, value) in [
        (0, 0x3000),
        (1, 0x782D),
        (2, 0x0007),
        (3, 0xC0D1),
        (4, 0x01E1),
        (5, 0x01E1),
        (6, 0x0001),
        (17, 0x0002),
        (18, 0x00E1),
        (27, 0x000B),
        (29, 0),
        (30, 0),
        (31, 0x1058),
    ] {
        assert_eq!(read_phy(&mut chip, index), value, "PHY register {index}");
    }
    assert_eq!(chip.notes(), Notes::default());
    let changes = [
        (0, 0x2100, 0x2100, 0x0000, 0x3000),
        (4, 0x0DE1, 0x0DE1, 0x01E1, 0x01E1),
        (17, 0x2000, 0x2002, 0x0002, 0x0002),
        (18, 0x0001, 0x0001, 0x0001, 0x00E1),
        (27, 0x0400, 0x040B, 0x040B, 0x000B),
        (30, 0x00FF, 0x00FF, 0, 0),
        (31, 0x0020, 0x0038, 0x0044, 0x1058),
        (1, 0xFFFF, 0x780D, 0x780D, 0x782D),
    ];
    // A reset through Basic Control keeps the bits marked NASR; one through PMT_CTRL does not.
    for through_mii in [true, false] {
        for (index, value, held, ..) in changes {
            assert_eq!(try_phy(&mut chip, index, value), Ok(()));
            assert_eq!(read_phy(&mut chip, index), held, "PHY register {index}");
        }
        if through_mii {
            assert_eq!(try_phy(&mut chip, 0, 0x8000), Ok(()));
        } else {
            write(&mut chip, PMT_CTRL, 1 << 10);
        }
        for (index, _, _, kept, cleared) in changes {
            let expected = if through_mii { kept } else { cleared };
            assert_eq!(
                read_phy(&mut chip, index),
                expected,
                "PHY register {index}, reset"
            );
        }
    }
    assert_eq!(chip.notes(), Notes::default());
    assert_eq!(
        try_phy(&mut chip, 0, 0x3200),
        Ok(()),
        "a restarted negotiation"
    );
    assert_eq!(read_phy(&mut chip, 0), 0x3000);
    assert_eq!(read_phy(&mut chip, 1), 0x782D);
    assert_eq!(read_phy(&mut chip, 7), 0);
    assert_eq!(chip.notes().off_map, 1);
    write_mac(&mut chip, 7, 0x77);
    write_mac(&mut chip, 6, 2 << 11 | 4 << 6 | 1 << 1 | 1);
    assert_eq!(read_mac(&mut chip, 7), 0x77, "a write changes no data");
    assert_eq!(read_phy(&mut chip, 4), 0x01E1, "and reaches no PHY");
    write_mac(&mut chip, 6, 2 << 11 | 3 << 6 | 1);
    assert_eq!(read_mac(&mut chip, 7), 0, "no PHY answers at address 2");
    assert_eq!(chip.notes().off_map, 3);
}

/// `MAC_CR` for a loopback in the MAC, and the PHY's Basic Control for one in the PHY.
const LOOPS: [(u32, u32); 2] = [(ON | LOOPBK, 0x3000), (ON, 0x4100)];

#[test]
fn a_looped_frame_comes_back_and_none_reaches_the_wire() {
    let recorded = ethernet(STATION, 0x0800, &[7; 46]);
    let own = [&STATION[..], &STATION, &[0x88, 0xB5], &counting(50)].concat();
    for (control, basic) in LOOPS {
        let mut chip = started(std::slice::from_ref(&recorded), 0);
        try_phy(&mut chip, 0, basic).unwrap();
        assert_eq!(read_phy(&mut chip, 0), basic, "the bit holds");
        // As the datasheet asks: both directions are off while the mode changes.
        write_mac(&mut chip, 1, control & !(TXEN | RXEN));
        write_mac(&mut chip, 1, control);
        for (tag, asked) in [(1, TX_FIFO_INF), (2, RX_FIFO_INF), (3, INT_STS)] {
            queue(&mut chip, tag, &own);
            read(&mut chip, asked);
            assert_eq!(
                read(&mut chip, TX_STATUS),
                tag << 16,
                "{asked:#x} moves the packet"
            );
            let (status, bytes) = take(&mut chip);
            assert_eq!(status, 68 << 16 | 1 << 5, "{asked:#x}: an intact frame");
            assert_eq!(bytes, frame::sent(own.clone(), true, true));
        }
        queue(&mut chip, 4, &own);
        queue(&mut chip, 5, &own);
        read(&mut chip, INT_STS);
        assert_eq!(
            read(&mut chip, RX_FIFO_INF) >> 16,
            1,
            "one question, one packet"
        );
        assert_eq!(chip.unread_frames(), 1, "the recording waits");
        write(&mut chip, TX_CFG, STOP_TX);
        write_mac(&mut chip, 1, control & !(TXEN | RXEN));
        write_mac(&mut chip, 1, ON & !(TXEN | RXEN));
        try_phy(&mut chip, 0, 0x3000).unwrap();
        write(&mut chip, RX_CFG, RX_DUMP);
        write_mac(&mut chip, 1, ON);
        read(&mut chip, RX_FIFO_INF);
        assert_eq!(take(&mut chip).1, recorded, "and arrives afterwards");
        assert_eq!(
            chip.finish(),
            [] as [Vec<u8>; 0],
            "nothing left on the wire"
        );
        assert_eq!(chip.notes(), Notes::default(), "and no rule was broken");
    }
}

#[test]
fn a_looped_frame_meets_the_receiver_as_any_other() {
    let packet = [
        &[2, 0, 0, 0, 0, 1][..],
        &STATION,
        &[0x88, 0xB5],
        &counting(50),
    ]
    .concat();
    for (what, control, received) in [
        ("its address is another station's", 0, 0),
        ("every address is accepted", 1 << 18, 1),
        ("the MAC does not receive its own", 1 << 18 | RCVOWN, 0),
    ] {
        for (loopback, basic) in LOOPS {
            let mut chip = started(&[], 0);
            try_phy(&mut chip, 0, basic).unwrap();
            write_mac(&mut chip, 1, loopback | control);
            queue(&mut chip, 1, &packet);
            read(&mut chip, TX_FIFO_INF);
            assert_eq!(read(&mut chip, TX_STATUS), 1 << 16, "{what}: it was sent");
            assert_eq!(read(&mut chip, RX_FIFO_INF) >> 16, received, "{what}");
        }
    }
    let mut chip = started(&[], 0);
    write_mac(&mut chip, 1, FDPX | 1 << 18 | LOOPBK);
    write_mac(&mut chip, 1, FDPX | 1 << 18 | LOOPBK | TXEN);
    assert_eq!(
        chip.notes().broken_rules,
        0,
        "the order the datasheet asks for"
    );
    queue(&mut chip, 1, &packet);
    read(&mut chip, TX_FIFO_INF);
    write_mac(&mut chip, 1, FDPX | 1 << 18 | LOOPBK | TXEN | RXEN);
    assert_eq!(read(&mut chip, RX_FIFO_INF), 0, "the receiver was off");
    write_mac(&mut chip, 1, FDPX | 1 << 18 | TXEN | RXEN);
    assert_eq!(chip.notes().broken_rules, 1, "both directions were on");
    write_mac(&mut chip, 1, FDPX | 1 << 18);
    write_mac(&mut chip, 1, 1 << 18 | LOOPBK);
    assert_eq!(chip.notes().broken_rules, 2, "loopback is for full duplex");
}

#[test]
fn a_powered_down_phy_loses_the_link_and_its_clocks() {
    let recorded = ethernet(STATION, 0x0800, &[7; 46]);
    let mut chip = started(std::slice::from_ref(&recorded), ON);
    try_phy(&mut chip, 18, 0x0061).unwrap();
    try_phy(&mut chip, 30, 1 << 4).unwrap();
    write(&mut chip, INT_EN, interrupt::PHY);
    assert_eq!(read(&mut chip, INT_STS) & interrupt::PHY, 0);
    write(&mut chip, RX_CFG, 0);
    let received = read(&mut chip, RX_FIFO_INF) >> 16;
    assert_eq!(received, 1, "the recorded frame came before");
    chip.arriving.push_back(recorded.clone());
    try_phy(&mut chip, 0, 0x3800).unwrap();
    for (index, value) in [(0, 0x3800), (1, 0x7809), (17, 0), (31, 0x0048), (2, 7)] {
        assert_eq!(read_phy(&mut chip, index), value, "PHY register {index}");
    }
    assert_eq!(read(&mut chip, IRQ_CFG) >> 12 & 1, 1, "the link went down");
    write(&mut chip, INT_STS, interrupt::PHY);
    assert_ne!(read(&mut chip, INT_STS) & interrupt::PHY, 0, "read-only");
    try_phy(&mut chip, 30, 0x00EF).unwrap();
    assert_eq!(read(&mut chip, INT_STS) & interrupt::PHY, 0, "masked");
    try_phy(&mut chip, 30, 1 << 4).unwrap();
    assert_eq!(read_phy(&mut chip, 29), 1 << 4, "one event");
    try_phy(&mut chip, 0, 0x3800).unwrap();
    assert_eq!(read_phy(&mut chip, 29), 0, "read, and cleared");
    assert_eq!(read(&mut chip, INT_STS) & interrupt::PHY, 0);
    let packet = ethernet(STATION, 0x88B5, &counting(50));
    for control in [ON, ON | LOOPBK] {
        write_mac(&mut chip, 1, control);
        queue(&mut chip, 9, &packet[..packet.len() - 4]);
        for asked in [TX_FIFO_INF, RX_FIFO_INF, INT_STS, TX_STATUS] {
            read(&mut chip, asked);
        }
        assert_eq!(read(&mut chip, TX_FIFO_INF) >> 16, 0, "packets wait");
        assert_eq!(read(&mut chip, RX_FIFO_INF) >> 16, received);
    }
    write_mac(&mut chip, 1, ON);
    assert_eq!(chip.unread_frames(), 1, "and so does the recording");
    // Whatever else the write asks for, the PHY comes back as after a hardware reset.
    try_phy(&mut chip, 0, 0x0100).unwrap();
    for (index, value) in [(0, 0x3000), (1, 0x782D), (18, 0x00E1), (29, 0), (30, 0)] {
        assert_eq!(read_phy(&mut chip, index), value, "PHY register {index}");
    }
    read(&mut chip, INT_STS);
    assert_eq!(read(&mut chip, TX_STATUS), 9 << 16);
    assert_eq!(read(&mut chip, RX_FIFO_INF) >> 16, received + 1);
    assert_eq!(chip.finish().len(), 2);
}

#[test]
fn the_link_is_what_both_sides_offer_or_what_the_guest_forces() {
    let negotiates = 1 << 12 | 1 << 9;
    // Register 31, bits 4 to 2: 101 and 001 are 10BASE-T, 110 and 010 100BASE-TX, and the top
    // bit of the three full duplex. Bit 12 is Autodone; bits 5 and 2 of register 1 follow.
    for (offers, control, done, speed) in [
        (0x01E1, negotiates, true, 0b110),
        (0x00E1, negotiates, true, 0b010),
        (0x0061, negotiates, true, 0b101),
        (0x0021, negotiates, true, 0b001),
        (0x01E1, 0, false, 0b001),
        (0x01E1, 1 << 8, false, 0b101),
        (0x0021, 1 << 13, false, 0b010),
        (0x0021, 1 << 13 | 1 << 8, false, 0b110),
    ] {
        let mut chip = started(&[ethernet(STATION, 0x0800, &[7; 46])], ON);
        try_phy(&mut chip, 4, offers).unwrap();
        assert_eq!(read_phy(&mut chip, 31), 0x1058, "a write offers nothing");
        try_phy(&mut chip, 0, control).unwrap();
        let what = format!("{offers:#x}, {control:#x}");
        let shown = 1 << 6 | u32::from(done) << 12 | speed << 2;
        assert_eq!(read_phy(&mut chip, 31), shown, "{what}");
        let status = 0x7809 | u32::from(done) << 5 | 1 << 2;
        assert_eq!(read_phy(&mut chip, 1), status, "{what}");
        assert_eq!(read_phy(&mut chip, 0), control & !(1 << 9), "{what}");
        assert_eq!(read_phy(&mut chip, 29), 0, "the link is never lost");
        queue(&mut chip, 1, &counting(60));
        assert_eq!(read(&mut chip, INT_STS) & interrupt::PHY, 0);
        assert_eq!((chip.sent().len(), chip.unread_frames()), (1, 0), "{what}");
    }
    // Switched on again, it negotiates on what is advertised by then.
    let mut chip = started(&[], ON);
    try_phy(&mut chip, 0, 0).unwrap();
    try_phy(&mut chip, 4, 0x0061).unwrap();
    try_phy(&mut chip, 0, 1 << 12).unwrap();
    assert_eq!(read_phy(&mut chip, 31), 1 << 12 | 1 << 6 | 0b101 << 2);
    try_phy(&mut chip, 4, 0x01E1).unwrap();
    try_phy(&mut chip, 0, 1 << 12).unwrap();
    assert_eq!(read_phy(&mut chip, 31), 1 << 12 | 1 << 6 | 0b101 << 2);
}

#[test]
fn a_guest_that_offers_nothing_has_no_link() {
    let recorded = ethernet(STATION, 0x0800, &[7; 46]);
    let mut chip = started(std::slice::from_ref(&recorded), ON);
    try_phy(&mut chip, 4, 0x0C01).unwrap();
    try_phy(&mut chip, 0, 0x3200).unwrap();
    assert_eq!(read_phy(&mut chip, 1), 0x7809);
    assert_eq!(read_phy(&mut chip, 31), 1 << 6 | 0b010 << 2, "the default");
    assert_eq!(read_phy(&mut chip, 17), 1 << 1, "the line has energy");
    assert_eq!(read_phy(&mut chip, 29), 1 << 4, "the link went down");
    try_phy(&mut chip, 0, 0x3200).unwrap();
    assert_eq!(read_phy(&mut chip, 29), 0, "it was down already");
    // The clocks run: a packet leaves, is lost, and says that there was no carrier.
    queue(&mut chip, 3, &counting(60));
    read(&mut chip, INT_STS);
    assert_eq!(read(&mut chip, TX_STATUS), 3 << 16 | 1 << 15 | 1 << 10);
    assert_eq!((chip.sent().len(), chip.unread_frames()), (0, 1));
    assert_eq!(read(&mut chip, RX_FIFO_INF), 0, "and nothing arrives");
    // A loopback needs no link.
    write_mac(&mut chip, 1, ON | LOOPBK);
    queue(&mut chip, 4, &recorded[..60]);
    read(&mut chip, INT_STS);
    assert_eq!(read(&mut chip, TX_STATUS), 4 << 16);
    assert_eq!(take(&mut chip).1, recorded);
    write_mac(&mut chip, 1, ON);
    // With something to offer, the link is back and so is the recording.
    try_phy(&mut chip, 4, 0x0101).unwrap();
    try_phy(&mut chip, 0, 0x3200).unwrap();
    assert_eq!(read_phy(&mut chip, 1), 0x782D);
    read(&mut chip, INT_STS);
    assert_eq!(chip.unread_frames(), 0);
}

#[test]
fn special_modes_choose_what_a_phy_reset_leaves_and_where_it_answers() {
    // Table 5-9: register 0, register 4, and the speed that follows.
    for (mode, control, offers, speed) in [
        (0b000, 0x0000, 0x01E1, 0b001),
        (0b001, 0x0100, 0x01E1, 0b101),
        (0b010, 0x2000, 0x01E1, 0b010),
        (0b011, 0x2100, 0x01E1, 0b110),
        (0b100, 0x3000, 0x0081, 0b010),
        (0b101, 0x3000, 0x0081, 0b010),
        (0b110, 0x3000, 0x01E1, 0b110),
        (0b111, 0x3000, 0x01E1, 0b110),
    ] {
        let mut chip = started(&[], ON);
        try_phy(&mut chip, 18, mode << 5 | 1).unwrap();
        assert_eq!(read_phy(&mut chip, 0), 0x3000, "nothing before a reset");
        assert_eq!(read_phy(&mut chip, 31), 0x1058);
        try_phy(&mut chip, 0, 1 << 15).unwrap();
        assert_eq!(read_phy(&mut chip, 0), control, "mode {mode:03b}");
        assert_eq!(read_phy(&mut chip, 4), offers, "mode {mode:03b}");
        let done = control >> 12 & 1;
        let shown = done << 12 | 1 << 6 | speed << 2;
        assert_eq!(read_phy(&mut chip, 31), shown, "mode {mode:03b}");
        assert_eq!(read_phy(&mut chip, 18), mode << 5 | 1);
        // A hardware reset reads the straps again.
        write(&mut chip, PMT_CTRL, 1 << 10);
        assert_eq!(read_phy(&mut chip, 18), 0x00E1);
        assert_eq!(read_phy(&mut chip, 0), 0x3000);
    }
    let mut chip = started(&[], ON);
    try_phy(&mut chip, 18, 0x00E2).unwrap();
    assert_eq!(read_phy(&mut chip, 3), 0, "nothing answers at address 1");
    assert_eq!(chip.notes().off_map, 1);
    write_mac(&mut chip, 6, 2 << 11 | 3 << 6 | 1);
    assert_eq!(read_mac(&mut chip, 7), 0xC0D1, "the PHY is at address 2");
    assert_eq!(chip.notes().off_map, 1);
}

#[test]
fn a_soft_reset_without_the_phy_s_clocks_times_out() {
    let mut chip = started(&[], ON);
    try_phy(&mut chip, 0, 0x3800).unwrap();
    let sizes = read(&mut chip, HW_CFG);
    assert_eq!(sizes & SRST_TO, 0);
    write(&mut chip, HW_CFG, sizes | SRST);
    assert_eq!(chip.notes().broken_rules, 1);
    assert_eq!(read(&mut chip, HW_CFG), sizes | SRST_TO);
    assert_eq!(read_mac(&mut chip, 1), ON, "nothing was reset");
    try_phy(&mut chip, 0, 0x3000).unwrap();
    assert_eq!(read(&mut chip, HW_CFG), sizes | SRST_TO, "until another");
    write(&mut chip, HW_CFG, sizes | SRST);
    assert_eq!(read(&mut chip, HW_CFG), 5 << 16 | BUS_32);
    assert_eq!(read_mac(&mut chip, 1), 1 << 18);
    assert_eq!(chip.notes().broken_rules, 1);
}

#[test]
fn the_collision_test_stops_a_half_duplex_packet_and_no_other() {
    let packet = ethernet(STATION, 0x88B5, &counting(50));
    let packet = &packet[..packet.len() - 4];
    let half = ON & !FDPX;
    for (control, basic, status, sent, back) in [
        (half, 0x0080, 0x8100, 0, 0),
        (half, 0x4080, 0x8100, 0, 0),
        (half, 0x0000, 0, 1, 0),
        (ON, 0x0180, 0, 1, 0),
        (ON | LOOPBK, 0x0180, 0, 0, 1),
    ] {
        let mut chip = started(&[], 0);
        try_phy(&mut chip, 0, basic).unwrap();
        assert_eq!(read_phy(&mut chip, 0), basic);
        write_mac(&mut chip, 1, control & !(TXEN | RXEN));
        write_mac(&mut chip, 1, control);
        for tag in [3, 4] {
            queue(&mut chip, tag, packet);
            read(&mut chip, TX_FIFO_INF);
            let found = read(&mut chip, TX_STATUS);
            assert_eq!(found, tag << 16 | status, "{control:#x} {basic:#x}");
        }
        assert_eq!(read(&mut chip, INT_STS) & interrupt::TXE, 0);
        assert_eq!(read(&mut chip, RX_FIFO_INF) >> 16, 2 * back);
        assert_eq!(chip.sent().len(), 2 * sent, "{control:#x} {basic:#x}");
        assert_eq!(chip.notes(), Notes::default());
    }
}

/// A PAUSE frame for `time` slot times, written out by hand from §3.2.1 and IEEE 802.3.
fn pause_frame(source: [u8; 6], time: u16) -> Vec<u8> {
    let mut bytes = vec![0x01, 0x80, 0xC2, 0, 0, 1];
    bytes.extend(source);
    bytes.extend([0x88, 0x08, 0x00, 0x01, (time >> 8) as u8, time as u8]);
    bytes.resize(60, 0);
    frame::sent(bytes, false, true)
}

#[test]
fn a_full_receiver_asks_for_a_pause_and_then_for_more() {
    // Frames of 128 bytes; AFC_HI is 256 bytes and AFC_LO 192.
    let frames = vec![ethernet(STATION, 0x88B5, &counting(110)); 4];
    let mut chip = started(&frames, ON);
    write_mac(&mut chip, 8, 0x1234_0000);
    write(&mut chip, AFC_CFG, 4 << 16 | 3 << 8 | FCANY);
    assert_eq!(read(&mut chip, AFC_CFG), 4 << 16 | 3 << 8 | FCANY);
    let mut wanted = Vec::new();
    read(&mut chip, RX_FIFO_INF);
    assert_eq!(chip.sent(), wanted, "nothing at 128 bytes");
    read(&mut chip, RX_FIFO_INF);
    wanted.push(pause_frame(STATION, 0x1234));
    assert_eq!(chip.sent(), wanted, "one frame at 256");
    read(&mut chip, RX_FIFO_INF);
    assert_eq!(chip.sent(), wanted, "and no other at 384");
    assert_eq!(read_mac(&mut chip, 8), 0x1234_0000, "FCBSY is clear again");
    let take_words = |chip: &mut Lan9118, count: usize| {
        for _ in 0..count {
            read(chip, RX_DATA);
        }
    };
    read(&mut chip, RX_STATUS);
    take_words(&mut chip, 32);
    read(&mut chip, RX_STATUS);
    take_words(&mut chip, 16);
    assert_eq!(chip.sent(), wanted, "192 bytes are not below 192");
    take_words(&mut chip, 1);
    wanted.push(pause_frame(STATION, 0));
    assert_eq!(chip.sent(), wanted, "below AFC_LO the other may go on");
    take_words(&mut chip, 15);
    assert_eq!(chip.sent(), wanted, "and is told once");
    read(&mut chip, RX_FIFO_INF);
    assert_eq!(chip.sent().len(), 3, "256 bytes again");
    // Software asks by writing the register, and has to ask with a transmitter.
    write(&mut chip, AFC_CFG, 4 << 16 | 3 << 8 | FCANY);
    assert_eq!(chip.sent().len(), 4);
    assert_eq!(read(&mut chip, TX_FIFO_INF) >> 16, 0, "no status word");
    for control in [ON & !TXEN, ON & !FDPX] {
        write_mac(&mut chip, 1, control);
        write(&mut chip, AFC_CFG, 4 << 16 | 3 << 8 | FCANY);
        assert_eq!(chip.sent().len(), 4, "{control:#x}");
    }
    write(&mut chip, TX_CFG, STOP_TX);
    write_mac(&mut chip, 1, ON);
    assert_eq!(chip.sent().len(), 4, "TX_ON is the transmitter's too");
    write(&mut chip, TX_CFG, TX_ON);
    assert_eq!(chip.sent().len(), 5, "the level is still reached");
    write(&mut chip, AFC_CFG, 4 << 16 | 3 << 8 | 0xE);
    assert_eq!(chip.sent().len(), 5, "FCANY alone is for full duplex");
    assert_eq!(chip.notes(), Notes::default());
    for (flow, word) in [
        (0x1234_0000, 3 << 16 | 3 << 8 | FCANY),
        (0, 4 << 16 | 3 << 8 | FCANY),
    ] {
        let before = chip.notes().broken_rules;
        write_mac(&mut chip, 8, flow);
        write(&mut chip, AFC_CFG, word);
        assert_eq!(chip.notes().broken_rules, before + 1, "{flow:#x} {word:#x}");
    }
}

#[test]
fn a_pause_frame_holds_back_one_question_s_packet() {
    let other = [2, 0, 0, 0, 0, 9];
    let long = pause_frame(other, 0xFFFF);
    let broken = [&long[..63], &[!long[63]]].concat();
    let opcode = [&long[..15], &[2], &long[16..60]].concat();
    let opcode = frame::sent(opcode, false, true);
    let enabled = 0x0001_0000 | FCEN;
    for (what, frame, control, flow, held, taken) in [
        ("a pause", &long, ON, enabled, true, 0),
        (
            "FCPASS does not choose what is received",
            &long,
            ON,
            enabled | FCPASS,
            true,
            0,
        ),
        (
            "a pause of no time",
            &pause_frame(other, 0),
            ON,
            enabled,
            false,
            0,
        ),
        ("a broken frame", &broken, ON, enabled | FCPASS, false, 0),
        ("another opcode", &opcode, ON, enabled | FCPASS, false, 0),
        ("flow control is off", &long, ON, FCPASS, false, 0),
        ("half duplex", &long, ON & !FDPX, enabled | FCPASS, false, 0),
        (
            "every group is accepted",
            &long,
            ON | 1 << 19,
            enabled,
            true,
            1,
        ),
    ] {
        let mut chip = started(std::slice::from_ref(frame), control);
        write_mac(&mut chip, 8, flow);
        assert_eq!(read_mac(&mut chip, 8), flow);
        queue(&mut chip, 1, &counting(60));
        read(&mut chip, RX_FIFO_INF);
        assert_eq!(chip.unread_frames(), 0);
        assert_eq!(read(&mut chip, RX_FIFO_INF) >> 16, taken, "{what}");
        read(&mut chip, TX_FIFO_INF);
        assert_eq!(chip.sent().is_empty(), held, "{what}");
        read(&mut chip, TX_FIFO_INF);
        assert_eq!(chip.sent().len(), 1, "{what}: it lasts for one question");
    }
    // What it does choose is the status of a pause that the address filter would not take.
    const RXALL: u32 = 1 << 31;
    let passed = |frame: &Vec<u8>, control: u32, flow: u32| {
        let mut chip = started(std::slice::from_ref(frame), control);
        write_mac(&mut chip, 8, flow);
        read(&mut chip, INT_STS);
        read(&mut chip, RX_STATUS) & 1 << 30 == 0
    };
    assert!(!passed(&long, ON | RXALL, enabled));
    assert!(passed(&long, ON | RXALL, enabled | FCPASS));
    assert!(!passed(&long, ON | RXALL, FCPASS), "not decoded");
    assert!(!passed(&broken, ON | RXALL, enabled | FCPASS), "not valid");
    assert!(
        passed(&long, ON | RXALL | PRMS, enabled),
        "a mode comes first"
    );
    let mut chip = started(&[long.clone(), pause_frame(other, 0)], ON);
    write_mac(&mut chip, 8, enabled);
    queue(&mut chip, 1, &counting(60));
    read(&mut chip, RX_FIFO_INF);
    read(&mut chip, RX_FIFO_INF);
    read(&mut chip, TX_FIFO_INF);
    assert_eq!(chip.sent().len(), 1, "no time takes the pause back");
    let mut chip = started(&[long], ON);
    write_mac(&mut chip, 8, enabled);
    queue(&mut chip, 1, &counting(60));
    read(&mut chip, RX_FIFO_INF);
    assert_eq!(chip.finish().len(), 1, "time passes once the run is over");
}

#[test]
fn back_pressure_keeps_the_next_frame_out() {
    let half = ON & !FDPX;
    let group = [1, 0, 0x5E, 0, 0, 1];
    let every = 1 << 18;
    let first = ethernet(STATION, 0x88B5, &counting(110));
    for (what, to, control, flow, class, jammed) in [
        ("this station", STATION, half, FCEN, FCADD, true),
        ("a group", group, half, FCEN, FCMULT, true),
        ("everyone", [0xFF; 6], half, FCEN, FCBRD, true),
        ("another", [2, 0, 0, 0, 0, 9], half, FCEN, FCANY, true),
        ("not this station", group, half, FCEN, FCADD | FCBRD, false),
        ("not a group", [0xFF; 6], half, FCEN, FCADD | FCMULT, false),
        ("another's", [2, 0, 0, 0, 0, 9], half, FCEN, 0xE, false),
        ("it is not enabled", STATION, half, 0, FCANY, false),
        ("no transmitter", STATION, half & !TXEN, FCEN, FCANY, false),
        ("full duplex", STATION, ON, 1 << 16 | FCEN, FCANY, false),
    ] {
        let next = ethernet(to, 0x88B5, &counting(46));
        let mut chip = started(&[first.clone(), next], control | every);
        write_mac(&mut chip, 8, flow);
        write(&mut chip, AFC_CFG, 2 << 16 | 1 << 8 | class);
        read(&mut chip, RX_FIFO_INF);
        assert_eq!(chip.unread_frames(), 1, "{what}: 0 bytes are below 128");
        read(&mut chip, RX_FIFO_INF);
        assert_eq!(chip.unread_frames(), usize::from(jammed), "{what}");
        read(&mut chip, RX_STATUS);
        read(&mut chip, RX_DATA);
        read(&mut chip, RX_FIFO_INF);
        assert_eq!(chip.unread_frames(), 0, "{what}: it is sent again");
        assert_eq!(chip.notes(), Notes::default(), "{what}");
    }
    let mut chip = started(&[first.clone(), first], half);
    write_mac(&mut chip, 8, FCEN);
    write(&mut chip, AFC_CFG, 2 << 16 | 1 << 8 | FCANY);
    write(&mut chip, TX_CFG, STOP_TX);
    read(&mut chip, RX_FIFO_INF);
    read(&mut chip, RX_FIFO_INF);
    assert_eq!(chip.unread_frames(), 0, "no back pressure without TX_ON");
}

/// The eight words of `WUFF` for a filter 0 with `command` that compares the bytes of `mask` from
/// `offset` on with `crc`, and a filter 3 that wakes for an ARP request sent to everyone. The
/// check values were computed apart from the model.
fn filters(mask: u32, command: u32, offset: u32, crc: u32) -> [u32; 8] {
    const ARP: u32 = 0x614E;
    [
        mask,
        0,
        0,
        0b11,
        9 << 24 | command,
        12 << 24 | offset,
        crc,
        ARP << 16,
    ]
}

#[test]
fn a_sleeping_chip_answers_two_registers_and_wakes_on_one_write() {
    let frames = vec![ethernet(STATION, 0x0800, &counting(46)); 3];
    let mut chip = started(&frames, ON);
    queue(&mut chip, 5, &counting(60));
    write(&mut chip, PMT_CTRL, D1 | WOL_EN);
    let asleep = chip.clone();
    assert_eq!(read(&mut chip, HW_CFG), read(&mut asleep.clone(), HW_CFG));
    assert_ne!(read(&mut chip, HW_CFG), 0);
    for register in [TX_FIFO_INF, INT_STS, BYTE_TEST, RX_DATA, RX_STATUS, 0x60] {
        assert_eq!(read(&mut chip, register), 0, "{register:#x}");
    }
    for register in [INT_EN, PMT_CTRL, TX_DATA, MAC_CSR_CMD] {
        write(&mut chip, register, 1 << 31);
    }
    assert_eq!(chip.notes().broken_rules, 10);
    chip.notes = Notes::default();
    assert_eq!(chip, asleep, "none of that did anything");
    for left in [2, 1] {
        assert_eq!(read(&mut chip, PMT_CTRL), D1 | WOL_EN, "READY is clear");
        assert_eq!(chip.unread_frames(), left, "it looks at one frame a read");
    }
    assert_eq!(chip.finish(), [] as [Vec<u8>; 0], "nothing leaves");
    write(&mut chip, BYTE_TEST, 0x55);
    write(&mut chip, TX_CFG, 0);
    assert_eq!(chip.notes().deaf_writes, 1, "it has to be read first");
    assert_eq!(read(&mut chip, PMT_CTRL), WOL_EN | READY);
    assert_eq!(read(&mut chip, RX_FIFO_INF), 0, "it kept neither frame");
    assert_eq!(read(&mut chip, RX_FIFO_INF) >> 16, 1, "and receives again");
    read(&mut chip, TX_FIFO_INF);
    assert_eq!(read(&mut chip, TX_STATUS), 5 << 16);
    write(&mut chip, BYTE_TEST, 0);
    write(&mut chip, INT_EN, 1 << 13);
    assert_eq!(
        chip.notes().deaf_writes,
        1,
        "awake, the write means nothing"
    );
    write(&mut chip, PMT_CTRL, PM_MODE);
    assert_eq!(read(&mut chip, PMT_CTRL), READY, "11b is reserved");
    assert_eq!(
        (chip.notes().undefined_bits, chip.notes().broken_rules),
        (1, 0)
    );
}

#[test]
fn a_frame_that_passes_a_filter_wakes_the_chip() {
    let everyone = [0xFF; 6];
    let group = [1, 0, 0x5E, 0, 0, 1];
    let other = [2, 0, 0, 0, 0, 9];
    // Bytes 12 and 15 of a frame of type 0x0800 whose data counts from 0: 08 and 01.
    let spaced = filters(0b1001, 1, 12, 0xE30D);
    let mut late = spaced;
    late[5] += 40;
    let mut off = spaced;
    off[4] &= !1;
    let mut for_groups = spaced;
    for_groups[4] |= 8;
    let data = counting(46);
    let ip = |to| ethernet(to, 0x0800, &data);
    let mut broken = ip(STATION);
    broken[20] ^= 1;
    for (what, words, control, wucsr, frame, wakes) in [
        ("bytes 12 and 15", spaced, ON, 0, ip(STATION), true),
        (
            "another type",
            spaced,
            ON,
            0,
            ethernet(STATION, 0x0900, &data),
            false,
        ),
        (
            "a byte the mask skips",
            spaced,
            ON,
            0,
            {
                let mut data = data.clone();
                data[0] = 0xEE;
                ethernet(STATION, 0x0800, &data)
            },
            true,
        ),
        ("another station", spaced, ON, 0, ip(other), false),
        (
            "a group, for one address",
            spaced,
            ON | 1 << 19,
            0,
            ip(group),
            false,
        ),
        ("a group", for_groups, ON | 1 << 19, 0, ip(group), true),
        (
            "a group, whatever MAC_CR receives",
            for_groups,
            ON,
            0,
            ip(group),
            true,
        ),
        (
            "another station, received by PRMS",
            spaced,
            ON | PRMS,
            0,
            ip(other),
            false,
        ),
        (
            "another station, for GUE",
            off,
            ON | PRMS,
            GUE,
            ip(other),
            false,
        ),
        (
            "this station, kept out by INVFILT",
            spaced,
            ON | INVFILT,
            0,
            ip(STATION),
            true,
        ),
        (
            "this station, absent from the hash table",
            off,
            ON | HO,
            GUE,
            ip(STATION),
            true,
        ),
        ("the filter is off", off, ON, 0, ip(STATION), false),
        ("past the end", late, ON, 0, ip(STATION), false),
        ("a broken frame", spaced, ON, 0, broken, false),
        (
            "filter 3 with its own offset, whatever BCAST says",
            late,
            ON | 1 << 11,
            0,
            ethernet(everyone, 0x0806, &data),
            true,
        ),
        (
            "any frame for this station",
            off,
            ON,
            GUE,
            ip(STATION),
            true,
        ),
        (
            "GUE is not for groups",
            off,
            ON | 1 << 19,
            GUE,
            ip(group),
            false,
        ),
        (
            "the receiver is off",
            spaced,
            ON & !RXEN,
            0,
            ip(STATION),
            false,
        ),
    ] {
        for asleep in [false, true] {
            let mut chip = started(std::slice::from_ref(&frame), control);
            for word in words {
                write_mac(&mut chip, 11, word);
            }
            assert_eq!(read_mac(&mut chip, 11), 0, "WUFF is write-only");
            write_mac(&mut chip, 12, wucsr | (u32::from(!asleep) * WUEN));
            write(&mut chip, PMT_CTRL, u32::from(asleep) * D1);
            read(&mut chip, if asleep { PMT_CTRL } else { RX_FIFO_INF });
            let cause = read(&mut chip, PMT_CTRL) & (WOKEN_BY_FRAME | WOKEN_BY_ENERGY);
            assert_eq!(cause, u32::from(wakes) * WOKEN_BY_FRAME, "{what} {asleep}");
            if asleep {
                write(&mut chip, BYTE_TEST, 0);
                read(&mut chip, BYTE_TEST);
            }
            let found = read_mac(&mut chip, 12) & (WUFR | MPR);
            assert_eq!(found, u32::from(wakes) * WUFR, "{what} {asleep}");
            assert_eq!(
                read(&mut chip, RX_FIFO_INF),
                0,
                "{what}: nothing is received"
            );
            assert_eq!(chip.notes(), Notes::default(), "{what} {asleep}");
        }
    }
    // The words with bits that must be zero, and those without.
    let mut chip = started(&[], ON);
    for (word, undefined) in [
        (1 << 31, 1),
        (!0, 2),
        (!0, 3),
        (!0, 4),
        (0xF, 5),
        (!0, 5),
        (!0, 5),
        (!0, 5),
    ] {
        write_mac(&mut chip, 11, word);
        assert_eq!(chip.notes().undefined_bits, undefined);
    }
    for word in [!0 >> 1, 0, 0, 0, 0x0909_0909] {
        write_mac(&mut chip, 11, word);
    }
    assert_eq!(chip.notes().undefined_bits, 5);
    // The ninth word is the first again, and a soft reset starts over.
    let mut chip = started(&[ip(STATION)], ON);
    for word in [&[9; 8][..], &spaced[..5]].concat() {
        write_mac(&mut chip, 11, word);
    }
    let whole = spaced;
    write(&mut chip, HW_CFG, SRST);
    read(&mut chip, BYTE_TEST);
    for word in whole {
        write_mac(&mut chip, 11, word);
    }
    for (index, word) in [(2, 0x3020), (3, 0x105E_0002), (12, WUEN), (1, ON)] {
        write_mac(&mut chip, index, word);
    }
    read(&mut chip, RX_FIFO_INF);
    assert_eq!(read_mac(&mut chip, 12), WUFR | WUEN);
}

#[test]
fn a_magic_packet_wakes_the_chip() {
    let sync = [0xFF; 6];
    let magic = |repeats: usize| [&sync[..], &STATION.repeat(repeats)].concat();
    let whole = [&counting(9)[..], &magic(16)].concat();
    let cut = [&magic(9)[..], &[0], &STATION.repeat(7)].concat();
    let again = [&magic(9)[..], &magic(16)].concat();
    let bare = STATION.repeat(16);
    let group = [1, 0, 0x5E, 0, 0, 1];
    let other = [2, 0, 0, 0, 0, 9];
    for (what, to, data, wakes) in [
        ("for this station", STATION, &whole, true),
        ("for everyone", [0xFF; 6], &whole, true),
        ("for a group", group, &whole, true),
        ("for another station", other, &whole, false),
        ("fifteen times", STATION, &magic(15), false),
        ("with a break", STATION, &cut, false),
        ("begun again", STATION, &again, true),
        ("without the six ones", STATION, &bare, false),
    ] {
        for asleep in [false, true] {
            let frame = ethernet(to, 0x0842, data);
            let mut chip = started(&[frame], ON);
            write_mac(&mut chip, 12, u32::from(!asleep) * MPEN);
            write(&mut chip, PMT_CTRL, u32::from(asleep) * D1);
            read(&mut chip, if asleep { PMT_CTRL } else { INT_STS });
            assert_eq!(
                chip.registers.wucsr & (WUFR | MPR),
                u32::from(wakes) * MPR,
                "{what}"
            );
            let cause = chip.registers.pmt_ctrl & WOKEN_BY_FRAME != 0;
            assert_eq!(cause, wakes, "{what}, asleep: {asleep}");
            assert_eq!(chip.unread_frames(), 0);
        }
    }
    // The modes that choose what is received have no part in it (§3.5.1).
    for (mode, to, wakes) in [
        (PRMS, STATION, true),
        (PRMS, other, false),
        (INVFILT, STATION, true),
        (INVFILT, other, false),
        (HO, STATION, true),
        (1 << 11, [0xFF; 6], true),
    ] {
        let mut chip = started(&[ethernet(to, 0x0842, &whole)], ON | mode);
        write_mac(&mut chip, 12, MPEN);
        read(&mut chip, INT_STS);
        let found = read_mac(&mut chip, 12) & MPR != 0;
        assert_eq!(found, wakes, "MAC_CR bit {mode:#x}, to {to:x?}");
    }
    // Awake, each enable finds its own kind and no other.
    let frame = ethernet(STATION, 0x0842, &whole);
    for (enable, found) in [(WUEN, 0), (WUEN | GUE, WUFR), (WUEN | MPEN, MPR)] {
        let mut chip = started(std::slice::from_ref(&frame), ON);
        write_mac(&mut chip, 12, enable);
        read(&mut chip, INT_STS);
        assert_eq!(read_mac(&mut chip, 12), enable | found);
    }
}

#[test]
fn a_wake_up_event_interrupts_until_its_source_is_cleared() {
    let frame = ethernet(STATION, 0x0800, &counting(46));
    let mut chip = started(&[frame.clone(), frame], ON);
    let pme = |chip: &mut Lan9118| read(chip, INT_STS) & interrupt::PME != 0;
    write_mac(&mut chip, 12, WUEN | GUE);
    read(&mut chip, RX_FIFO_INF);
    assert_eq!(read(&mut chip, PMT_CTRL), WOKEN_BY_FRAME | READY);
    assert!(!pme(&mut chip), "WOL_EN is clear");
    write(&mut chip, PMT_CTRL, WOL_EN);
    assert!(pme(&mut chip));
    write(&mut chip, INT_STS, interrupt::PME);
    write(&mut chip, PMT_CTRL, WOL_EN | WOKEN_BY_FRAME);
    assert!(pme(&mut chip), "WUFR and WUEN are still set");
    assert_eq!(read(&mut chip, PMT_CTRL), WOL_EN | WOKEN_BY_FRAME | READY);
    write_mac(&mut chip, 12, WUEN | GUE);
    assert_eq!(
        read_mac(&mut chip, 12),
        WUFR | WUEN | GUE,
        "a zero clears nothing"
    );
    write_mac(&mut chip, 12, GUE);
    write(&mut chip, PMT_CTRL, WOL_EN | WOKEN_BY_FRAME);
    assert_eq!(
        read(&mut chip, PMT_CTRL),
        WOL_EN | READY,
        "WUFR alone is no source"
    );
    write_mac(&mut chip, 12, WUEN);
    write_mac(&mut chip, 12, WUFR);
    assert_eq!(read_mac(&mut chip, 12), 0);
    assert_eq!(read(&mut chip, PMT_CTRL), WOL_EN | WOKEN_BY_FRAME | READY);
    write(&mut chip, PMT_CTRL, WOL_EN | WOKEN_BY_FRAME);
    assert_eq!(read(&mut chip, PMT_CTRL), WOL_EN | READY);
    assert!(pme(&mut chip), "the status bit is sticky");
    write(&mut chip, INT_STS, interrupt::PME);
    assert!(!pme(&mut chip));
    assert_eq!(chip.notes(), Notes::default());
}

#[test]
fn energy_detection_finds_the_live_line_at_once() {
    // Mode Control bit 13 is EDPWRDOWN; Basic Control bit 11 switches the PHY off.
    for (mode, basic, found) in [
        (1 << 13, 0x3000, true),
        (0, 0x3000, false),
        (1 << 13, 0x3800, false),
    ] {
        let mut chip = started(&[ethernet(STATION, 0x0800, &counting(46))], ON);
        try_phy(&mut chip, 17, mode).unwrap();
        try_phy(&mut chip, 0, basic).unwrap();
        queue(&mut chip, 1, &counting(60));
        write(&mut chip, PMT_CTRL, D2 | ED_EN);
        assert_eq!(chip.notes().broken_rules, u64::from(!found));
        let cause = u32::from(found) * WOKEN_BY_ENERGY;
        for _ in 0..2 {
            assert_eq!(read(&mut chip, PMT_CTRL), D2 | ED_EN | cause);
        }
        assert_eq!((chip.unread_frames(), chip.sent().len()), (1, 0));
        write(&mut chip, BYTE_TEST, 0);
        assert_eq!(read(&mut chip, PMT_CTRL), ED_EN | cause | READY);
        assert_eq!(read(&mut chip, INT_STS) & interrupt::PME != 0, found);
        write(&mut chip, PMT_CTRL, WOKEN_BY_ENERGY);
        assert_eq!(
            read(&mut chip, PMT_CTRL),
            READY,
            "its source was an instant"
        );
    }
}

#[test]
fn only_an_aligned_32_bit_access_reaches_the_chip() {
    let mut chip = started(&[ethernet(STATION, 0x0800, &counting(46))], ON);
    let before = chip.clone();
    for (offset, width, failure) in [
        (INT_STS, AccessWidth::B, Failure::AccessFault),
        (INT_STS, AccessWidth::H, Failure::AccessFault),
        (INT_STS, AccessWidth::D, Failure::AccessFault),
        (INT_STS + 2, AccessWidth::W, Failure::Misaligned),
    ] {
        assert_eq!(chip.load(offset, width), Err(failure));
        assert_eq!(chip.store(offset, width, 0), Err(failure));
    }
    assert_eq!(chip, before);
}

#[test]
fn an_interrupt_bit_stays_while_its_level_holds() {
    let mut chip = started(&[], 0);
    write(&mut chip, FIFO_INT, 0x4700_0000);
    assert_eq!(
        read(&mut chip, INT_STS),
        interrupt::TDFA,
        "4608 is above 71 * 64"
    );
    write(&mut chip, INT_STS, interrupt::TDFA);
    assert_eq!(read(&mut chip, INT_STS), interrupt::TDFA, "and still is");
    write(&mut chip, FIFO_INT, 0x4800_0000);
    assert_eq!(
        read(&mut chip, INT_STS),
        interrupt::TDFA,
        "it waits to be cleared"
    );
    write(&mut chip, INT_STS, interrupt::TDFA);
    assert_eq!(read(&mut chip, INT_STS), 0, "4608 is not above 72 * 64");
}

#[test]
fn the_interrupt_line_is_status_and_enable() {
    let mut chip = started(&[], 0);
    write(&mut chip, INT_EN, interrupt::SW);
    assert_eq!(read(&mut chip, INT_STS), interrupt::SW);
    assert_eq!(read(&mut chip, IRQ_CFG), 1 << 12);
    write(&mut chip, INT_EN, interrupt::RXE);
    assert_eq!(
        read(&mut chip, INT_STS),
        interrupt::SW,
        "the status does not follow"
    );
    assert_eq!(read(&mut chip, IRQ_CFG), 0);
    write(&mut chip, INT_STS, interrupt::SW);
    assert_eq!(read(&mut chip, INT_STS), 0);
    // Software raises it by setting the enable, not by leaving it set.
    for (enables, raised) in [
        (interrupt::SW, interrupt::SW),
        (interrupt::SW | interrupt::RXE, 0),
        (0, 0),
        (interrupt::SW, interrupt::SW),
        (0, 0),
    ] {
        write(&mut chip, INT_EN, enables);
        assert_eq!(read(&mut chip, INT_STS), raised, "INT_EN {enables:#x}");
        write(&mut chip, INT_STS, interrupt::SW);
    }
    write(&mut chip, TX_DATA, 1 << 31 | FIRST | LAST | 4);
    write(&mut chip, TX_DATA, 4);
    assert_eq!(read(&mut chip, INT_STS), 0);
    write(&mut chip, TX_DATA, 0);
    assert_eq!(
        read(&mut chip, INT_STS),
        interrupt::TX_IOC,
        "the buffer is loaded"
    );
}

#[test]
fn a_low_pin_interrupts_where_its_enable_and_polarity_say() {
    let mut chip = started(&[], 0);
    write(&mut chip, GPIO_CFG, 1 << 28 | 1 << 25 | 0x0700 | 0b11111);
    assert_eq!(
        read(&mut chip, GPIO_CFG),
        1 << 28 | 1 << 25 | 0x0700 | 0b11000,
        "the pins read low"
    );
    write(&mut chip, INT_EN, 0b111);
    assert_eq!(
        read(&mut chip, INT_STS),
        0b100,
        "pin 0 drives an LED, pin 1 waits for high"
    );
}

#[test]
fn the_counters_are_frozen() {
    let mut chip = started(&[], ON);
    write(&mut chip, GPT_CFG, 0x1234);
    assert_eq!(read(&mut chip, GPT_CNT), 0xFFFF, "loaded only when enabled");
    write(&mut chip, GPT_CFG, TIMER_EN | 0x0001);
    for _ in 0..100 {
        assert_eq!(read(&mut chip, GPT_CNT), 1);
        assert_eq!(read(&mut chip, FREE_RUN), 0);
    }
    assert_eq!(read(&mut chip, INT_STS), 0);
    write(&mut chip, GPT_CFG, 0x5678);
    assert_eq!(
        read(&mut chip, GPT_CFG),
        0xFFFF,
        "switching it off presets both"
    );
    assert_eq!(read(&mut chip, GPT_CNT), 0xFFFF);
}

#[test]
fn no_eeprom_answers_and_no_command_times_out() {
    let mut chip = started(&[], ON);
    for command in 0..8 {
        write(&mut chip, E2P_DATA, 0x5A);
        write(&mut chip, E2P_CMD, BUSY | command << 28 | 0x04);
        assert_eq!(
            read(&mut chip, E2P_CMD),
            command << 28 | 0x04,
            "over, and in time"
        );
        let data = if command == 0 { 0xFF } else { 0x5A };
        assert_eq!(read(&mut chip, E2P_DATA), data);
    }
    assert_eq!(
        read_mac(&mut chip, 3),
        0x105E_0002,
        "a reload changes no address"
    );
}

#[test]
fn what_the_datasheet_reserves_is_noted() {
    let mut chip = started(&[], 0);
    let mut noted = 0;
    for (register, word) in [
        (IRQ_CFG, 1 << 1),
        (INT_EN, 1 << 30),
        (INT_STS, 1 << 11),
        (FIFO_INT, 1 << 8),
        (RX_CFG, 1),
        (RX_CFG, 3 << 30),
        (TX_CFG, 1 << 3),
        (HW_CFG, MBO | 1 << 16),
        (HW_CFG, MBO | 15 << 16),
        (HW_CFG, 1 << 21 | 5 << 16),
        (RX_DP_CTL, 1),
        (PMT_CTRL, 1 << 7),
        (GPIO_CFG, 1 << 31),
        (GPT_CFG, 1 << 16),
        (MAC_CSR_CMD, 1 << 8),
        (AFC_CFG, 1 << 24),
        (E2P_CMD, 1 << 10),
        (E2P_DATA, 1 << 8),
    ] {
        write(&mut chip, register, word);
        noted += 1;
        assert_eq!(
            chip.notes().undefined_bits,
            noted,
            "{register:#x} {word:#x}"
        );
    }
    for (index, word) in [
        (1, 1),
        (2, 1 << 16),
        (6, 4),
        (7, 1 << 16),
        (8, 8),
        (9, 1 << 16),
        (12, 1),
    ] {
        write_mac(&mut chip, index, word);
        noted += 1;
        assert_eq!(chip.notes().undefined_bits, noted, "MAC register {index}");
    }
    assert_eq!(
        read(&mut chip, HW_CFG),
        0x0005_0004,
        "a reserved size changes nothing"
    );
    assert_eq!(chip.notes().off_map, 0);
    for offset in [0x60, 0x94, 0xB8, 0xFC] {
        assert_eq!(read(&mut chip, offset), 0);
        write(&mut chip, offset, u32::MAX);
    }
    assert_eq!(chip.notes().off_map, 8);
    write_mac(&mut chip, 0, 1);
    assert_eq!(read_mac(&mut chip, 13), 0);
    assert_eq!(chip.notes().off_map, 10);
}

#[test]
fn read_only_registers_ignore_writes() {
    let mut chip = started(&[ethernet(STATION, 0x0800, &counting(46))], ON);
    read(&mut chip, INT_STS);
    let before = chip.clone();
    for register in [
        RX_DATA,
        RX_STATUS,
        RX_STATUS_PEEK,
        TX_STATUS,
        TX_STATUS_PEEK,
        ID_REV,
        BYTE_TEST,
        RX_FIFO_INF,
        TX_FIFO_INF,
        GPT_CNT,
        FREE_RUN,
        RX_DROP,
    ] {
        write(&mut chip, register, u32::MAX);
        assert_eq!(chip, before, "{register:#x}");
    }
}

#[test]
fn rules_the_datasheet_states_are_counted_when_broken() {
    let mut chip = Lan9118::new(&[]);
    read(&mut chip, BYTE_TEST);
    write_mac(&mut chip, 1, TXEN);
    write(&mut chip, TX_CFG, TX_ON);
    write(&mut chip, HW_CFG, 5 << 16);
    assert_eq!(chip.notes().broken_rules, 1, "the transmitter was on");
    queue(&mut chip, 1, &counting(80));
    assert_eq!(chip.finish().len(), 1);
    assert_eq!(chip.notes().broken_rules, 2, "and bit 20 was never set");
    write_mac(&mut chip, 8, 1);
    assert_eq!(chip.notes().broken_rules, 3, "FCBSY is written as zero");
    write(&mut chip, RX_CFG, 1 << 8);
    assert_eq!(chip.notes().broken_rules, 3);
    write_mac(&mut chip, 1, RXEN);
    write(&mut chip, RX_CFG, 5 << 8);
    assert_eq!(chip.notes().broken_rules, 3, "whole words may move");
    write(&mut chip, RX_CFG, 6 << 8);
    assert_eq!(
        chip.notes().broken_rules,
        4,
        "bytes may not, with the receiver on"
    );
}

/// A polled driver as the datasheet describes one: reset, identify, configure, wait for the
/// link, then answer every frame for this station with its own data, turned round.
#[test]
fn a_polled_driver_answers_every_frame_it_is_sent() {
    let recorded: Vec<Vec<u8>> = (0..40)
        .map(|n| {
            let to = if n % 3 == 2 {
                [0x02, 0, 0, 0, 0, 7]
            } else {
                STATION
            };
            ethernet(to, 0x88B5, &counting(46 + 31 * n))
        })
        .collect();
    let mut chip = Lan9118::new(&recorded);
    assert_eq!(read(&mut chip, BYTE_TEST), 0x8765_4321);
    write(&mut chip, HW_CFG, SRST);
    while read(&mut chip, HW_CFG) & SRST != 0 {}
    assert_eq!(read(&mut chip, ID_REV) >> 16, 0x0118);
    while read(&mut chip, E2P_CMD) & BUSY != 0 {}
    write(&mut chip, HW_CFG, MBO | 5 << 16);
    write(&mut chip, INT_STS, interrupt::ALL);
    let [a, b, c, d, e, f] = STATION;
    write_mac(&mut chip, 2, u32::from_le_bytes([e, f, 0, 0]));
    write_mac(&mut chip, 3, u32::from_le_bytes([a, b, c, d]));
    while read_phy(&mut chip, 1) & 1 << 2 == 0 {}
    write_mac(&mut chip, 1, ON);
    write(&mut chip, TX_CFG, TX_ON);
    let mut answered = 0;
    let mut idle = 0;
    while idle < 3 {
        if read(&mut chip, RX_FIFO_INF) >> 16 == 0 {
            idle += 1;
            continue;
        }
        idle = 0;
        let (status, mut frame) = take(&mut chip);
        assert_eq!(status & 1 << 15, 0);
        frame.truncate(frame.len() - 4);
        frame.copy_within(6..12, 0);
        frame[6..12].copy_from_slice(&STATION);
        let needed = frame.len().next_multiple_of(4) as u32 + 8;
        while read(&mut chip, TX_FIFO_INF) & 0xFFFF < needed {}
        queue(&mut chip, answered, &frame);
        answered += 1;
        while read(&mut chip, TX_FIFO_INF) >> 16 != 0 {
            assert_eq!(
                read(&mut chip, TX_STATUS) & 0x8FFF,
                0,
                "sent without an error"
            );
        }
    }
    let expected: Vec<_> = recorded.iter().filter(|f| f[..6] == STATION).collect();
    assert_eq!(answered as usize, expected.len());
    assert_eq!(chip.finish().len(), expected.len());
    for (answer, frame) in chip.sent().iter().zip(expected) {
        assert_eq!(answer[..6], frame[6..12]);
        assert_eq!(answer[6..12], STATION);
        assert_eq!(answer[12..answer.len() - 4], frame[12..frame.len() - 4]);
        assert!(frame::is_intact(answer));
    }
    assert_eq!(
        read(&mut chip, INT_STS) & (interrupt::TXE | interrupt::RXE),
        0
    );
    assert_eq!(read(&mut chip, RX_DROP), 0);
    assert_eq!(chip.notes(), Notes::default());
}

/// One chip on each bus, given the same transfers. The narrow one gets each in two halves.
struct Pair {
    wide: Lan9118,
    narrow: Narrow,
    /// The high half goes first in every other transfer.
    turn: bool,
}

impl Pair {
    fn new(frames: &[Vec<u8>]) -> Self {
        Self {
            wide: Lan9118::new(frames),
            narrow: Narrow::new(frames),
            turn: false,
        }
    }

    /// The two halves in this transfer's order: the address of each, and its place in the word.
    fn halves(&mut self) -> [(u64, u32); 2] {
        self.turn = !self.turn;
        let swapped = self.wide.registers.word_swap == u32::MAX;
        let low = (if swapped { 2 } else { 0 }, 0);
        let high = (if swapped { 0 } else { 2 }, 16);
        if self.turn {
            [low, high]
        } else {
            [high, low]
        }
    }

    fn read(&mut self, offset: u64) -> u32 {
        let mut value = 0;
        for (at, place) in self.halves() {
            let half = self.narrow.load(offset + at, AccessWidth::H).unwrap();
            value |= u32::from(u16::try_from(half).unwrap()) << place;
        }
        let whole = read(&mut self.wide, offset);
        let strap = if offset == HW_CFG { BUS_32 } else { 0 };
        assert_eq!(value, whole & !strap, "{offset:#x}");
        assert_eq!(
            self.narrow.chip(),
            &self.wide,
            "after a read of {offset:#x}"
        );
        value
    }

    fn write(&mut self, offset: u64, word: u32) {
        for (at, place) in self.halves() {
            // What lies above the 16 bits is not the store's.
            let data = u64::from(word >> place) | 0xABCD << 32;
            self.narrow
                .store(offset + at, AccessWidth::H, data)
                .unwrap();
        }
        write(&mut self.wide, offset, word);
        assert_eq!(
            self.narrow.chip(),
            &self.wide,
            "after a write to {offset:#x}"
        );
    }
}

#[test]
fn a_transfer_in_two_halves_is_the_whole_transfer() {
    let frames = [
        ethernet(STATION, 0x0800, &counting(75)),
        ethernet(EVERYONE, 0x0806, &counting(46)),
    ];
    for swap in [0, u32::MAX, 0xFFFF_0000] {
        let mut pair = Pair::new(&frames);
        assert_eq!(pair.read(BYTE_TEST), 0x8765_4321);
        pair.write(WORD_SWAP, swap);
        assert_eq!(pair.read(WORD_SWAP), swap);
        pair.write(HW_CFG, MBO | 5 << 16);
        pair.write(MAC_CSR_DATA, FDPX | 1 << 18 | TXEN | RXEN);
        pair.write(MAC_CSR_CMD, BUSY | 1);
        pair.write(RX_CFG, 2 << 8);
        pair.write(TX_CFG, TX_ON);
        for length in [60, 61] {
            pair.write(TX_DATA, FIRST | LAST | length);
            pair.write(TX_DATA, length << 16 | length);
            for word in 0..length.div_ceil(4) {
                pair.write(TX_DATA + 4 * u64::from(word % 8), 0x0101_0101 * word);
            }
        }
        // Every register, the ones that take something by being read among them.
        for _ in 0..40 {
            for offset in (0..0x100).step_by(4) {
                pair.read(offset);
            }
        }
        pair.write(PMT_CTRL, D1);
        for register in [PMT_CTRL, HW_CFG, BYTE_TEST] {
            pair.read(register);
        }
        pair.write(BYTE_TEST, 0);
        assert_eq!(pair.read(BYTE_TEST), 0x8765_4321);
        assert_eq!(pair.narrow.finish(), pair.wide.finish());
        assert_eq!(pair.wide.sent().len(), 2);
    }
}

#[test]
fn half_a_transfer_does_nothing() {
    let half = AccessWidth::H;
    let frame = ethernet(STATION, 0x0800, &counting(46));
    let mut chip = Narrow::new(&[]);
    chip.chip = started(&[frame], ON);
    read(&mut chip.chip, RX_FIFO_INF);
    let status = read(&mut chip.chip, RX_STATUS_PEEK);
    let before = chip.chip.clone();
    let unchanged = |chip: &Narrow, broken| {
        let mut wanted = before.clone();
        wanted.notes.broken_rules = broken;
        assert_eq!(chip.chip(), &wanted);
    };
    // The same half twice: the second answer is invalid, and the transfer starts over.
    assert_eq!(chip.load(RX_STATUS, half), Ok(u64::from(status & 0xFFFF)));
    assert_eq!(chip.load(RX_STATUS, half), Ok(0));
    unchanged(&chip, 1);
    // A transfer that another one breaks off, in each of the four ways.
    assert_eq!(chip.load(RX_STATUS + 2, half), Ok(u64::from(status >> 16)));
    assert_eq!(chip.load(BYTE_TEST, half), Ok(0x4321));
    unchanged(&chip, 2);
    assert_eq!(chip.store(BYTE_TEST + 2, half, 1), Ok(()));
    unchanged(&chip, 3);
    assert_eq!(chip.store(FIFO_INT, half, 2), Ok(()));
    unchanged(&chip, 4);
    assert_eq!(chip.load(FIFO_INT + 2, half), Ok(0x4800));
    unchanged(&chip, 5);
    assert_eq!(chip.load(FIFO_INT, half), Ok(0));
    unchanged(&chip, 5);
    // The same half written twice: the first one counts.
    for (offset, data) in [
        (FIFO_INT + 2, 0x1234),
        (FIFO_INT + 2, 0x5678),
        (FIFO_INT, 9),
    ] {
        assert_eq!(chip.store(offset, half, data), Ok(()));
    }
    assert_eq!(chip.chip.notes.broken_rules, 6);
    assert_eq!(read(&mut chip.chip, FIFO_INT), 0x1234_0009);
    // The accesses the bus does not have.
    let before = chip.clone();
    for (offset, width, failure) in [
        (BYTE_TEST, AccessWidth::B, Failure::AccessFault),
        (BYTE_TEST, AccessWidth::W, Failure::AccessFault),
        (BYTE_TEST, AccessWidth::D, Failure::AccessFault),
        (BYTE_TEST + 1, AccessWidth::H, Failure::Misaligned),
        (BYTE_TEST + 3, AccessWidth::H, Failure::Misaligned),
    ] {
        assert_eq!(chip.load(offset, width), Err(failure));
        assert_eq!(chip.store(offset, width, 0), Err(failure));
    }
    assert_eq!(chip, before);
}

/// §5.3.7: the offset is added to the beginning of a packet, so one that changes while a packet
/// is read counts from the next. The two low bits may not change then, and stay zero here.
#[test]
fn a_new_offset_counts_from_the_next_frame() {
    let frame = ethernet(STATION, 0x0800, &counting(46));
    let mut chip = started(&[frame.clone(), frame.clone()], ON);
    for _ in 0..2 {
        read(&mut chip, RX_FIFO_INF);
    }
    let word = |at: usize| u32::from_le_bytes([0, 1, 2, 3].map(|lane| frame[at + lane]));
    assert_eq!(read(&mut chip, RX_DATA), word(0));
    write(&mut chip, RX_CFG, 8 << 8);
    for at in (4..64).step_by(4) {
        assert_eq!(read(&mut chip, RX_DATA), word(at), "byte {at}");
    }
    let next = [0, 0, word(0), word(4)];
    assert_eq!([0; 4].map(|_| read(&mut chip, RX_DATA)), next);
}
