//! `semulith board run --board=pico-lab-v0` from the outside (`MCU-RP2040.4`): programs for the Raspberry Pi Pico, written with the
//! project's assembler, behind a second stage as the real board needs it.
use super::{scratch, semulith};
use semulith_armv6m::asm::{assemble, Program};
use semulith_board::pico::checksum;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const FLASH: u32 = 0x1000_0000;
const NAME: &str = "--board=pico-lab-v0";

/// Reads over one line, and on to the program behind the second stage.
const SECOND: &str = "
        ldr  r0, =0x18000000; movs r1, #0; str r1, [r0, #8]
        movs r1, #2; str r1, [r0, #0x14]; ldr r1, =0x1f0300; str r1, [r0]; movs r1, #0; str r1, [r0, #4]
        ldr  r1, =0x03000218; ldr r2, =0x180000f4; str r1, [r2]; movs r1, #1; str r1, [r0, #0x10]; str r1, [r0, #8]
        ldr  r0, =0x10000100; ldr r1, =0xe000ed08; str r0, [r1]
        ldr  r1, [r0]; msr msp, r1; ldr r1, [r0, #4]; bx r1";

/// The vectors, the crystal's clock for everything, all devices let go, and the serial port at 115,200 bits a second. R0 has its address.
const BEGIN: &str = "
        .word 0x20040000, begin+1, stop+1, fault+1, 0, 0, 0, 0, 0, 0, 0, stop+1, 0, 0, stop+1, stop+1
        .word irq+1, irq+1, irq+1, irq+1, irq+1, irq+1, irq+1, irq+1, irq+1, irq+1, irq+1, irq+1, irq+1, irq+1, irq+1, irq+1
        .word irq+1, irq+1, irq+1, irq+1, irq+1, irq+1, irq+1, irq+1, irq+1, irq+1, irq+1, irq+1, irq+1, irq+1, irq+1, irq+1
stop:   b stop
begin:  ldr  r0, =0x4000f000; ldr r1, =0x1ffffff; str r1, [r0]
        ldr  r0, =0x40024000; movs r1, #47; str r1, [r0, #12]; ldr r1, =0xfabaa0; str r1, [r0]
stable: ldr  r1, [r0, #4]; asrs r1, r1, #31; beq stable
        ldr  r0, =0x40008000; movs r1, #2; str r1, [r0, #0x30]; movs r2, #4
taken:  ldr  r1, [r0, #0x38]; tst r1, r2; beq taken
        ldr  r1, =0x800; str r1, [r0, #0x48]
        ldr  r0, =0x40058000; ldr r1, =0x200+12; str r1, [r0, #0x2c]
        ldr  r0, =0x40034000; movs r1, #6; str r1, [r0, #0x24]; movs r1, #33; str r1, [r0, #0x28]
        movs r1, #0x70; str r1, [r0, #0x2c]; ldr r1, =0x301; str r1, [r0, #0x30]
        ldr  r1, =0x40014000; movs r2, #2; str r2, [r1, #4]; str r2, [r1, #12]
";

fn assembled(base: u32, text: &str) -> Program {
    assemble(base, text).unwrap_or_else(|why| panic!("{why}"))
}

/// What the flash memory holds for a program, and the program.
pub fn image(program: &str) -> (Vec<u8>, Program) {
    let mut text = format!("{BEGIN}{program}\n");
    for name in ["fault", "irq"] {
        if !program.contains(&format!("{name}:")) {
            text += &format!("{name}: b {name}\n");
        }
    }
    let program = assembled(FLASH + 0x100, &(text + ".ltorg"));
    let mut image = assembled(0x2004_1F00, SECOND).bytes;
    image.resize(252, 0);
    image.extend(checksum(&image).to_le_bytes());
    image.extend(&program.bytes);
    (image, program)
}

/// A 32-bit file for the machine of this number with these parts, each at its address.
pub(super) fn file_for(machine: u8, name: &str, parts: &[(u32, &[u8])]) -> PathBuf {
    let mut out = b"\x7fELF\x01\x01\x01".to_vec();
    out.resize(16, 0);
    let mut at = 52 + 32 * parts.len() as u32;
    out.extend([2, 0, machine, 0, 1, 0, 0, 0]);
    for word in [FLASH + 0x1E9, 52, 0, 0] {
        out.extend(word.to_le_bytes());
    }
    for half in [52, 32, parts.len() as u16, 0, 0, 0] {
        out.extend(half.to_le_bytes());
    }
    for (address, bytes) in parts {
        let size = bytes.len() as u32;
        for word in [1, at, *address, *address, size, size, 7, 4] {
            out.extend(word.to_le_bytes());
        }
        at += size;
    }
    parts.iter().for_each(|(_, bytes)| out.extend(*bytes));
    let path = scratch(name);
    std::fs::write(&path, out).unwrap();
    path
}

pub fn file(name: &str, parts: &[(u32, &[u8])]) -> PathBuf {
    file_for(40, name, parts)
}

pub fn run(program: &Path, how: &[&str]) -> (i32, String, String) {
    let mut args = vec!["board", "run", program.to_str().unwrap(), NAME];
    // So many steps are enough for all but the ones that say how many they need.
    args.push("--steps=300000");
    args.extend(how);
    semulith(&args)
}

pub fn run_of(name: &str, program: &str, how: &[&str]) -> (i32, String, String) {
    run(&file(name, &[(FLASH, &image(program).0)]), how)
}

/// The text at `text` goes to the serial port.
const SAYS: &str = "
        adr  r3, text
next:   ldrb r1, [r3]; cmp r1, #0; beq said
full:   ldr  r2, [r0, #0x18]; lsls r2, r2, #26; bmi full
        str  r1, [r0]; adds r3, #1; b next
        .balign 4, 0
text:   .asciz \"Hi!\\n\"
        .balign 4, 0
";

#[test]
fn a_program_says_something_and_ends() {
    for (name, last) in [
        ("pico-stays", "done: b done"),
        ("pico-waits", "done: wfi; b done"),
    ] {
        let (code, out, err) = run_of(name, &format!("{SAYS} said: {last}"), &[]);
        assert_eq!((code, out.as_str()), (0, "Hi!\n"), "{err}");
        assert!(
            err.contains("the clock of the processors runs at 12000000 Hz now"),
            "{err}"
        );
        assert!(err.contains("the board was on for 0.0"), "{err}");
        // The report and the clock, and nothing else to say.
        assert_eq!(err.lines().count(), 2, "{err}");
        // So many steps are enough for it, and one less is not.
        let steps = err.split_once("ended after ").unwrap().1;
        let steps: u64 = steps.split(' ').next().unwrap().parse().unwrap();
        let program = scratch(name);
        assert_eq!(run(&program, &[&format!("--steps={steps}")]).0, 0);
        let (code, _, err) = run(&program, &[&format!("--steps={}", steps - 1)]);
        assert_eq!(code, 3, "{err}");
        assert!(
            err.contains(&format!("still running after {} steps", steps - 1)),
            "{err}"
        );
    }
}

/// What a program says is there while it goes on.
#[test]
fn the_console_shows_what_has_been_said() {
    let program = file(
        "pico-goes-on",
        &[(FLASH, &image(&format!("{SAYS} said: nop; b said")).0)],
    );
    let mut child = Command::new(env!("CARGO_BIN_EXE_semulith"))
        .args([
            "board",
            "run",
            program.to_str().unwrap(),
            NAME,
            "--steps=1000000000000",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut from = child.stdout.take().unwrap();
    let (tells, hears) = std::sync::mpsc::channel();
    let reader = std::thread::spawn(move || {
        let mut said = [0; 4];
        let read = from.read_exact(&mut said);
        tells.send(read.map(|()| said)).unwrap();
    });
    // It would go on for days.
    let said = hears.recv_timeout(std::time::Duration::from_secs(100));
    child.kill().unwrap();
    child.wait().unwrap();
    reader.join().unwrap();
    assert_eq!(
        &said.expect("it says something meanwhile").unwrap(),
        b"Hi!\n"
    );
}

#[test]
fn a_program_that_fails() {
    // Its handler stays where it is.
    let (_, program) = image("bad: udf #0");
    let (code, _, err) = run_of("pico-fault", "bad: udf #0", &[]);
    assert_eq!(code, 1, "{err}");
    let [bad, handler] = ["bad", "fault"].map(|name| program.value(name).unwrap());
    let why =
        format!("HardFault of processor 0 at {bad:#x}, and its handler stays at {handler:#x}");
    assert!(err.contains(&why), "{err}");
    // Its handler fails too, as the usual one does without a debugger.
    let text = "bad: bkpt #0; fault: bkpt #0";
    let (_, program) = image(text);
    let (code, _, err) = run_of("pico-lockup", text, &[]);
    assert_eq!(code, 1, "{err}");
    let [bad, handler] = ["bad", "fault"].map(|name| program.value(name).unwrap());
    let why = format!(
        "HardFault of processor 0 at {bad:#x}, and then processor 0 is locked up at {handler:#x}"
    );
    assert!(err.contains(&why), "{err}");
    // A handler that comes back is no failure.
    let text = "udf #0; done: b done; fault: ldr r0, =done; str r0, [sp, #24]; bx lr";
    let (code, _, err) = run_of("pico-handled", text, &[]);
    assert_eq!(code, 0, "{err}");
}

/// Every step of the way to a program has its remark when it fails.
#[test]
fn a_file_that_the_board_does_not_start() {
    let (mut bytes, _) = image("done: b done");
    bytes[7] ^= 1;
    let (code, _, err) = run(
        &file("pico-checksum", &[(FLASH, &bytes)]),
        &["--steps=20000000"],
    );
    assert_eq!(code, 1, "{err}");
    assert!(
        err.contains("the boot program has found nothing to start"),
        "{err}"
    );
    let wants = checksum(&bytes[..252]);
    assert!(
        err.contains(&format!("have the checksum {wants:#010x}, and ")),
        "{err}"
    );
    // Another boot program, which does not even look.
    let rom = scratch("pico-rom");
    let does_nothing = assembled(0, ".word 0x20041f00, main+1; main: b main");
    std::fs::write(&rom, &does_nothing.bytes).unwrap();
    let option = format!("--boot-rom={}", rom.to_str().unwrap());
    let (code, _, err) = run_of("pico-other-rom", "done: b done", &[&option]);
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("nothing to start; pc = 0x8, "), "{err}");
    assert!(err.contains("have the right checksum"), "{err}");
    // The project's own, given as a file.
    std::fs::write(&rom, semulith_board::rp2040::rom::own().bytes).unwrap();
    let (code, _, err) = run(&scratch("pico-other-rom"), &[&option]);
    assert_eq!(code, 0, "{err}");
    for (len, why) in [
        (0, "0 bytes are no boot program: the chip has 16384"),
        (0x4001, "16385 bytes are no"),
    ] {
        std::fs::write(&rom, vec![0; len]).unwrap();
        let (code, _, err) = run(&scratch("pico-other-rom"), &[&option]);
        assert_eq!(code, 2);
        assert!(err.contains(why), "{err}");
    }
}

#[test]
fn a_file_that_does_not_fit_is_refused() {
    let one: &[u8] = &[0; 4];
    let end = FLASH + (2 << 20);
    for (parts, why) in [
        (
            vec![(FLASH, one), (0x2000_0000, one)],
            "4 bytes at 0x20000000 lie outside the flash memory, 0x10000000 to 0x10200000",
        ),
        (vec![(end, one)], "4 bytes at 0x10200000 lie outside"),
        (
            vec![(end - 4, &[0; 8][..])],
            "8 bytes at 0x101ffffc lie outside",
        ),
        (vec![(FLASH - 4, one)], "4 bytes at 0xffffffc lie outside"),
        (vec![], "no PT_LOAD segment"),
    ] {
        let (code, out, err) = run(&file("pico-refused", &parts), &[]);
        assert_eq!((code, out.as_str()), (2, ""), "{err}");
        assert!(err.contains(why), "{err}");
    }
    let (code, _, err) = run(&file_for(243, "pico-refused", &[(FLASH, one)]), &[]);
    assert_eq!(code, 2);
    assert!(err.contains("not an Arm (EM_ARM) file"), "{err}");
    for (missing, how) in [
        ("no-program", &[][..]),
        ("pico-refused", &["--boot-rom=no-rom"]),
    ] {
        let (code, _, _) = run(Path::new(missing), how);
        assert_eq!(code, 2);
    }
}

/// A part that only takes room in the chip's memory has nothing that would have to be there at the start.
#[test]
fn a_part_without_bytes_goes_anywhere() {
    let image = image("done: b done").0;
    let path = file("pico-room", &[(FLASH, &image), (0x2000_0000, &[])]);
    let mut bytes = std::fs::read(&path).unwrap();
    // The size in memory of the second part.
    bytes[52 + 32 + 20] = 64;
    std::fs::write(&path, bytes).unwrap();
    let (code, _, err) = run(&path, &[]);
    assert_eq!(code, 0, "{err}");
}

#[test]
fn an_option_of_another_board_is_refused() {
    let program = file("pico-options", &[(FLASH, &image("done: b done").0)]);
    for (option, why) in [
        ("--save=x", "--save: pico-lab-v0 has none yet"),
        ("--resume=x", "--resume: pico-lab-v0 has none yet"),
        (
            "--restarts=1",
            "--restarts: pico-lab-v0 starts again by itself",
        ),
        ("--disk=x", "--disk: pico-lab-v0 has no disk"),
        ("--frames=x", "--frames: pico-lab-v0 has no network chip"),
        ("--assembled", "not all parts of pico-lab-v0"),
    ] {
        let (code, _, err) = run(&program, &[option]);
        assert_eq!(code, 2, "{option}");
        assert!(err.contains(why), "{err}");
    }
    let (code, _, err) = run(&program, &["--snapshot=x", "--snapshot-after=5"]);
    assert_eq!(code, 2);
    assert!(
        err.contains("--snapshot: pico-lab-v0 has none yet"),
        "{err}"
    );
    for (what, why) in [
        ("probe", "has no probes yet"),
        ("hardware", "has no description yet"),
    ] {
        let (code, _, err) = semulith(&["board", what, NAME]);
        assert_eq!(code, 2);
        assert!(err.contains(&format!("pico-lab-v0 {why}")), "{err}");
    }
    for board in ["hifive1b-lab-v0", "netboard-lab-v0"] {
        let (code, _, err) = semulith(&["board", "run", "x", "--boot-rom", "y", "--board", board]);
        assert_eq!(code, 2);
        assert!(
            err.contains("--boot-rom: only pico-lab-v0 takes one"),
            "{err}"
        );
    }
}

/// Sends back what arrives, with an interrupt for each character, and sleeps meanwhile.
const ECHO: &str = "
        movs r1, #0x60; str r1, [r0, #0x2c]; movs r1, #0x10; str r1, [r0, #0x38]
        ldr  r1, =0xe000e100; ldr r2, =1<<20; str r2, [r1]
asleep: wfi; b asleep
irq:    ldr  r1, [r0]; str r1, [r0]; bx lr";

#[test]
fn a_person_or_a_script_types() {
    let (code, out, err) = run_of("pico-echo", ECHO, &["--serial-input=abc"]);
    assert_eq!((code, out.as_str()), (0, "abc"), "{err}");
    // What the script still has to say keeps the board going, although it sleeps.
    let script = scratch("pico-script");
    std::fs::write(&script, "wait abc\ntype de\nwait never\ntype f\n").unwrap();
    let script = format!("--serial-script={}", script.to_str().unwrap());
    let (code, out, err) = run(
        &scratch("pico-echo"),
        &["--serial-input=abc", &script, "--steps=900000"],
    );
    assert_eq!((code, out.as_str()), (3, "abcde\r"), "{err}");
    assert!(
        err.contains("; the last exception: interrupt 20 of processor 0 at "),
        "{err}"
    );
    assert!(err.contains("never"), "{err}");
    // Nobody can wake this one, whatever the script has.
    let (code, _, err) = run_of(
        "pico-deaf",
        "asleep: wfi; b asleep",
        &[&script, "--serial-input=abc"],
    );
    assert_eq!(code, 0, "{err}");
}

/// What a person would not see at the real board is told, a line each.
#[test]
fn what_went_wrong_is_told() {
    // Twice the rate.
    let (_, out, err) = run_of(
        "pico-rate",
        &format!("movs r1, #3; str r1, [r0, #0x24]; movs r1, #0x70; str r1, [r0, #0x2c]; {SAYS} said: b said"),
        &[],
    );
    assert_ne!(out, "Hi!\n");
    assert!(
        err.contains(
            "characters that the terminal could not read (the shortest level was a bit at 214285"
        ),
        "{err}"
    );
    // The port is off, so nobody takes them.
    let (_, _, err) = run_of(
        "pico-off",
        "movs r1, #0; str r1, [r0, #0x30]; done: b done",
        &["--serial-input=abc"],
    );
    assert!(
        err.contains("characters of the serial input that never left: "),
        "{err}"
    );
    // DMA has no model, and nothing is at the other address. The handler goes on behind the instruction.
    let goes_on = "fault: ldr r2, [sp, #24]; adds r2, #2; str r2, [sp, #24]; bx lr";
    let text = format!("ldr r1, =0x50000000; ldr r1, [r1]; ldr r1, =0x60000000; ldr r1, [r1]; done: b done; {goes_on}");
    let (code, _, err) = run_of("pico-nothing", &text, &[]);
    assert_eq!(code, 0, "{err}");
    for what in [
        "a block of the chip that has no model: 1",
        "an address where nothing is: 1",
    ] {
        assert!(err.contains(what), "{err}");
    }
    // A device in its reset, and a memory without power.
    let text = "ldr r1, =0x4000e000; ldr r2, =1<<21; str r2, [r1]; ldr r1, =0x40054000; ldr r1, [r1, #0x28]
        ldr r1, =0x40004018; movs r2, #0x20; str r2, [r1]; ldr r1, =0x20041000; ldr r1, [r1]; done: b done";
    let (_, _, err) = run_of("pico-held", text, &[]);
    for what in ["that is held in its reset: 1", "that has no power: 1"] {
        assert!(err.contains(what), "{err}");
    }
}

/// How long the board was on, and what became of its clock.
#[test]
fn the_time_and_the_clock_are_told() {
    // An alarm after 1,230 milliseconds, with a slow clock for the processors, and then the crystal is told to pause.
    let text = "
        ldr r0, =0x40054000; movs r1, #1; str r1, [r0, #0x38]
        ldr r1, [r0, #0x28]; ldr r2, =1230000; adds r1, r1, r2; str r1, [r0, #0x10]
        ldr r0, =0x40008000; ldr r1, =255<<8; str r1, [r0, #0x40]
        ldr r0, =0xe000e100; movs r1, #1; str r1, [r0]
        movs r7, #0; asleep: wfi; cmp r7, #0; beq asleep
        ldr r0, =0x40024000; ldr r1, =0x636f6d61; str r1, [r0, #8]; done: b done
        irq: ldr r3, =0x40054034; movs r7, #1; str r7, [r3]; bx lr";
    let (code, _, err) = run_of("pico-time", text, &[]);
    assert_eq!(code, 0, "{err}");
    assert!(err.contains("the board was on for 1.2"), "{err}");
    assert!(
        err.contains("; the clock of the processors stands still now"),
        "{err}"
    );
}

/// The light, the way a run can stop, and a chip that the watchdog starts again.
#[test]
fn a_run_tells_of_lights_and_starts() {
    let text = "
        ldr r0, =0x400140c8; ldr r1, =0xd0000000; ldr r2, =1<<25
        movs r3, #5; str r3, [r0, #4]; str r2, [r1, #0x24]; str r2, [r1, #0x14]; str r2, [r1, #0x18]
        str r2, [r1, #0x14]; here: nop; nop; done: b done";
    let (_, program) = image(text);
    let here = program.value("here").unwrap();
    let (code, _, err) = run_of("pico-light", text, &[&format!("--stop-at={here:#x}")]);
    assert_eq!(code, 0, "{err}");
    assert!(
        err.contains(&format!("stopped at {here:#x}, after ")),
        "{err}"
    );
    assert!(
        err.contains(&format!("pc = {here:#x}, r0 = 0x400140c8")),
        "{err}"
    );
    // After so many steps, and not after one less, it is there.
    let steps = err.split_once(", after ").unwrap().1;
    let steps: u64 = steps.split(' ').next().unwrap().parse().unwrap();
    for (steps, is_there) in [(steps, true), (steps - 1, false)] {
        let (_, _, err) = run(&scratch("pico-light"), &[&format!("--steps={steps}")]);
        assert_eq!(
            err.contains(&format!("pc = {here:#x}, ")),
            is_there,
            "{err}"
        );
    }
    let (_, _, err) = run(&scratch("pico-light"), &[]);
    assert!(
        err.contains("the light went on 2 times, and is on"),
        "{err}"
    );
    // The watchdog begins everything again after a millisecond, twice as often as the data sheet's register says (E1).
    let text = "ldr r0, =0x40010008; ldr r1, =0x1fffc; str r1, [r0]
        ldr r0, =0x40058000; ldr r1, =2000; str r1, [r0, #4]; ldr r1, =1<<30; str r1, [r0]; loops: b loops";
    let (code, _, err) = run_of("pico-bites", text, &[]);
    assert_eq!(code, 3, "{err}");
    let times = err.split_once("the chip started ").expect(&err).1;
    let times: u32 = times.split(' ').next().unwrap().parse().unwrap();
    assert!(times > 2, "{err}");
}

/// A program can ask for the mode in which the real chip waits at its USB port.
#[test]
fn a_program_asks_for_the_usb_mode() {
    let text = "
        movs r0, #0; ldrh r2, [r0, #0x18]; ldrh r0, [r0, #0x14]; ldr r1, =0x4255; blx r2
        movs r4, r0; movs r0, #0; movs r1, #0; blx r4; done: b done";
    let (code, _, err) = run_of("pico-usb", text, &[]);
    assert_eq!(code, 0, "{err}");
    assert!(
        err.contains("the boot program waits for a USB host, which this model does not have"),
        "{err}"
    );
    assert!(err.contains("the chip started 2 times"), "{err}");
}
