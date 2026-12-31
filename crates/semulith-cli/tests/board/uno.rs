//! `semulith board run --board=uno-r3-lab-v0` from the outside (`MCU-AVR.4`): programs for the Arduino UNO, written with the project's
//! assembler, in both kinds of files.
use super::{scratch, semulith};
use semulith_avr::asm::{assemble, Program};
use std::path::{Path, PathBuf};
use std::process::Command;

const NAME: &str = "--board=uno-r3-lab-v0";

/// The serial port at 9,600 bits a second, or at another rate by what is in r16, and the program behind it. It ends as `exit()` does.
fn assembled(program: &str) -> Program {
    let text = format!(
        "
        ldi r16, 103
begin:  sts 0xC4, r16
        ldi r16, 0x18 $ sts 0xC1, r16
        rjmp main
put:    lds r17, 0xC0 $ sbrs r17, 5 $ rjmp put
        sts 0xC6, r16 $ ret
get:    lds r17, 0xC0 $ sbrs r17, 7 $ rjmp get
        lds r16, 0xC6 $ ret
main:
{program}
end:    cli
stay:   rjmp stay
"
    );
    assemble(0, &text).unwrap_or_else(|why| panic!("{why}\n{text}"))
}

/// A 32-bit file for an AVR processor with these parts, each written to its address. The program uses it at another one, as it does its
/// variables.
fn elf(name: &str, parts: &[(u32, &[u8])]) -> PathBuf {
    let mut out = b"\x7fELF\x01\x01\x01".to_vec();
    out.resize(16, 0);
    let mut at = 52 + 32 * parts.len() as u32;
    out.extend([2, 0, 83, 0, 1, 0, 0, 0]);
    for word in [0, 52, 0, 0] {
        out.extend(u32::to_le_bytes(word));
    }
    for half in [52, 32, parts.len() as u16, 0, 0, 0] {
        out.extend(half.to_le_bytes());
    }
    for (address, bytes) in parts {
        let size = bytes.len() as u32;
        for word in [1, at, *address | 0x40_0000, *address, size, size, 7, 1] {
            out.extend(word.to_le_bytes());
        }
        at += size;
    }
    parts.iter().for_each(|(_, bytes)| out.extend(*bytes));
    let path = scratch(name);
    std::fs::write(&path, out).unwrap();
    path
}

/// The same parts as lines of hexadecimal digits.
fn hex(name: &str, parts: &[(u16, &[u8])]) -> PathBuf {
    let mut text = String::new();
    for (address, bytes) in parts {
        for (n, line) in bytes.chunks(16).enumerate() {
            let [high, low] = (address + 16 * n as u16).to_be_bytes();
            let mut all = vec![line.len() as u8, high, low, 0];
            all.extend(line);
            // Not `sum - byte` in each round: Rust 1.95.0 makes wrong code of that at its level 1, for Apple's processors.
            let sum = all.iter().fold(0_u8, |sum, byte| sum.wrapping_add(*byte));
            all.push(sum.wrapping_neg());
            let digits: String = all.iter().map(|byte| format!("{byte:02X}")).collect();
            text += &format!(":{digits}\r\n");
        }
    }
    let path = scratch(name);
    std::fs::write(&path, text + ":00000001FF\r\n").unwrap();
    path
}

fn run(program: &Path, how: &[&str]) -> (i32, String, String) {
    let mut args = vec!["board", "run", program.to_str().unwrap(), NAME];
    // The chip needs 1,040,000 steps to begin.
    args.push("--steps=2000000");
    args.extend(how);
    semulith(&args)
}

fn run_of(name: &str, program: &str, how: &[&str]) -> (i32, String, String) {
    run(&elf(name, &[(0, &assembled(program).bytes)]), how)
}

/// It blinks once and says something.
const HELLO: &str = "
        sbi 0x04, 5 $ sbi 0x05, 5
        ldi r16, 'H' $ rcall put $ ldi r16, 'i' $ rcall put $ ldi r16, 10 $ rcall put
        cbi 0x05, 5 $ ldi r24, 0x2A";

#[test]
fn a_program_in_both_kinds_of_files() {
    let program = assembled(HELLO);
    let last = program.value("stay").unwrap();
    for file in [
        elf("uno-elf", &[(0, &program.bytes)]),
        hex("uno-hex", &[(0, &program.bytes)]),
    ] {
        let (code, out, err) = run(&file, &[]);
        assert_eq!((code, out.as_str()), (0, "Hi\n"), "{err}");
        let lines: Vec<&str> = err.lines().collect();
        assert!(lines[0].starts_with("board run: ended after 1"), "{err}");
        assert!(
            lines[0].ends_with(&format!(" steps; pc = {last:#x}, r24 = 0x2a")),
            "{err}"
        );
        assert!(lines[1].starts_with("the board was on for 0.06"), "{err}");
        assert_eq!(lines[2..], ["the light went on 1 times, and is off"]);
        // So many steps are enough for it, and one less is not.
        let steps = lines[0].split_once("ended after ").unwrap().1;
        let steps: u64 = steps.split(' ').next().unwrap().parse().unwrap();
        assert_eq!(run(&file, &[&format!("--steps={steps}")]).0, 0);
        let (code, _, err) = run(&file, &[&format!("--steps={}", steps - 1)]);
        assert!(
            code == 3 && err.contains(&format!("still running after {} steps", steps - 1)),
            "{err}"
        );
    }
}

#[test]
fn what_is_typed() {
    let echo = "again: rcall get $ cpi r16, '.' $ breq end $ inc r16 $ rcall put $ rjmp again";
    let (code, out, err) = run_of("uno-typed", echo, &["--serial-input=HAL."]);
    assert_eq!((code, out.as_str()), (0, "IBM"), "{err}");
    assert!(!err.contains("light"), "{err}");
    // The program has not ended its line, and the report has one of its own.
    assert!(err.starts_with("\nboard run: "), "{err}");
    let script = scratch("uno-script.txt");
    std::fs::write(&script, "at 1100000\nkeys 41\nwait B\nkeys 2E\n").unwrap();
    let option = format!("--serial-script={}", script.to_str().unwrap());
    let (code, out, err) = run_of("uno-script", echo, &[&option]);
    assert_eq!((code, out.as_str()), (0, "B"), "{err}");
    // What nobody reads.
    let (code, _, err) = run_of(
        "uno-unread",
        "",
        &["--serial-input=ab", "--serial-rate=300"],
    );
    assert_eq!(code, 0);
    assert!(
        err.contains("characters of the serial input that never left: 2")
            || err.contains("never left: 1"),
        "{err}"
    );
}

/// 115,200 bits a second, as many programs have them: U2X0 with a divisor of 16 is 2.1 % faster.
#[test]
fn another_rate() {
    let fast = "ldi r16, 2 $ sts 0xC0, r16 $ ldi r16, 16 $ sts 0xC4, r16 $ ldi r16, 'U' $ rcall put $ rcall put";
    let (code, out, err) = run_of("uno-fast", fast, &["--serial-rate", "115200"]);
    assert_eq!((code, out.as_str()), (0, "UU"), "{err}");
    assert!(!err.contains("could not read"), "{err}");
    // What comes out at a wrong rate need not be a text.
    let slow = assembled("ldi r16, 'U' $ rcall put $ ldi r16, 0 $ rcall put").bytes;
    let file = elf("uno-other", &[(0, &slow)]);
    let ran = Command::new(env!("CARGO_BIN_EXE_semulith"))
        .args([
            "board",
            "run",
            file.to_str().unwrap(),
            NAME,
            "--steps=2000000",
            "--serial-rate=57600",
        ])
        .output()
        .unwrap();
    let err = String::from_utf8(ran.stderr).unwrap();
    assert!(ran.status.success() && ran.stdout != b"U\0", "{err}");
    let told = "characters that the terminal could not read at 57600 bits a second (the shortest level was a bit at 96";
    assert!(
        err.contains(told) && err.contains("): --serial-rate sets another rate: "),
        "{err}"
    );
}

/// Erased memory behind the program, and a word that is no instruction.
#[test]
fn a_program_that_crashes() {
    let bytes = assemble(0, "nop $ nop").unwrap().bytes;
    let (code, _, err) = run(&elf("uno-runs-out", &[(0, &bytes)]), &[]);
    assert_eq!(code, 1, "{err}");
    assert!(
        err.contains(" steps: 0xffff at 0x4: nothing has been written there; pc = 0x4"),
        "{err}"
    );
    let (code, _, err) = run(&elf("uno-no-word", &[(0, &[0, 0, 1, 0])]), &[]);
    assert_eq!(code, 1, "{err}");
    assert!(
        err.contains(" steps: 0x0001 at 0x2: the manual has no instruction for it; pc = 0x2"),
        "{err}"
    );
}

/// The watchdog bites a program that stands still, and the program begins again.
#[test]
fn a_program_that_begins_again() {
    let text = "in r20, 0x34 $ sbrc r20, 3 $ rjmp again
        ldi r16, 0x18 $ sts 0x60, r16 $ ldi r16, 0x08 $ sts 0x60, r16
wait:   rjmp wait
again:  ldi r16, 0 $ out 0x34, r16 $ ldi r16, 0x18 $ sts 0x60, r16 $ ldi r16, 0 $ sts 0x60, r16
        ldi r16, '2' $ rcall put";
    let (code, out, err) = run_of("uno-again", text, &["--steps=4000000"]);
    assert_eq!((code, out.as_str()), (0, "2"), "{err}");
    assert!(err.contains("\nthe chip started 2 times\n"), "{err}");
}

/// What a file has besides the program: the EEPROM, a boot loader, and fuses, which the board does not take.
#[test]
fn what_else_a_file_can_have() {
    let read = "ldi r16, 1 $ sts 0x41, r16 $ ldi r16, 0 $ sts 0x42, r16 $ ldi r16, 1 $ sts 0x3F, r16 $ lds r16, 0x40 $ rcall put";
    let program = assembled(read).bytes;
    let parts: [(u32, &[u8]); 3] = [
        (0, &program),
        (0x81_0000, b"xy"),
        (0x82_0000, &[0xE2, 0xD9, 7]),
    ];
    let (code, out, err) = run(&elf("uno-eeprom", &parts), &[]);
    assert_eq!((code, out.as_str()), (0, "y"), "{err}");
    assert!(
        err.contains("the fuses in the file are not used: the board has its own"),
        "{err}"
    );
    // What lies between two parts is erased memory: R16 gets 0xFF from it.
    let gap =
        assembled("ldi r30, 0xFF $ ldi r31, 0x1F $ lpm r16, Z $ subi r16, 0xFF-'g' $ rcall put")
            .bytes;
    let (code, out, err) = run(&elf("uno-gap", &[(0, &gap), (0x2000, b"ab")]), &[]);
    assert_eq!((code, out.as_str()), (0, "g"), "{err}");
    // The boot loader says something and goes to the program.
    let boot = assemble(0, "ldi r18, 7 $ jmp 0").unwrap().bytes;
    let program = assembled("mov r16, r18 $ subi r16, -48 $ rcall put").bytes;
    let file = hex("uno-boot", &[(0, &program), (0x7E00, &boot)]);
    let (code, out, err) = run(&file, &[]);
    assert_eq!((code, out.as_str()), (0, "7"), "{err}");
    assert!(
        err.contains("the file has a boot loader of its own, and the chip began there"),
        "{err}"
    );
    let (code, _, err) = run(&file, &["--stop-at=0x7e00"]);
    assert!(
        code == 0 && err.contains("stopped at 0x7e00, after 1040"),
        "{err}"
    );
}

#[test]
fn where_a_run_stops() {
    let program = assembled(HELLO);
    let main = program.value("main").unwrap();
    let file = elf("uno-stops", &[(0, &program.bytes)]);
    let (code, out, err) = run(&file, &[&format!("--stop-at={main:#x}")]);
    assert_eq!((code, out.as_str()), (0, ""), "{err}");
    assert!(
        err.contains(&format!("; pc = {main:#x}, r24 = 0x0")),
        "{err}"
    );
    // So many steps lead there, and one less does not.
    let steps = err.split_once(", after ").unwrap().1;
    let steps: u64 = steps.split(' ').next().unwrap().parse().unwrap();
    for (less, is_there) in [(0, true), (1, false)] {
        let (code, _, err) = run(&file, &[&format!("--steps={}", steps - less)]);
        assert!(
            code == 3 && err.contains(&format!("pc = {main:#x},")) == is_there,
            "{err}"
        );
    }
    let (code, _, err) = run(&file, &["--steps=1000"]);
    assert!(
        code == 3 && err.contains("still running after 1000 steps; pc = 0x7e00"),
        "{err}"
    );
}

#[test]
fn what_is_refused() {
    let program = assembled(HELLO).bytes;
    let good = elf("uno-good", &[(0, &program)]);
    for (file, why) in [
        (
            elf("uno-ram", &[(0, &program), (0x80_0100, b"abc")]),
            "3 bytes at 0x800100 are for the RAM, which holds nothing when the power comes on",
        ),
        (
            elf("uno-large", &[(0x7FFF, b"abc")]),
            "3 bytes at 0x7fff lie outside the memory, which has 32768",
        ),
        (
            elf("uno-much", &[(0, &program), (0x81_03FF, b"ab")]),
            "2 bytes at 0x8103ff lie outside the memory, which has 1024",
        ),
        (
            elf("uno-empty", &[(0x81_0000, b"ab")]),
            "there is nothing for the program memory in it",
        ),
        (PathBuf::from("no-such-file"), "No such file"),
    ] {
        let (code, out, err) = run(&file, &[]);
        assert_eq!((code, out.as_str()), (2, ""), "{err}");
        assert!(
            err.starts_with(&format!("board run: {}: ", file.display())) && err.contains(why),
            "{err}"
        );
    }
    let broken = scratch("uno-broken");
    std::fs::write(&broken, ":0400000001020304F3\n").unwrap();
    let (code, _, err) = run(&broken, &[]);
    assert!(
        code == 2 && err.contains("line 1: the checksum is wrong"),
        "{err}"
    );
    std::fs::write(&broken, "a text").unwrap();
    let (code, _, err) = run(&broken, &[]);
    assert!(code == 2 && err.contains("ELF"), "{err}");
    for (option, why) in [
        (
            "--serial-rate=0",
            "--serial-rate wants bits a second, up to 2000000",
        ),
        (
            "--serial-rate=2000001",
            "--serial-rate wants bits a second, up to 2000000",
        ),
        (
            "--serial-rate=fast",
            "--serial-rate wants bits a second, up to 2000000",
        ),
        (
            "--restarts=1",
            "--restarts: uno-r3-lab-v0 starts again by itself",
        ),
        ("--save=x", "--save: uno-r3-lab-v0 has none yet"),
        ("--boot-rom=x", "--boot-rom: only pico-lab-v0 takes one"),
    ] {
        let (code, _, err) = run(&good, &[option]);
        assert!(code == 2 && err.contains(why), "{option}: {err}");
    }
    let (code, _, err) = semulith(&["board", "run", "x", "--serial-rate=9600"]);
    assert!(
        code == 2
            && err.contains("--serial-rate: only uno-r3-lab-v0 has a terminal with other rates"),
        "{err}"
    );
}
