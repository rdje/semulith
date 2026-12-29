//! `semulith board run --board=hifive1b-lab-v0` from the outside (`MCU-FE310.5`): 32-bit programs for SiFive's HiFive1
//! Rev B, written word by word as the manuals of the processor and of the chip have them.
use super::{scratch, semulith};
use std::path::PathBuf;

const PROGRAM: u32 = 0x2001_0000;
const BOOT_PROGRAM: u32 = 0x2000_0000;
const AON: u32 = 0x1000_0000;
const PRCI: u32 = 0x1000_8000;
const GPIO: u32 = 0x1001_2000;
const UART0: u32 = 0x1001_3000;
/// 16 MHz by 139 are 115,108 bits a second.
const DIVISOR: u32 = 138;
/// `jal x0, 0`.
const STAY: u32 = 0x0000_006F;
const WFI: u32 = 0x1050_0073;
const T0: u32 = 5;
const T1: u32 = 6;

/// `lui rd` and `addi rd, rd`: the 32 bits of `value`.
fn li(rd: u32, value: u32) -> [u32; 2] {
    let high = value.wrapping_add(0x800) & 0xFFFF_F000;
    [
        high | rd << 7 | 0x37,
        (value & 0xFFF) << 20 | rd << 15 | rd << 7 | 0x13,
    ]
}

/// A program that stores each value at its address, five instructions for each.
fn stores(places: &[(u32, u32)]) -> Vec<u32> {
    let store = T1 << 20 | T0 << 15 | 2 << 12 | 0x23;
    let one =
        |(address, value): &(u32, u32)| [&li(T0, *address)[..], &li(T1, *value), &[store]].concat();
    places.iter().flat_map(one).collect()
}

/// The chip runs from its crystal, and the first serial port has its pins and `divisor`.
fn port(divisor: u32) -> Vec<(u32, u32)> {
    vec![
        (PRCI + 0x08, 0b111 << 16),
        (UART0 + 0x18, divisor),
        (UART0 + 0x08, 1),
        (UART0 + 0x0C, 1),
        (GPIO + 0x38, 0b11 << 16),
    ]
}

fn says(divisor: u32, text: &str) -> Vec<u32> {
    let mut places = port(divisor);
    places.extend(text.bytes().map(|byte| (UART0, byte.into())));
    stores(&places)
}

/// A 32-bit program file with these parts, each at its address.
fn file(name: &str, entry: u32, parts: &[(u32, &[u32])]) -> PathBuf {
    let mut out = b"\x7fELF\x01\x01\x01".to_vec();
    out.resize(16, 0);
    let mut at = 52 + 32 * parts.len() as u32;
    out.extend([2, 0, 243, 0, 1, 0, 0, 0]);
    for word in [entry, 52, 0, 0] {
        out.extend(word.to_le_bytes());
    }
    for half in [52, 32, parts.len() as u16, 0, 0, 0] {
        out.extend(half.to_le_bytes());
    }
    for (address, words) in parts {
        let size = 4 * words.len() as u32;
        for word in [1, at, *address, *address, size, size, 7, 4] {
            out.extend(word.to_le_bytes());
        }
        at += size;
    }
    let words = parts.iter().flat_map(|(_, words)| *words);
    out.extend(words.flat_map(|word| word.to_le_bytes()));
    let path = scratch(name);
    std::fs::write(&path, out).unwrap();
    path
}

fn run(program: &std::path::Path, how: &[&str]) -> (i32, String, String) {
    let mut args = vec!["board", "run", program.to_str().unwrap()];
    // So many steps are enough for all but the ones that say how many they need.
    args.extend(["--board", "hifive1b-lab-v0", "--steps=100000"]);
    args.extend(how);
    semulith(&args)
}

/// A program of `code`, and then of `last`, where the board starts it.
fn run_of(name: &str, mut code: Vec<u32>, last: &[u32], how: &[&str]) -> (i32, String, String) {
    code.extend(last);
    run(&file(name, PROGRAM, &[(PROGRAM, &code)]), how)
}

#[test]
fn a_program_says_something_and_ends() {
    for (name, last) in [("hifive1-stays", STAY), ("hifive1-waits", WFI)] {
        let (code, out, err) = run_of(name, says(DIVISOR, "Hi!\n"), &[last], &[]);
        assert_eq!((code, out.as_str()), (0, "Hi!\n"), "{err}");
        // 258 cycles of the slow clock, the way to the program, its 46 instructions, and four characters.
        let steps: u64 = err
            .split_once("ended after ")
            .unwrap()
            .1
            .split(' ')
            .next()
            .unwrap()
            .parse()
            .unwrap();
        assert!((5_800..6_200).contains(&steps), "{err}");
        assert!(err.contains("now at 16000000 Hz"), "{err}");
        for word in ["light", "characters", "started"] {
            assert!(!err.contains(word), "{err}");
        }
        // Every step but those before the core runs is a cycle of its clock.
        let cycles = format!("; {} cycles of the core's clock", steps - 258);
        assert!(err.contains(&cycles), "{err}");
        // So many steps are enough for it, and one less is not.
        let program = scratch(name);
        let (code, _, err) = run(&program, &[&format!("--steps={steps}")]);
        assert_eq!(code, 0, "{err}");
        let (code, _, err) = run(&program, &[&format!("--steps={}", steps - 1)]);
        assert_eq!(code, 3, "{err}");
    }
}

#[test]
fn a_program_that_listens_to_an_interrupt_has_not_ended() {
    // csrrw x0, mie, t1; and csrrsi x0, mstatus, 8.
    let listens = |bit: u32| {
        [
            &li(T1, 1 << bit)[..],
            &[0x304 << 20 | T1 << 15 | 1 << 12 | 0x73],
        ]
        .concat()
    };
    // Any device may ask through the interrupt controller.
    let code = listens(11);
    for (last, mstatus) in [(WFI, 0x0000_0013), (STAY, 0x3004_6073)] {
        let (exit, _, err) = run_of(
            "hifive1-listens",
            code.clone(),
            &[mstatus, last],
            &["--steps=20000"],
        );
        assert_eq!(exit, 3);
        assert!(err.contains("still running after 20000 steps"), "{err}");
    }
    // The same program, and interrupts are off. And nobody but the program asks for a software interrupt.
    for (code, last) in [
        (code, &[STAY][..]),
        (listens(3), &[WFI]),
        (listens(3), &[0x3004_6073, STAY]),
    ] {
        let (exit, _, err) = run_of("hifive1-listens", code, last, &["--steps=20000"]);
        assert_eq!(exit, 0, "{err}");
    }
}

#[test]
fn a_program_without_a_handler_crashes() {
    let (code, _, err) = run_of("hifive1-crashes", Vec::new(), &[0], &[]);
    assert_eq!(code, 1);
    let why = "illegal instruction at 0x20010000, value 0x0, and no handler runs at 0x0";
    assert!(err.contains(why), "{err}");
}

/// Four instructions that take 10,000 steps. After that the power unit has ended its program, and cannot be what keeps a
/// board from resting.
fn a_while() -> Vec<u32> {
    // addi t1, t1, -1; bne t1, x0, -4
    [&li(T1, 5_000)[..], &[0xFFF3_0313, 0xFE03_1EE3]].concat()
}

#[test]
fn a_trap_with_a_handler_is_no_crash() {
    // csrrw x0, mtvec, t1; ecall; and the handler, which is the rest: a jump to itself.
    let mut code = a_while();
    code.extend(li(T1, PROGRAM + 32));
    code.extend([0x305 << 20 | T1 << 15 | 1 << 12 | 0x73, 0x0000_0073]);
    let (code, _, err) = run_of("hifive1-handles", code, &[STAY], &[]);
    assert_eq!(code, 0, "{err}");
    assert!(err.contains(&format!("pc = {:#x}", PROGRAM + 32)), "{err}");
}

#[test]
fn a_jump_that_leads_to_itself_once_is_no_end() {
    // jalr t0, 0(t0) at the address in t0 comes back once, and then goes to the next one: addi x10, x0, 7.
    let mut code = a_while();
    code.extend(li(T0, PROGRAM + 24));
    code.extend([T0 << 15 | T0 << 7 | 0x67, 0x0070_0513]);
    let (code, _, err) = run_of("hifive1-once", code, &[STAY], &[]);
    assert_eq!(code, 0);
    assert!(err.contains("x10 = 0x7"), "{err}");
}

#[test]
fn a_chip_that_only_a_button_wakes_has_ended() {
    let key = 0x0051_F15E;
    let mut places = vec![
        (AON + 0x14C, key),
        (AON + 0x140, 0b0100),
        (AON + 0x14C, key),
        (AON + 0x148, 0),
    ];
    let (code, _, err) = run_of("hifive1-sleeps", stores(&places), &[STAY], &[]);
    assert_eq!(code, 0, "{err}");
    assert!(
        err.contains("the chip sleeps, and only a button wakes it"),
        "{err}"
    );
    // The real-time counter wakes it as well: it runs, and rings at 1,000.
    places[1].1 = 0b0110;
    places.splice(0..0, [(AON + 0x60, 1_000), (AON + 0x40, 1 << 12)]);
    let (code, _, err) = run_of(
        "hifive1-sleeps",
        stores(&places),
        &[STAY],
        &["--steps=20000"],
    );
    assert_eq!(code, 3, "{err}");
    assert!(
        err.contains("the chip started ") && err.contains("still running"),
        "{err}"
    );
    // It would ring after six seconds. The run ends in its sleep, whose steps are cycles of the slow clock: some 97,050.
    places[0].1 = 200_000;
    let (_, _, err) = run_of("hifive1-sleeps", stores(&places), &[STAY], &[]);
    assert!(err.contains("the board was on for 2.96"), "{err}");
}

#[test]
fn a_watchdog_starts_the_board_again() {
    let key = 0x0051_F15E;
    let places = [
        (AON + 0x1C, key),
        (AON + 0x20, 40),
        (AON + 0x1C, key),
        (AON + 0x18, 0x0D09_F00D),
        (AON + 0x1C, key),
        (AON, 1 << 12 | 1 << 8),
    ];
    let (code, _, err) = run_of("hifive1-bites", stores(&places), &[STAY], &[]);
    assert_eq!(code, 3);
    // 40 slow cycles are 16,850 of the core's at 13.8 MHz.
    assert!(err.contains("the chip started 6 times"), "{err}");
}

#[test]
fn a_program_may_take_the_place_of_the_boot_program() {
    let mut code = says(DIVISOR, "first\n");
    code.push(STAY);
    let program = file("hifive1-first", BOOT_PROGRAM, &[(BOOT_PROGRAM, &code)]);
    let (code, out, err) = run(&program, &[]);
    assert_eq!((code, out.as_str()), (0, "first\n"), "{err}");
}

#[test]
fn a_file_that_the_board_would_not_start_is_refused() {
    let one: &[u32] = &[STAY];
    let end = BOOT_PROGRAM + (4 << 20);
    for (entry, parts, why) in [
        (
            PROGRAM + 4,
            vec![(PROGRAM, &[STAY, STAY][..])],
            "it starts at 0x20010004, and the board starts what is at 0x20010000",
        ),
        (
            PROGRAM + 4,
            vec![(PROGRAM + 4, one)],
            "it starts at 0x20010004",
        ),
        (
            PROGRAM,
            vec![(PROGRAM, one), (0x8000_0000, one)],
            "4 bytes at 0x80000000 lie outside the flash memory, 0x20000000 to 0x20400000",
        ),
        (
            PROGRAM,
            vec![(PROGRAM, one), (0x0800_0000, one)],
            "4 bytes at 0x8000000 lie outside",
        ),
        (end, vec![(end, one)], "4 bytes at 0x20400000 lie outside"),
        (
            PROGRAM,
            vec![(PROGRAM, one), (end - 4, &[STAY, STAY])],
            "8 bytes at 0x203ffffc lie outside",
        ),
        (
            PROGRAM,
            vec![(PROGRAM, one), (BOOT_PROGRAM + 0x100, one)],
            "it loads something at 0x20000100, where the board's boot program is",
        ),
        (
            PROGRAM,
            vec![(PROGRAM + 4, one)],
            "it starts at 0x20010000, where it loads nothing",
        ),
        (PROGRAM, vec![], "no PT_LOAD segment"),
    ] {
        let (code, out, err) = run(&file("hifive1-refused", entry, &parts), &[]);
        assert_eq!((code, out.as_str()), (2, ""), "{err}");
        assert!(err.contains(why), "{err}");
    }
    let wide = super::elf("hifive1-wide", PROGRAM.into(), &STAY.to_le_bytes());
    let (code, _, err) = run(&wide, &[]);
    assert_eq!(code, 2);
    assert!(err.contains("not a 32-bit (ELFCLASS32) file"), "{err}");
}

#[test]
fn an_option_of_another_board_is_refused() {
    let program = file("hifive1-options", PROGRAM, &[(PROGRAM, &[STAY])]);
    for (option, why) in [
        ("--save=x", "--save: hifive1b-lab-v0 has none yet"),
        ("--resume=x", "--resume: hifive1b-lab-v0 has none yet"),
        (
            "--restarts=1",
            "--restarts: hifive1b-lab-v0 starts again by itself",
        ),
        ("--disk=x", "--disk: hifive1b-lab-v0 has no disk"),
        (
            "--frames=x",
            "--frames: hifive1b-lab-v0 has no network chip",
        ),
        (
            "--network-replay=x",
            "--network-replay: only computer-lab-v0",
        ),
        ("--assembled", "not all parts of hifive1b-lab-v0"),
    ] {
        let (code, _, err) = run(&program, &[option]);
        assert_eq!(code, 2, "{option}");
        assert!(err.contains(why), "{err}");
    }
    let (code, _, err) = run(&program, &["--snapshot=x", "--snapshot-after=5"]);
    assert_eq!(code, 2);
    assert!(
        err.contains("--snapshot: hifive1b-lab-v0 has none yet"),
        "{err}"
    );
    for board in ["hifive1b-lab-v0", "oddboard-lab-v0"] {
        let (code, _, err) = semulith(&["board", "probe", &format!("--board={board}")]);
        assert_eq!(code, 2);
        assert!(err.contains(&format!("{board} has no probes yet")), "{err}");
    }
    let (code, _, err) = semulith(&["board", "hardware", "--board=hifive1b-lab-v0"]);
    assert_eq!(code, 2);
    assert!(
        err.contains("hifive1b-lab-v0 has no description yet"),
        "{err}"
    );
}

/// Sends back what arrives, for ever.
fn echo(divisor: u32) -> Vec<u32> {
    let mut code = stores(&port(divisor));
    code.extend(li(T0, UART0));
    // lw t1, 4(t0); bltz t1, -4; sw t1, 0(t0); j -12
    code.extend([0x0042_A303, 0xFE03_4EE3, 0x0062_A023, 0xFF5F_F06F]);
    code
}

#[test]
fn a_person_or_a_script_types() {
    let steps = "--steps=400000";
    let (code, out, err) = run_of(
        "hifive1-echo",
        echo(DIVISOR),
        &[],
        &[steps, "--serial-input=abc"],
    );
    assert_eq!((code, out.as_str()), (3, "abc"), "{err}");
    assert!(!err.contains("characters"), "{err}");
    let script = scratch("hifive1-script");
    std::fs::write(&script, "wait abc\ntype de\nwait never\ntype f\n").unwrap();
    let script = format!("--serial-script={}", script.to_str().unwrap());
    let (_, out, err) = run_of(
        "hifive1-echo",
        echo(DIVISOR),
        &[],
        &[steps, "--serial-input=abc", &script],
    );
    assert_eq!(out, "abcde\r", "{err}");
    assert!(err.contains("never"), "{err}");
}

/// A program that goes to the chip's own memory and says each of these to the flash memory from there.
fn tells_the_flash(commands: &[&[u32]]) -> Vec<u32> {
    const DTIM: u32 = 0x8000_0000;
    const SPI0: u32 = 0x1001_4000;
    // `lw t1, 0x4c(t0)`, and `blt t1, x0` back to it: the answer to a frame has come.
    const COME: [u32; 2] = [0x04C2_A303, 0xFE03_4EE3];
    let mut words = stores(&[(SPI0 + 0x60, 0), (SPI0 + 0x40, 8 << 16)]);
    for command in commands {
        words.extend(stores(&[(SPI0 + 0x18, 2)]));
        for byte in *command {
            words.extend(stores(&[(SPI0 + 0x48, *byte)]));
            words.extend(li(T0, SPI0));
            words.extend(COME);
        }
        words.extend(stores(&[(SPI0 + 0x18, 0)]));
    }
    words.push(STAY);
    let copies: Vec<_> = (DTIM..).step_by(4).zip(words).collect();
    let jump = [&li(T0, DTIM)[..], &[T0 << 15 | 0x67]].concat();
    [stores(&copies), jump].concat()
}

#[test]
fn what_the_flash_memory_did_not_do_is_told() {
    let erase = &[0x20, 0x3F, 0, 0][..];
    let (code, _, err) = run_of(
        "hifive1-flash",
        tells_the_flash(&[&[0x05, 0], &[0x06], erase]),
        &[],
        &[],
    );
    assert_eq!(code, 0, "{err}");
    assert!(!err.contains("flash memory"), "{err}");
    let commands = [
        &[0x9F, 0][..],
        &[0x06, 0],
        erase,
        &[0x06],
        erase,
        &[0x9F],
        &[0x03],
    ];
    let (code, _, err) = run_of("hifive1-flash", tells_the_flash(&commands), &[], &[]);
    assert_eq!(code, 0, "{err}");
    for said in [
        "that the model of the flash memory does not have, the last 9Fh: 1",
        "to the flash memory that were not in their form: 1",
        "to the flash memory without a write enable before them: 1",
        "to the flash memory while it was busy: 2",
    ] {
        assert!(err.contains(said), "{said}: {err}");
    }
}

#[test]
fn a_port_at_another_rate_is_misheard_and_hears_nothing() {
    let (_, out, err) = run_of("hifive1-rate", says(68, "Hi!"), &[STAY], &[]);
    assert_eq!(out, "");
    let why = "characters that the terminal could not read, the last at 231884 bits a second: 3";
    assert!(err.contains(why), "{err}");
    let (_, out, err) = run_of(
        "hifive1-rate",
        echo(68),
        &[],
        &["--steps=20000", "--serial-input=abc"],
    );
    assert_eq!(out, "");
    assert!(err.contains("at another rate than the port's: 3"), "{err}");
    // The port is off, so nobody takes them.
    let (_, _, err) = run_of("hifive1-rate", Vec::new(), &[STAY], &["--serial-input=abc"]);
    assert!(
        err.contains("the serial input that never arrived: 3"),
        "{err}"
    );
}

#[test]
fn a_run_stops_at_an_address_and_tells_of_lights_and_time() {
    let (value, enable) = (GPIO + 0x0C, GPIO + 0x08);
    // The blue one at pin 21 goes on, off and on again.
    let code = stores(&[(value, 0), (enable, 1 << 21), (value, 1 << 21), (value, 0)]);
    let at = PROGRAM + 4 * code.len() as u32;
    let stop = format!("--stop-at={at:#x}");
    let (code, _, err) = run_of("hifive1-stops", code, &[STAY], &[&stop]);
    assert_eq!(code, 0);
    let (_, after) = err
        .split_once(&format!("stopped at {at:#x}, after "))
        .unwrap();
    let steps = after.split(' ').next().unwrap();
    // After as many steps the processor is there, and has not been there before.
    let program = scratch("hifive1-stops");
    let (_, _, there) = run(&program, &[&format!("--steps={steps}")]);
    assert!(
        there.contains(&format!("still running after {steps} steps; pc = {at:#x}")),
        "{there}"
    );
    let before = steps.parse::<u64>().unwrap() - 1;
    let (_, _, there) = run(&program, &[&format!("--steps={before}")]);
    assert!(there.contains(&format!("pc = {:#x}", at - 4)), "{there}");
    assert!(
        err.contains("the blue light went on 2 times, and is on"),
        "{err}"
    );
    // A program that sleeps is not at that address.
    assert!(
        err.contains("the board was on for 0.007 s; ") && err.contains("now at 13800000 Hz"),
        "{err}"
    );
    // An access to the block that has no model.
    let (_, _, err) = run_of("hifive1-i2c", stores(&[(0x1001_6000, 0)]), &[STAY], &[]);
    assert!(
        err.contains("the I2C block, which has no model: 1"),
        "{err}"
    );
}
