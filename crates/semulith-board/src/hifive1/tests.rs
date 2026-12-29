//! What the board adds to its chip, against the board's schematic, its guide and the chip's data sheet.
use super::*;

const PRCI: u32 = 0x1000_8000;
const GPIO: u32 = 0x1001_2000;
const UART0: u32 = 0x1001_3000;
const UART1: u32 = 0x1002_3000;
/// Cycles of the crystal's clock that a bit takes at 115,200 bits a second, less one.
const DIVISOR: u32 = 138;

// ---- a few instructions ---------------------------------------------------------------------------------------------

const T0: u32 = 5;
const T1: u32 = 6;

/// `lui rd` and `addi rd, rd`: the 32 bits of `value`.
fn li(rd: u32, value: u32) -> [u32; 2] {
    let low = value & 0xFFF;
    let high = value.wrapping_add(0x800) & 0xFFFF_F000;
    [high | rd << 7 | 0x37, low << 20 | rd << 15 | rd << 7 | 0x13]
}

fn sw(rs2: u32, offset: u32, rs1: u32) -> u32 {
    (offset >> 5) << 25 | rs2 << 20 | rs1 << 15 | 2 << 12 | (offset & 0x1F) << 7 | 0x23
}

fn lw(rd: u32, offset: u32, rs1: u32) -> u32 {
    offset << 20 | rs1 << 15 | 2 << 12 | rd << 7 | 0x03
}

/// `jal x0`, by so many instructions.
fn jump(by: i32) -> u32 {
    let bits = (by * 4) as u32;
    let field = |from: u32, count: u32, to: u32| (bits >> from & ((1 << count) - 1)) << to;
    field(20, 1, 31) | field(1, 10, 21) | field(11, 1, 20) | field(12, 8, 12) | 0x6F
}

/// `blt rs1, x0`, by so many instructions.
fn if_negative(rs1: u32, by: i32) -> u32 {
    let bits = (by * 4) as u32;
    let field = |from: u32, count: u32, to: u32| (bits >> from & ((1 << count) - 1)) << to;
    field(12, 1, 31)
        | field(5, 6, 25)
        | field(1, 4, 8)
        | field(11, 1, 7)
        | rs1 << 15
        | 4 << 12
        | 0x63
}

/// A program that stores each value at its address, and then goes round.
fn stores(places: &[(u32, u32)]) -> Vec<u32> {
    let mut words = Vec::new();
    for (address, value) in places {
        words.extend(li(T0, *address));
        words.extend(li(T1, *value));
        words.push(sw(T1, 0, T0));
    }
    words
}

/// The chip runs from its crystal, through the PLL that is passed by, and the first port has its pins and its rate.
fn setup(divisor: u32) -> Vec<(u32, u32)> {
    vec![
        (PRCI + 0x08, 1 << 18 | 1 << 17 | 1 << 16),
        (UART0 + 0x18, divisor),
        (UART0 + 0x08, 1),
        (UART0 + 0x0C, 1),
        (GPIO + 0x38, 0b11 << 16),
    ]
}

fn says(port: u32, text: &[u8]) -> Vec<(u32, u32)> {
    text.iter().map(|byte| (port, (*byte).into())).collect()
}

fn board(input: &[u8], program: &[u32]) -> (Hifive1, ArchitecturalState) {
    let mut board = Hifive1::new(input);
    let mut words = program.to_vec();
    words.push(jump(0));
    let bytes: Vec<u8> = words.iter().flat_map(|word| word.to_le_bytes()).collect();
    board.load_image(PROGRAM, &bytes).unwrap();
    (board, ArchitecturalState::zeroed_at(0))
}

/// The steps until the chip runs, and until a program of a few instructions has done its work.
const WAKES: u64 = 258;
const SHORT: u64 = WAKES + 1_000;

// ---- from power to the program --------------------------------------------------------------------------------------------

#[test]
fn a_reset_leads_through_three_memories_to_the_program() {
    let (mut board, mut hart) = board(b"", &[]);
    let mut went = Vec::new();
    for _ in 0..WAKES + 40 {
        let before = hart.pc();
        assert_eq!(board.run(&mut hart, 1), Stop::Steps);
        if hart.pc() != before && !(2..=4).contains(&hart.pc().wrapping_sub(before)) {
            went.push(hart.pc());
        }
    }
    // The mask ROM (§5.1.1 of the manual), the two places in the memory that is written once (Table 5.1 of the data
    // sheet), the board's boot program, and the program.
    let way = [0x1004, 0x1_0000, 0x2_0000, 0x2_1FF4, BOOT_PROGRAM, PROGRAM];
    assert_eq!(went, way);
    assert_eq!(hart.pc(), PROGRAM);
}

#[test]
fn the_factory_has_written_what_the_data_sheet_says() {
    let otp = factory();
    let word = |at: usize| u32::from_le_bytes(otp[at..at + 4].try_into().unwrap());
    assert_eq!(otp.len(), 0x2000);
    assert_eq!(word(0), 0x7F50_106F);
    let last = [0x1FF0, 0x1FF4, 0x1FF8, 0x1FFC].map(word);
    assert_eq!(last, [1, 0x0000_000F, 0x2000_02B7, 0x0002_8067]);
    let used = [0, 0x1FEC, 0x1FF0, 0x1FF4, 0x1FF8, 0x1FFC];
    assert!((0..otp.len())
        .step_by(4)
        .all(|at| used.contains(&at) || word(at) == 0));
    // The trim value that is written there makes the ring oscillator what its name says.
    assert_eq!(
        ring(69_000_000, 1_000_000)[word(0x1FEC) as usize],
        72_000_000
    );
}

#[test]
fn the_clocks_after_a_reset() {
    // §6.3: "a nominal 13.8 MHz". And the board's 32.768 kHz oscillator, which a grounded pin selects.
    let (mut board, mut hart) = board(b"", &[]);
    board.run(&mut hart, WAKES);
    assert_eq!(board.chip().hfclk(), Some(13_800_000));
    let (fast, slow) = board.chip().cycles();
    board.run(&mut hart, 13_800_000 / 100);
    let passed = (
        board.chip().cycles().0 - fast,
        board.chip().cycles().1 - slow,
    );
    assert_eq!(passed, (138_000, 327), "a hundredth of a second");
}

#[test]
fn an_image_goes_where_the_board_has_memory() {
    let mut board = Hifive1::new(b"");
    let end = map::FLASH.base + flash::SIZE as u64;
    board.load_image(end - 2, &[7, 8]).unwrap();
    assert_eq!(board.flash().bytes()[flash::SIZE - 2..], [7, 8]);
    assert_eq!(board.load_image(end - 1, &[7, 8]), Err(NoMemory));
    // The chip's window goes on, and the board's memory does not.
    assert_eq!(board.load_image(end, &[7]), Err(NoMemory));
    board.load_image(0x8000_0010, &[1, 2, 3]).unwrap();
    let mut out = [0; 3];
    board.read_ram(0x8000_0010, &mut out).unwrap();
    assert_eq!(out, [1, 2, 3]);
    assert_eq!(board.load_image(0x2_0000, &[1]), Err(NoMemory));
}

// ---- the terminal ----------------------------------------------------------------------------------------------------------

#[test]
fn the_terminal_reads_what_the_first_port_sends() {
    let mut places = setup(DIVISOR);
    places.extend(says(UART0, b"Hi!"));
    let (mut board, mut hart) = board(b"", &stores(&places));
    board.run(&mut hart, SHORT);
    assert_eq!(board.chip().hfclk(), Some(16_000_000));
    assert_eq!(board.console(), b"", "a character takes 1,390 cycles");
    board.run(&mut hart, 4_000);
    assert_eq!(board.console(), b"Hi!");
    assert_eq!(board.misheard(), (0, 0));
}

#[test]
fn a_wrong_rate_is_misheard() {
    // The same divisor is twice the rate if a bit has half the cycles.
    let mut places = setup(68);
    places.extend(says(UART0, b"Hi!"));
    let (mut board, mut hart) = board(b"", &stores(&places));
    board.run(&mut hart, SHORT + 4_000);
    assert_eq!(board.console(), b"");
    assert_eq!(board.misheard(), (3, 16_000_000 / 69));
}

#[test]
fn a_rate_may_be_wrong_by_a_twentieth() {
    // The last of ten bits is sampled in its middle: 9.5 bits of the receiver lie between 9 and 10 of the sender.
    for (sent, taken, reads) in [
        (1000, 1000, true),
        (1000, 1052, true),
        (1000, 1053, false),
        (1000, 948, true),
        (1000, 947, false),
        (2000, 1000, false),
    ] {
        assert_eq!(is_read(sent, taken), reads, "{sent} {taken}");
    }
}

#[test]
fn the_second_port_goes_to_the_connectors() {
    let mut places = setup(DIVISOR);
    places.extend([
        (UART1 + 0x18, DIVISOR),
        (UART1 + 0x08, 1),
        (GPIO + 0x38, 0b111 << 16),
    ]);
    places.extend(says(UART1, b"no"));
    places.extend(says(UART0, b"yes"));
    let (mut board, mut hart) = board(b"", &stores(&places));
    board.run(&mut hart, SHORT + 6_000);
    assert_eq!(board.console(), b"yes");
    assert_eq!(board.misheard(), (0, 0));
}

/// Sends back what arrives, for ever.
fn echo(divisor: u32) -> Vec<u32> {
    let mut words = stores(&setup(divisor));
    words.extend(li(T0, UART0));
    words.extend([lw(T1, 4, T0), if_negative(T1, -1), sw(T1, 0, T0), jump(-3)]);
    words
}

#[test]
fn what_is_typed_arrives_at_the_rate_of_the_line() {
    let (mut board, mut hart) = board(b"abc", &echo(DIVISOR));
    board.run(&mut hart, WAKES + 1_300);
    assert_eq!(board.left_over(), (3, 0), "the first is still on the line");
    board.run(&mut hart, 200);
    assert_eq!(board.left_over(), (2, 0));
    board.run(&mut hart, 1_389);
    assert_eq!(board.left_over(), (1, 0));
    board.run(&mut hart, 4_000);
    assert_eq!(board.console(), b"abc");
    board.type_in(b"de");
    assert_eq!(board.left_over(), (2, 0));
    board.run(&mut hart, 6_000);
    assert_eq!(board.console(), b"abcde");
    assert_eq!(board.left_over(), (0, 0));
}

#[test]
fn a_port_at_a_wrong_rate_reads_nothing() {
    let (mut board, mut hart) = board(b"abc", &echo(68));
    board.run(&mut hart, 20_000);
    assert_eq!(board.left_over(), (0, 3));
    assert_eq!((board.console(), board.misheard()), (&b""[..], (0, 0)));
}

#[test]
fn a_character_on_the_line_keeps_its_place_at_a_new_frequency() {
    let mut around = Hifive1::new(b"x").outside;
    let half = |around: &mut Outside, hz: u64| {
        let cycles = 5 * hz / BAUD;
        (0..cycles).find_map(|_| around.speak(hz, hz / BAUD))
    };
    assert_eq!(half(&mut around, 16_000_000), None);
    assert_eq!(half(&mut around, 8_000_000), None);
    let left = (0..20).find_map(|n| around.speak(8_000_000, 69).map(|byte| (n, byte)));
    assert!(matches!(left, Some((_, b'x'))), "{left:?}");
}

// ---- the lights and the buttons ----------------------------------------------------------------------------------------------

#[test]
fn a_light_is_on_while_its_pin_is_low() {
    // Sheet 3: the lights hang between the supply and pins 19, 21 and 22.
    let pins = |numbers: &[u32]| numbers.iter().fold(0, |all, n| all | 1 << n);
    let (output_en, output_val) = (GPIO + 0x08, GPIO + 0x0C);
    let places = [
        (output_val, pins(&[19, 21, 22])),
        (output_en, pins(&[19, 21, 22])),
        (output_val, pins(&[21, 22])),
        (output_val, pins(&[19, 21, 22])),
        (output_val, pins(&[19, 21])),
        (output_val, pins(&[19, 21, 22])),
        (output_val, pins(&[21, 22])),
        (output_en, pins(&[21, 22])),
        (output_val, pins(&[19, 22])),
    ];
    let (mut board, mut hart) = board(b"", &stores(&places));
    board.run(&mut hart, SHORT);
    let lights = board.lights();
    assert_eq!(lights.map(|light| light.name), ["green", "blue", "red"]);
    assert_eq!(lights.map(|light| light.is_on), [false, true, false]);
    assert_eq!(lights.map(|light| light.times), [2, 1, 1]);
    // Each store is five instructions.
    assert_eq!((lights[0].steps, lights[2].steps), (10, 5));
    let before = lights[1].steps;
    board.run(&mut hart, 100);
    assert_eq!(board.lights()[1].steps, before + 100);
}

/// The program goes to the chip's instruction memory and there erases a part of the flash memory that it came from.
fn eraser(waits: bool) -> Vec<u32> {
    const SPI0: u32 = 0x1001_4000;
    const A0: u32 = 10;
    // The first interface under the program's control, with the answers kept.
    let mut words = stores(&[(SPI0 + 0x60, 0), (SPI0 + 0x40, 8 << 16)]);
    words.extend(li(T0, SPI0));
    let set = |words: &mut Vec<u32>, offset, value| {
        words.extend(li(T1, value));
        words.push(sw(T1, offset, T0));
    };
    let say = |words: &mut Vec<u32>, bytes: &[u32]| {
        set(words, 0x18, 2);
        for byte in bytes {
            set(words, 0x48, *byte);
            words.extend([lw(T1, 0x4C, T0), if_negative(T1, -1)]);
        }
        set(words, 0x18, 0);
    };
    say(&mut words, &[0x06]);
    say(&mut words, &[0x20, 0x3F, 0, 0]);
    if waits {
        // The status, until its lowest bit is 0: `slli t1, t1, 31` makes it the sign.
        let from = words.len();
        say(&mut words, &[0x05, 0]);
        words.truncate(words.len() - 3);
        words.push(T1 << 15 | 31 << 20 | 1 << 12 | T1 << 7 | 0x13);
        // The select pin has to rise in between.
        words.push(sw(0, 0x18, T0));
        words.push(if_negative(T1, from as i32 - words.len() as i32));
    }
    set(&mut words, 0x60, 1);
    for (place, to) in [(0x203E_FFFC, 0), (0x203F_0000, 4)] {
        words.extend(li(A0, place));
        words.push(lw(T1, 0, A0));
        words.extend(li(A0, 0x8000_0000 + to));
        words.push(sw(T1, 0, A0));
    }
    words.push(jump(0));
    words
}

#[test]
fn a_program_that_writes_the_flash_memory_has_to_wait() {
    // §7.1.1 of the memory's data sheet: until the write is over it answers nothing but its status.
    for (waits, seen) in [(true, [0x1234_5678, u32::MAX]), (false, [u32::MAX; 2])] {
        const ITIM: u32 = 0x0800_0000;
        let mut start = li(T0, ITIM).to_vec();
        start.push(T0 << 15 | 0x67);
        let (mut board, mut hart) = board(b"", &start);
        let bytes = |words: &[u32]| -> Vec<u8> {
            words.iter().flat_map(|word| word.to_le_bytes()).collect()
        };
        board
            .load_image(ITIM.into(), &bytes(&eraser(waits)))
            .unwrap();
        board
            .load_image(0x203E_FFFC, &bytes(&[0x1234_5678, 0x9ABC_DEF0]))
            .unwrap();
        // 45 milliseconds at 13.8 MHz are 621,000 cycles.
        board.run(&mut hart, 620_000);
        let mut out = [0; 8];
        board.read_ram(0x8000_0000, &mut out).unwrap();
        let words = [&out[..4], &out[4..]].map(|word| u32::from_le_bytes(word.try_into().unwrap()));
        assert_eq!(words == seen, !waits, "{words:x?}");
        board.run(&mut hart, 10_000);
        board.read_ram(0x8000_0000, &mut out).unwrap();
        let words = [&out[..4], &out[4..]].map(|word| u32::from_le_bytes(word.try_into().unwrap()));
        assert_eq!(words, seen, "{waits}");
        assert_eq!(board.flash().notes().too_early > 0, !waits);
        // The other sector keeps what it has.
        let there = &board.flash().bytes()[0x3E_FFFC..0x3F_0004];
        assert_eq!(there, [0x78, 0x56, 0x34, 0x12, 0xFF, 0xFF, 0xFF, 0xFF]);
    }
}

#[test]
fn the_reset_button_starts_the_program_again() {
    let mut places = setup(DIVISOR);
    places.extend(says(UART0, b"A"));
    let (mut board, mut hart) = board(b"", &stores(&places));
    board.run(&mut hart, 4_000);
    assert_eq!(board.console(), b"A");
    board.press_reset();
    board.run(&mut hart, 4_000);
    assert_eq!(board.console(), b"AA");
}

#[test]
fn the_wake_button_ends_a_sleep() {
    const AON: u32 = 0x1000_0000;
    const KEY: u32 = 0x0051_F15E;
    let mut places = setup(DIVISOR);
    places.extend(says(UART0, b"Z"));
    let mut words = stores(&places);
    // Wait until the character has left, and sleep: only the pin wakes the chip.
    words.extend(li(T1, 0));
    words.extend(vec![0x0000_0013; 1_600]);
    words.extend(stores(&[
        (AON + 0x14C, KEY),
        (AON + 0x140, 0b0100),
        (AON + 0x14C, KEY),
        (AON + 0x148, 0),
    ]));
    let (mut board, mut hart) = board(b"", &words);
    board.run(&mut hart, 20_000);
    assert_eq!(board.console(), b"Z");
    assert!(!board.chip().runs());
    board.press_wake(true);
    board.run(&mut hart, 10);
    board.press_wake(false);
    board.run(&mut hart, 20_000);
    assert_eq!(board.console(), b"ZZ");
    assert!(!board.chip().runs());
}

#[test]
fn the_line_from_the_terminal_rests_high() {
    let places = [(GPIO + 0x04, 0b111 << 15)];
    let (mut board, mut hart) = board(b"", &stores(&places));
    board.run(&mut hart, SHORT);
    assert_eq!(board.chip().gpio().value(), 1 << 16);
}
