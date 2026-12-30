//! Programs on the board, and what is seen of them outside: at the light, at the terminal, and after the button.
use super::*;
use semulith_avr::asm::assemble;

/// The cycles from the power until the first instruction of the boot loader's section: the start of the chip with the slowest crystal, and
/// 65 ms by its own count (Table 9-4 has 16,384 cycles, 14 more and 65 ms).
const START: u64 = 16_384 + 14 + 1_024_000;

/// The bytes of a program. Behind it comes an end that no interrupt can move.
fn bytes(text: &str) -> Vec<u8> {
    let text = format!("{text}\nend: cli\nstay: rjmp stay\n");
    let program = assemble(0, &text).unwrap_or_else(|why| panic!("{why}\n{text}"));
    program.bytes
}

fn on(text: &str, rate: u64, typed: &[u8]) -> Uno {
    Uno::new(bytes(text), Vec::new(), rate, typed)
}

/// Until nothing can come any more: the steps.
fn ends(board: &mut Uno) -> u64 {
    for step in 1..40_000_000 {
        board.step();
        if board.rests() {
            return step;
        }
    }
    panic!("it goes on at {:#x}", board.chip().processor().pc());
}

fn microseconds(board: &Uno) -> u64 {
    board.time() / 1_000_000
}

/// The serial port at 9,600 bits a second.
const SERIAL: &str = "
        ldi r16, 103 $ sts 0xC4, r16
        ldi r16, 0x18 $ sts 0xC1, r16
        rjmp main
put:    lds r17, 0xC0 $ sbrs r17, 5 $ rjmp put
        sts 0xC6, r16 $ ret
get:    lds r17, 0xC0 $ sbrs r17, 7 $ rjmp get
        lds r16, 0xC6 $ ret
main:
";

#[test]
fn the_light_follows_pin_13() {
    let mut board = on(
        "       sbi 0x04, 5
                sbi 0x05, 5
                nop
                cbi 0x05, 5
                nop
                nop
                sbi 0x05, 5",
        9_600,
        b"",
    );
    ends(&mut board);
    let light = board.light();
    // It was on for the NOP and the CBI, which are three cycles of 62.5 ns.
    assert_eq!((light.is_on, light.times), (true, 2));
    let (now, lasted) = (board.time(), light.lasted);
    board.step();
    assert!(board.time() > now && board.light().lasted > lasted);
    let first = 3 * 62_500;
    assert!((first..first + 400_000).contains(&lasted), "{lasted}");
}

/// The amplifier takes hardly any current, so the chip's own resistor is enough.
#[test]
fn the_light_behind_a_weak_resistor() {
    let mut board = on("sbi 0x05, 5", 9_600, b"");
    ends(&mut board);
    assert!(board.light().is_on);
    // An input without the resistor is no level.
    let mut board = on("", 9_600, b"");
    ends(&mut board);
    let light = board.light();
    assert_eq!((light.is_on, light.times, light.lasted), (false, 0, 0));
}

/// A program begins at 0 behind the jump of the boot loader's section, and the time is that of the chip.
#[test]
fn from_the_power_to_the_program() {
    let mut board = on("sbi 0x04, 5\n sbi 0x05, 5", 9_600, b"");
    assert!(!board.has_boot_loader());
    let pc = |board: &Uno| board.chip().processor().pc();
    while !board.chip().is_out() {
        board.step();
    }
    let start = board.time();
    assert_eq!(pc(&board), 0x3F00);
    assert!(
        (START * 62_500..START * 62_500 + 200_000).contains(&start),
        "{start}"
    );
    // 16 MHz, and not nearly: every cycle since the power took 62.5 ns.
    assert_eq!(start % 62_500, 0, "{start}");
    board.step();
    // Three cycles for the JMP.
    assert_eq!((pc(&board), board.time() - start), (0, 3 * 62_500));
    ends(&mut board);
    // Two instructions of two cycles, and the light goes on in the last one.
    let since = board.time() - board.light().lasted;
    assert!(
        (start + 6 * 62_500..=start + 8 * 62_500).contains(&since),
        "{since} {start}"
    );
}

#[test]
fn a_boot_loader_of_the_owner() {
    let mut program = bytes("sbi 0x04, 5\n sbi 0x05, 5");
    program.resize(BOOT, 0xFF);
    // It ends in its own section.
    program.extend(bytes(""));
    let mut board = Uno::new(program, Vec::new(), 9_600, b"");
    assert!(board.has_boot_loader());
    ends(&mut board);
    assert_eq!(board.chip().processor().pc(), 0x3F01);
    assert_eq!(board.light().times, 0);
}

#[test]
fn it_talks_with_the_terminal() {
    let program = format!("{SERIAL} ldi r16, 'h' $ rcall put $ ldi r16, 'i' $ rcall put\n again: rcall get $ cpi r16, '.' $ breq last $ inc r16 $ rcall put $ rjmp again\n last:");
    let mut board = on(&program, 9_600, b"HAL.");
    ends(&mut board);
    assert_eq!(board.terminal().heard(), b"hiIBM");
    assert_eq!(
        (board.terminal().left(), board.terminal().broken().0),
        (0, 0)
    );
    // Ten bits a character. The last answer has left before the board is at rest.
    let took = microseconds(&board) - START / 16;
    assert!((5_000..12_000).contains(&took), "{took}");
    // What is typed later is read too.
    let program = format!("{SERIAL} rcall get $ rcall put $ rcall get $ rcall put");
    let mut board = on(&program, 9_600, b"a");
    while board.terminal().heard().is_empty() {
        board.step();
    }
    assert!(!board.rests());
    board.type_in(b"b");
    ends(&mut board);
    assert_eq!(board.terminal().heard(), b"ab");
}

/// The terminal has another rate than the program.
#[test]
fn a_terminal_with_the_wrong_rate() {
    let program =
        format!("{SERIAL} ldi r16, 0x55 $ rcall put $ ldi r16, 0 $ rcall put $ rcall put");
    let mut board = on(&program, 19_200, b"");
    ends(&mut board);
    let (broken, rate) = board.terminal().broken();
    assert!(broken > 0 && board.terminal().heard() != b"U\0\0");
    assert!((9_500..9_700).contains(&rate), "{rate}");
}

/// While nobody listens, nothing typed is lost, and if the program drives pin 0 itself, the resistor lets it.
#[test]
fn the_terminal_waits() {
    let mut board = on("", 9_600, b"xyz");
    ends(&mut board);
    assert_eq!(board.terminal().left(), 3);
    let mut board = on(
        "sbi 0x0A, 0\n nop\n nop\n in r20, 0x09\n sbi 0x0B, 0\n nop\n nop\n in r21, 0x09",
        9_600,
        b"",
    );
    ends(&mut board);
    let r = board.chip().processor().registers();
    assert_eq!((r[20] & 1, r[21] & 1), (0, 1));
}

/// The button stops the chip as long as it is down, and then the program begins again. The EEPROM keeps what it has.
#[test]
fn the_button() {
    let program = "
        ldi r18, 0 $ out 0x22, r18 $ out 0x21, r18 $ sbi 0x1F, 0 $ in r20, 0x20 $ inc r20 $ out 0x20, r20
        sbi 0x1F, 2 $ sbi 0x1F, 1
written: sbic 0x1F, 1 $ rjmp written
        sbi 0x04, 5 $ sbi 0x05, 5";
    let mut board = Uno::new(bytes(program), vec![6], 9_600, b"");
    ends(&mut board);
    assert_eq!(
        (board.chip().eeprom()[..2].to_vec(), board.light().times),
        (vec![7, 0xFF], 1)
    );
    board.press_button(true);
    for _ in 0..200_000 {
        board.step();
        assert!(!board.rests());
    }
    assert!(!board.light().is_on);
    let before = board.time();
    board.press_button(false);
    ends(&mut board);
    assert_eq!((board.chip().eeprom()[0], board.light().times), (8, 2));
    assert_eq!(board.chip().notes().resets, 1);
    // The crystal still runs, but the 65 ms are counted again.
    let took = (board.time() - before) / 1_000_000;
    assert!((65_000..75_000).contains(&took), "{took}");
}

/// A voltage at A0 by the board's supply as the reference, and none at A1.
#[test]
fn a_voltage_at_an_analog_pin() {
    let program = "
        ldi r16, 0x40 $ sts 0x7C, r16 $ ldi r16, 0xC7 $ sts 0x7A, r16
wait:   lds r16, 0x7A $ sbrc r16, 6 $ rjmp wait
        lds r24, 0x78 $ lds r25, 0x79";
    let mut board = on(program, 9_600, b"");
    board.give_volts(0, Some(1_650_000));
    ends(&mut board);
    let r = board.chip().processor().registers();
    // 1.65 V of 5 V, in 1,024 steps.
    assert_eq!(u16::from_le_bytes([r[24], r[25]]), 337);
    // The last of the steps begins at 5 V less a 1,024th, so that the supply has no millivolt too many.
    let mut board = on(program, 9_600, b"");
    board.give_volts(0, Some(4_995_118));
    ends(&mut board);
    let r = board.chip().processor().registers();
    assert_eq!(u16::from_le_bytes([r[24], r[25]]), 1_023);
}

/// The lock bits as a program reads them, and the instruction that stands for the boot loader.
#[test]
fn how_the_board_was_made() {
    let mut board = on(
        "ldi r30, 1 $ ldi r31, 0 $ ldi r16, 0x09 $ out 0x37, r16 $ lpm r24, Z",
        9_600,
        b"",
    );
    ends(&mut board);
    // The boot loader's section can be neither written nor read from outside, and all else is open (Tables 27-2 and 27-3).
    assert_eq!(board.chip().processor().registers()[24], 0b1100_1111);
    assert_eq!(
        assemble(0, "jmp 0").expect("one instruction").bytes,
        TO_THE_PROGRAM
    );
}

/// 32 KiB for the program and 1 KiB of EEPROM, and not a byte more.
#[test]
fn what_fits_into_the_memories() {
    let made = |program: usize, eeprom: usize| {
        std::panic::catch_unwind(|| Uno::new(vec![0; program], vec![0; eeprom], 9_600, b"")).is_ok()
    };
    assert!(made(32_768, 1_024));
    assert!(!made(32_769, 1_024));
    assert!(!made(32_768, 1_025));
    assert_eq!((PROGRAM, EEPROM, BOOT), (32_768, 1_024, 32_768 - 512));
}

/// An interrupt that may come keeps the board from its rest, and so does the watchdog.
#[test]
fn what_is_no_rest() {
    let mut board = on("sei\n here: rjmp here", 9_600, b"");
    for _ in 0..1_100_000 {
        board.step();
        assert!(!board.rests());
    }
    let mut board = on(
        "ldi r16, 0x18 $ ldi r17, 0x08 $ sts 0x60, r16 $ sts 0x60, r17",
        9_600,
        b"",
    );
    for _ in 0..1_100_000 {
        board.step();
        assert!(!board.rests());
    }
    // It bites, again and again.
    for _ in 0..3_000_000 {
        board.step();
    }
    assert!(board.chip().notes().resets >= 1);
    // Asleep for ever is a rest.
    let mut board = on(
        "ldi r16, 5 $ out 0x33, r16 $ cli $ sleep $ sbi 0x04, 5 $ sbi 0x05, 5",
        9_600,
        b"",
    );
    ends(&mut board);
    assert!(board.chip().asleep().is_some() && !board.light().is_on);
}
