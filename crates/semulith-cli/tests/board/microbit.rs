//! `semulith board run --board=microbit-v2-lab-v0` from the outside (`MCU-NRF52833.4`): programs for the micro:bit V2, written with the
//! project's assembler, in both kinds of files.
use super::{scratch, semulith};
use semulith_armv7m::asm::{assemble, Program};
use std::fmt::Write;
use std::path::{Path, PathBuf};

const NAME: &str = "--board=microbit-v2-lab-v0";

/// The vectors, and the serial port at 115,200 bits a second, on the pins to the terminal. R2 has its address, and R8 the text's.
const BEGIN: &str = "
        ldr r0, =0x50000000; movs r1, #0x40; str.w r1, [r0, #0x508]; str.w r1, [r0, #0x518]
        ldr r2, =0x40002000; ldr r1, =0x01d7e000; str.w r1, [r2, #0x524]
        movs r1, #6; str.w r1, [r2, #0x50c]; movs r1, #40; str.w r1, [r2, #0x514]; movs r1, #8; str.w r1, [r2, #0x500]
";

/// `text` goes to the serial port, from the RAM, where the port reads it.
const SAYS: &str = "
        adr r3, text; ldr r4, =0x20000100; str.w r4, [r2, #0x544]; ldmia r3, {r5, r6}; stmia r4, {r5, r6}
        movs r1, #4; str.w r1, [r2, #0x548]; movs r1, #1; str r1, [r2, #8]
sends:  ldr.w r3, [r2, #0x120]; cmp r3, #0; beq sends
        b said
        .balign 4, 0
text:   .asciz \"Hi!\\n\"
        .balign 4, 0
        .word 0
";

/// A program that begins at `main`. What it does not have stays where it is: `fault` for all faults, `irq` for all interrupts.
fn program(body: &str) -> Program {
    let vectors = "irq+1,".repeat(47);
    let mut text = format!(
        "
        .word 0x20020000, main+1, fault+1, fault+1, fault+1, fault+1, fault+1, 0, 0, 0, 0, fault+1, 0, 0, fault+1, fault+1
        .word {vectors} irq+1
        {body}
        "
    );
    for name in ["fault", "irq"] {
        if !body.contains(&format!("{name}:")) {
            text += &format!("{name}: b {name}\n");
        }
    }
    assemble(0, &(text + ".ltorg")).unwrap_or_else(|why| panic!("{why}"))
}

/// A 32-bit file for the machine of this number with these parts, each at its address.
fn file_for(machine: u8, name: &str, parts: &[(u32, &[u8])]) -> PathBuf {
    let mut out = b"\x7fELF\x01\x01\x01".to_vec();
    out.resize(16, 0);
    let mut at = 52 + 32 * parts.len() as u32;
    out.extend([2, 0, machine, 0, 1, 0, 0, 0]);
    for word in [0xC1, 52, 0, 0] {
        out.extend(u32::to_le_bytes(word));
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

fn file(name: &str, parts: &[(u32, &[u8])]) -> PathBuf {
    file_for(40, name, parts)
}

fn run(program: &Path, how: &[&str]) -> (i32, String, String) {
    let mut args = vec!["board", "run", program.to_str().unwrap(), NAME];
    // So many steps are enough for all but the ones that say how many they need.
    args.push("--steps=300000");
    args.extend(how);
    semulith(&args)
}

fn run_of(name: &str, body: &str, how: &[&str]) -> (i32, String, String) {
    run(&file(name, &[(0, &program(body).bytes)]), how)
}

#[test]
fn a_program_says_something_and_ends() {
    for (name, last) in [
        ("microbit-stays", "said: b said"),
        ("microbit-sleeps", "said: wfi; b said"),
    ] {
        let (code, out, err) = run_of(name, &format!("main: {BEGIN} {SAYS} {last}"), &[]);
        assert_eq!((code, out.as_str()), (0, "Hi!\n"), "{err}");
        assert!(err.contains("the board was on for 0.000 s"), "{err}");
        // The report and the time, and nothing else to say.
        assert_eq!(err.lines().count(), 2, "{err}");
        // So many steps are enough for it, and one less is not.
        let steps = err.split_once("ended after ").unwrap().1;
        let steps: u64 = steps.split(' ').next().unwrap().parse().unwrap();
        let program = scratch(name);
        assert_eq!(run(&program, &[&format!("--steps={steps}")]).0, 0);
        let (code, _, err) = run(&program, &[&format!("--steps={}", steps - 1)]);
        assert_eq!(code, 3, "{err}");
        let why = format!("still running after {} steps; pc", steps - 1);
        assert!(err.contains(&why), "{err}");
    }
}

/// The lines of a `.hex` file for `parts`.
fn hex(parts: &[(u32, &[u8])]) -> String {
    let mut text = String::new();
    let mut line = |kind: u8, at: u16, bytes: &[u8]| {
        let [high, low] = at.to_be_bytes();
        let all = [&[bytes.len() as u8, high, low, kind], bytes].concat();
        let sum = all
            .iter()
            .fold(0_u8, |sum, byte| sum.wrapping_add(*byte))
            .wrapping_neg();
        text.push(':');
        all.iter()
            .chain([&sum])
            .for_each(|byte| write!(text, "{byte:02X}").unwrap());
        text.push('\n');
    };
    for (from, bytes) in parts {
        for (n, part) in (0..).zip(bytes.chunks(16)) {
            let at = from + 16 * n;
            line(4, 0, &((at >> 16) as u16).to_be_bytes());
            line(0, at as u16, part);
        }
    }
    line(1, 0, &[]);
    text
}

/// The other kind of file. It may have the user's settings too, which the program finds.
#[test]
fn a_file_of_hexadecimal_digits() {
    let body = format!(
        "main: {BEGIN} ldr r0, =0x10001080; ldr r7, [r0]; ldr r0, =0x7fffc; ldr r0, [r0]; add r7, r0; ldr r0, =12345; cmp r7, r0; bne no {SAYS} said: b said; no: b no"
    );
    let program = program(&body);
    let parts: [(u32, &[u8]); 3] = [
        (0, &program.bytes),
        (0x7_FFFC, &12_000_u32.to_le_bytes()),
        (0x1000_1080, &345_u32.to_le_bytes()),
    ];
    let path = scratch("microbit-hex");
    std::fs::write(&path, hex(&parts)).unwrap();
    let (code, out, err) = run(&path, &[]);
    assert_eq!((code, out.as_str()), (0, "Hi!\n"), "{err}");
    std::fs::write(&path, hex(&parts).replace(":00000001FF", "")).unwrap();
    let (code, _, err) = run(&path, &[]);
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("the file ends without its last line"), "{err}");
}

#[test]
fn a_program_that_fails() {
    // Every kind of fault that the program has switched on, and HardFault for the others.
    for (name, does, on) in [
        ("HardFault", "bad: udf #0", 0),
        ("UsageFault", "bad: udf #0", 1 << 18),
        (
            "BusFault",
            "ldr r0, =0x60000000; bad: ldr r1, [r0]",
            1 << 17,
        ),
        ("MemManage", "ldr r0, =0xe0000001; bad: bx r0", 1 << 16),
    ] {
        let body = format!("main: ldr r0, ={on}; ldr r1, =0xe000ed24; str r0, [r1]; {does}");
        let program = program(&body);
        let (code, _, err) = run_of("microbit-fault", &body, &[]);
        assert_eq!(code, 1, "{err}");
        let bad = program.value("bad").unwrap();
        let bad = if name == "MemManage" {
            0xE000_0000
        } else {
            bad
        };
        let handler = program.value("fault").unwrap();
        let why = format!("steps: {name} at {bad:#x}, and its handler stays at {handler:#x}");
        assert!(err.contains(&why), "{err}");
    }
    // A handler that comes back is no failure, and one for something else that stays is none.
    for (name, body) in [
        ("microbit-handled", "main: udf #0; done: b done; fault: ldr r0, =done; str r0, [sp, #24]; bx lr"),
        ("microbit-svc", "main: ldr r0, =0xe000e100; movs r1, #1; str r1, [r0]; udf #0; ldr r0, =0xe000e200; str r1, [r0]; done: b done; fault: ldr r0, [sp, #24]; adds r0, #2; str r0, [sp, #24]; bx lr"),
    ] {
        let (code, _, err) = run_of(name, body, &[]);
        assert_eq!(code, 0, "{err}");
    }
}

/// A processor that is locked up starts this chip again.
#[test]
fn a_program_that_starts_again() {
    let body =
        "main: ldr r0, =0x4000051c; ldr r1, [r0]; adds r1, #1; str r1, [r0]; cmp r1, #4; beq done
        cmp r1, #1; beq asks; bad: udf #0; fault: udf #1
        asks: ldr r0, =0xe000ed0c; ldr r1, =0x05fa0004; str r1, [r0]; wait: b wait; done: b done";
    let program = program(body);
    let [bad, fault] = ["bad", "fault"].map(|name| program.value(name).unwrap());
    let (code, _, err) = run_of("microbit-lockup", body, &[]);
    assert_eq!(code, 0, "{err}");
    assert!(err.contains("the chip started 4 times"), "{err}");
    let why = format!("locked up 2 times, which starts the chip again; the last time: HardFault at {bad:#x}, and then locked up at {fault:#x}");
    assert!(err.contains(&why), "{err}");
}

/// A processor can be locked up without a fault before: at a priority where none can come. What was before the last start does not count.
#[test]
fn a_lockup_without_a_fault() {
    let body =
        "main: ldr r0, =0x4000051c; ldr r1, [r0]; adds r1, #1; str r1, [r0]; cmp r1, #3; beq done
        cmp r1, #1; beq bad; cpsid f; last: udf #0; bad: udf #0; fault: udf #1; done: b done";
    let last = program(body).value("last").unwrap();
    let (code, _, err) = run_of("microbit-lockup-alone", body, &[]);
    assert_eq!(code, 0, "{err}");
    let why = format!(
        "locked up 2 times, which starts the chip again; the last time: locked up at {last:#x}"
    );
    assert!(err.contains(&why), "{err}");
}

/// The first two words are enough for the chip to begin, and a part without bytes needs no place: a linker writes one for the variables.
#[test]
fn a_file_with_little_in_it() {
    let begin = [0x2002_0000_u32.to_le_bytes(), 0x101_u32.to_le_bytes()].concat();
    let (code, _, err) = run(&file("microbit-little", &[(0, &begin)]), &["--steps=1000"]);
    assert_eq!(code, 3, "{err}");
    let bytes = program("main: b main").bytes;
    let (code, _, err) = run(
        &file("microbit-variables", &[(0, &bytes), (0x2000_0000, &[])]),
        &[],
    );
    assert_eq!(code, 0, "{err}");
}

#[test]
fn a_file_that_does_not_fit_is_refused() {
    let one: &[u8] = &[0; 8];
    for (parts, why) in [
        (vec![(0, one), (0x2000_0000, one)], "8 bytes at 0x20000000 lie outside the flash memory, 0x0 to 0x80000, and the user's settings, 0x10001000 to 0x10001308"),
        (vec![(0x7_FFFC, one)], "8 bytes at 0x7fffc lie outside"),
        (vec![(0x1000_1304, one)], "8 bytes at 0x10001304 lie outside"),
        (vec![(0, &one[..4])], "nothing for address 0, where the chip begins"),
        (vec![(0x1_9000, one)], "nothing for address 0"),
        (vec![], "no PT_LOAD segment"),
    ] {
        let (code, out, err) = run(&file("microbit-refused", &parts), &[]);
        assert_eq!((code, out.as_str()), (2, ""), "{err}");
        assert!(err.contains(why), "{err}");
    }
    let (code, _, err) = run(&file_for(243, "microbit-refused", &[(0, one)]), &[]);
    assert_eq!(code, 2);
    assert!(err.contains("not an Arm (EM_ARM) file"), "{err}");
    let (code, _, err) = run(Path::new("no-program"), &[]);
    assert_eq!(code, 2);
    assert!(err.contains("no-program: "), "{err}");
    for option in ["--serial-script=no-script", "--serial-live=no/such"] {
        let (code, _, err) = run_of("microbit-no-script", "main: b main", &[option]);
        assert_eq!(code, 2, "{err}");
        let name = option.split_once('=').unwrap().1;
        assert!(err.contains(&format!("{name}: ")), "{err}");
    }
}

#[test]
fn an_option_of_another_board_is_refused() {
    let program = file("microbit-options", &[(0, &program("main: b main").bytes)]);
    for (option, why) in [
        ("--save=x", "--save: microbit-v2-lab-v0 has none yet"),
        ("--resume=x", "--resume: microbit-v2-lab-v0 has none yet"),
        (
            "--restarts=1",
            "--restarts: microbit-v2-lab-v0 starts again by itself",
        ),
        ("--boot-rom=x", "--boot-rom: only pico-lab-v0 takes one"),
        ("--serial-rate=9600", "--serial-rate: only uno-r3-lab-v0"),
        ("--assembled", "not all parts of microbit-v2-lab-v0"),
    ] {
        let (code, _, err) = run(&program, &[option]);
        assert_eq!(code, 2, "{option}");
        assert!(err.contains(why), "{err}");
    }
    for (what, why) in [
        ("probe", "has no probes yet"),
        ("hardware", "has no description yet"),
    ] {
        let (code, _, err) = semulith(&["board", what, NAME]);
        assert_eq!(code, 2);
        assert!(err.contains(&format!("microbit-v2-lab-v0 {why}")), "{err}");
    }
}

/// Sends back what arrives, a character at a time, with an interrupt for each, and stays where it is meanwhile.
const ECHO: &str = "
        ldr r0, =0x20000100; str.w r0, [r2, #0x534]; str.w r0, [r2, #0x544]; movs r1, #1; str.w r1, [r2, #0x538]; str.w r1, [r2, #0x548]
        movs r1, #0x10; str.w r1, [r2, #0x304]; movs r1, #1 << 5; str.w r1, [r2, #0x200]
        ldr r0, =0xe000e100; movs r1, #4; str r1, [r0]; movs r7, #0; movs r1, #1; str r1, [r2]
asleep: b asleep
irq:    cbz r7, free; busy: ldr.w r3, [r2, #0x120]; cmp r3, #0; beq busy
free:   movs r7, #1; movs r3, #0; str.w r3, [r2, #0x110]; str.w r3, [r2, #0x120]; movs r1, #1; str r1, [r2, #8]; ldr.w r3, [r2, #0x110]; bx lr";

#[test]
fn a_person_or_a_script_types() {
    let body = format!("main: {BEGIN} {ECHO}");
    let (code, out, err) = run_of("microbit-echo", &body, &["--serial-input=abc"]);
    assert_eq!((code, out.as_str()), (0, "abc"), "{err}");
    // What the script still has to say keeps the board going, although its processor stays where it is.
    let script = scratch("microbit-script");
    std::fs::write(
        &script,
        "wait abc\ntype de\nat 100000\ntype g\nwait never\ntype f\n",
    )
    .unwrap();
    let script = format!("--serial-script={}", script.to_str().unwrap());
    let (code, out, err) = run(
        &scratch("microbit-echo"),
        &["--serial-input=abc", &script, "--steps=200000"],
    );
    assert_eq!((code, out.as_str()), (3, "abcde\rg\r"), "{err}");
    assert!(
        err.contains("; the last exception: interrupt 2 at "),
        "{err}"
    );
    assert!(err.contains("never"), "{err}");
    // Nobody can wake this one, whatever the script has.
    let deaf = "main: wfi; b main";
    let (code, _, err) = run_of("microbit-deaf", deaf, &[&script, "--serial-input=abc"]);
    assert_eq!(code, 0, "{err}");
    assert!(
        err.contains("characters of the serial input that never left: 3"),
        "{err}"
    );
}

/// A light that went off a tenth of a second ago is not in the picture any more.
#[test]
fn an_old_light_is_gone() {
    let body = "main: ldr r0, =0x50000000; ldr r1, =0x10200000; str.w r1, [r0, #0x518]; ldr r1, =1<<21; str.w r1, [r0, #0x508]; nop; nop; nop; nop; str.w r1, [r0, #0x50c]
        ldr r0, =0x40008000; movs r1, #1; ldr r2, =3200; str.w r2, [r0, #0x540]; movs r2, #3; str.w r2, [r0, #0x508]; movs r2, #9; str.w r2, [r0, #0x510]
        str.w r1, [r0, #0x200]; ldr r2, =1<<16; str.w r2, [r0, #0x304]; ldr r2, =0xe000e100; ldr r3, =1<<8; str r3, [r2]; str r1, [r0]
        asleep: wfi; b asleep
        irq: movs r2, #0; str.w r2, [r0, #0x140]; str r1, [r0, #4]; bx lr";
    let (code, _, err) = run_of("microbit-old-light", body, &[]);
    assert_eq!(code, 0, "{err}");
    let dark = " . . . . .\n".repeat(5);
    assert!(
        err.contains(&format!(
            "the board was on for 0.102 s\nwhat the lights showed last:\n{dark}"
        )),
        "{err}"
    );
}

/// Three rows one after the other, as every program for this board shows a picture, and the light of the microphone.
#[test]
fn what_the_lights_show_is_told() {
    let body = "main:
        ldr r0, =0x50000000; ldr r1, =0x90708800; str.w r1, [r0, #0x518]; ldr r1, =0x90000800; str.w r1, [r0, #0x508]
        ldr r1, =1<<21; ldr r2, =1<<28; bl shows; ldr r1, =1<<22; ldr r2, =1<<11; bl shows; ldr r1, =1<<15; ldr r2, =1<<31; bl shows
        ldr r1, =1<<20; str.w r1, [r0, #0x508]; done: b done
shows:  str.w r2, [r0, #0x50c]; str.w r1, [r0, #0x508]; movs r3, #100; waits: subs r3, #1; bne waits
        str.w r1, [r0, #0x50c]; str.w r2, [r0, #0x508]; bx lr";
    let (code, _, err) = run_of("microbit-lights", body, &[]);
    assert_eq!(code, 0, "{err}");
    let rows = " # . . . .\n . # . . .\n . . # . .\n . . . . .\n . . . . .\n";
    assert!(
        err.contains(&format!("what the lights showed last:\n{rows}")),
        "{err}"
    );
    assert!(
        err.contains("the light of the microphone went on 1 times, and is on"),
        "{err}"
    );
    let (_, _, err) = run_of("microbit-no-light", "main: b main", &[]);
    assert!(!err.contains("light"), "{err}");
}

/// What a person would not see at the real board is told, a line each.
#[test]
fn what_went_wrong_is_told() {
    let goes_on = "fault: ldr r5, [sp, #24]; adds r5, #2; str r5, [sp, #24]; bx lr";
    let body = format!("main: ldr r0, =0x40013000; ldr r1, [r0]; ldr r0, =0x60000000; ldr r1, [r0]; ldr r0, =0x40008444; ldr r1, [r0]
        ldr r0, =0x100; str r0, [r0]
        ldr r0, =0x40000908; movs r1, #2; str r1, [r0]; ldr r0, =0x20001000; ldr r1, [r0]
        ldr r0, =0x50000300; ldr r1, =0x100; str.w r1, [r0, #0x518]; movs r2, #3; pulls: subs r2, #1; bne pulls; str.w r1, [r0, #0x51c]; done: b done; {goes_on}");
    let (code, _, err) = run_of("microbit-nothing", &body, &["--serial-input=a"]);
    assert_eq!(code, 0, "{err}");
    for what in [
        "characters of the serial input that never left: 1",
        "a block of the chip that has no model: 1",
        "an address where nothing is: 1",
        "a device of the chip where it has no such register: 1",
        "that has no power: 1",
        "that did nothing: 1",
        "drove a pin to different levels: ",
    ] {
        assert!(err.contains(what), "{what}: {err}");
    }
    // A quarter of the rate. The terminal finds no end where one must be.
    let says = SAYS.replace(".asciz \"Hi!\\n\"", ".word 0");
    let slow =
        format!("main: {BEGIN} ldr r1, =0x0075c000; str.w r1, [r2, #0x524] {says} said: b said");
    let (_, out, err) = run_of("microbit-rate", &slow, &[]);
    assert_eq!(out, "");
    assert!(
        err.contains(
            "characters that the terminal could not read (the shortest level was a bit at "
        ),
        "{err}"
    );
}

/// How long the board was on, where a run can stop, and the deepest sleep.
#[test]
fn a_run_can_stop_in_several_ways() {
    let body = "main: ldr r0, =0x40008000; movs r1, #1; ldr r2, =2345; str.w r2, [r0, #0x540]; movs r2, #3; str.w r2, [r0, #0x508]; movs r2, #4; str.w r2, [r0, #0x510]
        str.w r1, [r0, #0x200]; ldr r2, =1<<16; str.w r2, [r0, #0x304]; ldr r2, =0xe000e100; ldr r3, =1<<8; str r3, [r2]; str r1, [r0]
        asleep: wfi; b asleep
        irq: movs r2, #0; str.w r2, [r0, #0x140]; str r1, [r0, #4]; here: ldr r0, =0x40000500; str r1, [r0]; bx lr";
    let (code, _, err) = run_of("microbit-time", body, &[]);
    assert_eq!(code, 0, "{err}");
    assert!(
        err.contains("steps: the chip is in its deepest sleep; pc = "),
        "{err}"
    );
    assert!(err.contains("the board was on for 0.002 s"), "{err}");
    let here = program(body).value("here").unwrap();
    let stop = format!("--stop-at={here:#x}");
    let (code, _, err) = run(&scratch("microbit-time"), &[&stop]);
    assert_eq!(code, 0, "{err}");
    assert!(
        err.contains(&format!("stopped at {here:#x}, after ")),
        "{err}"
    );
    assert!(
        err.contains(&format!("pc = {here:#x}, r0 = 0x40008000")),
        "{err}"
    );
    let steps = err.split_once(", after ").unwrap().1;
    let steps: u64 = steps.split(' ').next().unwrap().parse().unwrap();
    for (steps, is_there) in [(steps, true), (steps - 1, false)] {
        let (_, _, err) = run(&scratch("microbit-time"), &[&format!("--steps={steps}")]);
        assert_eq!(
            err.contains(&format!("pc = {here:#x}, ")),
            is_there,
            "{err}"
        );
    }
}

/// The radio in r0, with the settings of the original MicroPython and a buffer at 0x20000200. A packet goes out or comes in as soon as the radio
/// is ready, and then it turns itself off.
const RADIO: &str = "
        ldr r0, =0x40001000; ldr r5, =0x20000200; str.w r5, [r0, #0x504]; movs r1, #7; str.w r1, [r0, #0x508]
        movs r1, #8; str.w r1, [r0, #0x514]; ldr r1, =0x02040020; str.w r1, [r0, #0x518]; ldr r1, =0x75626974; str.w r1, [r0, #0x51c]
        movs r1, #1; str.w r1, [r0, #0x530]; movs r1, #2; str.w r1, [r0, #0x534]; ldr r1, =0x11021; str.w r1, [r0, #0x538]
        ldr r1, =0xffff; str.w r1, [r0, #0x53c]; movs r1, #0x18; str.w r1, [r0, #0x554]; movs r1, #3; str.w r1, [r0, #0x200]
";

/// Half a millisecond after the power has come on, `Hi!` and the end of the line go out.
const CALLS: &str = "
        ldr r1, =0x21694804; str r1, [r5]; movs r1, #10; str r1, [r5, #4]
        ldr r3, =10000; waits: subs r3, #1; bne waits
        movs r1, #1; str r1, [r0]
calls:  ldr.w r1, [r0, #0x110]; cmp r1, #0; beq calls
done:   b done";

/// The bytes of a packet that comes go to the terminal.
const TELLS: &str = "
        movs r1, #1; str r1, [r0, #4]
hears:  ldr.w r1, [r0, #0x110]; cmp r1, #0; beq hears
        adds r5, #1; str.w r5, [r2, #0x544]; movs r1, #4; str.w r1, [r2, #0x548]; movs r1, #1; str r1, [r2, #8]
tells:  ldr.w r1, [r2, #0x120]; cmp r1, #0; beq tells
done:   b done";

#[test]
fn two_boards_talk_by_radio() {
    let made = |name: &str, body: &str| {
        let body = format!("main: {BEGIN} {RADIO} {body}");
        file(name, &[(0, &program(&body).bytes)])
    };
    let [calls, tells] = [made("microbit-calls", CALLS), made("microbit-tells", TELLS)];
    let with = |other: &Path| format!("--by-radio={}", other.to_str().unwrap());
    let (code, out, err) = run(&calls, &[&with(&tells)]);
    assert_eq!((code, out.as_str()), (0, ""), "{err}");
    let (first, other) = err
        .split_once("the other board, with ")
        .expect("its part of the report");
    assert!(
        first.contains("ended after ") && first.contains("the board was on for 0.00"),
        "{err}"
    );
    assert!(other.contains("microbit-tells: pc = 0x"), "{err}");
    assert!(other.contains("\n  the board was on for 0.00"), "{err}");
    assert!(other.ends_with("\n  what it printed:\n  | Hi!\n"), "{err}");
    let (code, out, err) = run(&tells, &[&with(&calls)]);
    assert_eq!((code, out.as_str()), (0, "Hi!\n"), "{err}");
    assert!(
        !err.contains("what it printed") && !err.contains("crashed"),
        "{err}"
    );
    // Alone it waits for ever, and nothing can wake it.
    let (code, out, err) = run(&tells, &["--steps=20000"]);
    assert_eq!((code, out.as_str()), (3, ""), "{err}");
    assert!(!err.contains("the other board"), "{err}");
}

#[test]
fn what_happens_to_the_other_board_is_said() {
    let fails = file(
        "microbit-other-fails",
        &[(0, &program("main: udf #0").bytes)],
    );
    let quiet = file(
        "microbit-other-quiet",
        &[(0, &program("main: b main").bytes)],
    );
    let with = |other: &Path| format!("--by-radio={}", other.to_str().unwrap());
    let (code, _, err) = run(&quiet, &[&with(&fails)]);
    assert_eq!(code, 0, "{err}");
    assert!(err.contains("\n  it crashed: HardFault at 0x"), "{err}");
    let (code, _, err) = run(&fails, &[&with(&quiet)]);
    assert_eq!(code, 1, "{err}");
    assert!(!err.contains("it crashed"), "{err}");
    let (code, _, err) = run(&quiet, &["--by-radio=no-program"]);
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("no-program: "), "{err}");
    let (code, _, err) = semulith(&["board", "run", "x", "--by-radio=y", "--board=uno-r3-lab-v0"]);
    assert_eq!(code, 2, "{err}");
    assert!(
        err.contains("--by-radio: only microbit-v2-lab-v0 has a radio"),
        "{err}"
    );
}

/// The steps are those of the first board alone, and each board has its own lights.
#[test]
fn each_board_has_its_own_steps_and_lights() {
    let counts = program("main: movs r0, #0; counts: adds r0, #1; b counts");
    let counts = file("microbit-counts", &[(0, &counts.bytes)]);
    let shines = "main: ldr r0, =0x50000000; ldr r1, =0x10200000; str.w r1, [r0, #0x518]; ldr r1, =1<<21; str.w r1, [r0, #0x508]; done: b done";
    let shines = file("microbit-shines", &[(0, &program(shines).bytes)]);
    let end = |err: &str| {
        let line = err.lines().find(|line| line.starts_with("board run: "));
        line.expect("how it ended").to_owned()
    };
    let steps = "--steps=5000";
    let (code, _, alone) = run(&counts, &[steps]);
    assert_eq!(code, 3, "{alone}");
    let with = |other: &Path| format!("--by-radio={}", other.to_str().unwrap());
    let (code, _, err) = run(&counts, &[steps, &with(&shines)]);
    assert_eq!(code, 3, "{err}");
    assert_eq!(end(&err), end(&alone));
    let lights = "what the lights showed last:\n   # . . . .\n";
    let (first, other) = err.split_once("the other board, with ").expect("its part");
    assert!(!first.contains("lights") && other.contains(lights), "{err}");
    let (_, _, err) = run(&shines, &[steps, &with(&counts)]);
    let (first, other) = err.split_once("the other board, with ").expect("its part");
    assert!(
        first.contains("what the lights showed last:\n # . . . .\n") && !other.contains("lights"),
        "{err}"
    );
}

/// The first board sleeps for a tenth of a second. So long ago the other one had a light on, and that is not in its picture any more.
#[test]
fn an_old_light_of_the_other_board_is_gone() {
    let sleeps = "main: ldr r0, =0x40008000; movs r1, #1; ldr r2, =3200; str.w r2, [r0, #0x540]; movs r2, #3; str.w r2, [r0, #0x508]; movs r2, #9; str.w r2, [r0, #0x510]
        str.w r1, [r0, #0x200]; ldr r2, =1<<16; str.w r2, [r0, #0x304]; ldr r2, =0xe000e100; ldr r3, =1<<8; str r3, [r2]; str r1, [r0]
        asleep: wfi; b asleep
        irq: movs r2, #0; str.w r2, [r0, #0x140]; str r1, [r0, #4]; bx lr";
    let blinks = "main: ldr r0, =0x50000000; ldr r1, =0x10200000; str.w r1, [r0, #0x518]; ldr r1, =1<<21; str.w r1, [r0, #0x508]
        nop; nop; nop; nop; str.w r1, [r0, #0x50c]; asleep: wfi; b asleep";
    let blinks = file("microbit-blinks", &[(0, &program(blinks).bytes)]);
    let other = format!("--by-radio={}", blinks.to_str().unwrap());
    let (code, _, err) = run_of("microbit-long-sleep", sleeps, &[&other]);
    assert_eq!(code, 0, "{err}");
    let dark = "   . . . . .\n".repeat(5);
    assert!(
        err.ends_with(&format!(
            "  the board was on for 0.102 s\n  what the lights showed last:\n{dark}"
        )),
        "{err}"
    );
}

/// A file as the editors for the micro:bit write it, with a section for each version of the board.
#[test]
fn a_file_for_both_versions_of_the_board() {
    let one = program(&format!("main: {BEGIN} {SAYS} said: b said"));
    let one = hex(&[(0, &one.bytes)]);
    let digits = one.lines().filter(|line| line.get(7..9) == Some("00"));
    // The same bytes in lines of type 0D: their sum is 13 more, and so the checksum is 13 less.
    let ours: String = digits
        .map(|line| {
            let (rest, sum) = line.split_at(line.len() - 2);
            let sum = u8::from_str_radix(sum, 16).unwrap().wrapping_sub(0x0D);
            format!("{}0D{}{sum:02X}\n", &rest[..7], &rest[9..])
        })
        .collect();
    let other = ":020000040000FA\n:0400000A9900C0DEBB\n:0400000001020304F2\n:0000000BF5\n";
    let begins = ":020000040000FA\n:0400000A9903C0DEB8\n";
    let last = ":00000001FF\n";
    let path = scratch("microbit-both");
    std::fs::write(&path, format!("{other}{begins}{ours}:0000000BF5\n{last}")).unwrap();
    let (code, out, err) = run(&path, &[]);
    assert_eq!((code, out.as_str()), (0, "Hi!\n"), "{err}");
    std::fs::write(&path, format!("{other}{last}")).unwrap();
    let (code, _, err) = run(&path, &[]);
    assert_eq!(code, 2, "{err}");
    assert!(
        err.contains("line 5: the file has sections for other boards only"),
        "{err}"
    );
}

/// A program that writes four bytes into the memory of the board's second microcontroller, over its two wires, and shows them as a file.
const KEEPS: &str = "
main:   ldr r0, =0x50000000; movw r1, #0x600; str.w r1, [r0, #0x720]; str.w r1, [r0, #0x740]
        ldr r0, =0x40003000; movs r1, #8; str.w r1, [r0, #0x508]; movs r1, #16; str.w r1, [r0, #0x50c]
        ldr r1, =0x06400000; str.w r1, [r0, #0x524]; movs r1, #0x72; str.w r1, [r0, #0x588]; movs r1, #6; str.w r1, [r0, #0x500]
        ldr r5, =0x20000000; str.w r5, [r0, #0x544]
        ldr r1, =0x0000000b; str r1, [r5]; ldr r1, =0x04000000; str r1, [r5, #4]; ldr r1, =0x0a216948; str r1, [r5, #8]; movs r2, #12; bl sends
        ldr r1, =0x00000002; str r1, [r5]; movs r1, #4; str r1, [r5, #4]; movs r2, #5; bl sends
        ldr r1, =0x00000103; str r1, [r5]; movs r2, #2; bl sends
done:   b done
sends:  str.w r2, [r0, #0x548]; movs r3, #0; str.w r3, [r0, #0x104]; str.w r3, [r0, #0x160]; movs r1, #1; str r1, [r0, #8]
last:   ldr.w r3, [r0, #0x160]; cmp r3, #0; beq last
        str r1, [r0, #0x14]
stops:  ldr.w r3, [r0, #0x104]; cmp r3, #0; beq stops
        ldr r3, =20000
thinks: subs r3, #1; bne thinks
        bx lr
";

#[test]
fn what_a_program_keeps_can_be_saved() {
    let keeps = file("microbit-keeps", &[(0, &program(KEEPS).bytes)]);
    let saved = keeps.with_file_name("microbit-kept.bin");
    let to = format!("--save-data={}", saved.to_str().unwrap());
    let says = "a computer sees the file DATA.BIN with 4 bytes on the board";
    let (code, _, err) = run(&keeps, &[]);
    assert_eq!(code, 0, "{err}");
    assert!(err.ends_with(&format!("\n{says}\n")), "{err}");
    let (code, _, err) = run(&keeps, &[&to]);
    assert_eq!(code, 0, "{err}");
    let end = format!("\n{says}\nit is in {}\n", saved.display());
    assert!(err.ends_with(&end), "{err}");
    assert_eq!(std::fs::read(&saved).unwrap(), b"Hi!\n");
}

#[test]
fn nothing_is_saved_when_there_is_nothing() {
    let quiet = file(
        "microbit-keeps-nothing",
        &[(0, &program("main: b main").bytes)],
    );
    let saved = quiet.with_file_name("microbit-kept-nothing.bin");
    let to = format!("--save-data={}", saved.to_str().unwrap());
    let (code, _, err) = run(&quiet, &[&to]);
    assert_eq!(code, 0, "{err}");
    assert!(
        err.ends_with("\na computer sees no file with data on the board, so none was saved\n"),
        "{err}"
    );
    assert!(!saved.exists());
    let (code, _, err) = semulith(&[
        "board",
        "run",
        "x",
        "--save-data=y",
        "--board=uno-r3-lab-v0",
    ]);
    assert_eq!(code, 2, "{err}");
    assert!(
        err.contains("--save-data: only microbit-v2-lab-v0 shows a file to a computer"),
        "{err}"
    );
    // A place where no file can be.
    let keeps = file("microbit-keeps-nowhere", &[(0, &program(KEEPS).bytes)]);
    let nowhere = format!("--save-data={}/x", keeps.to_str().unwrap());
    let (code, _, err) = run(&keeps, &[&nowhere]);
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("microbit-keeps-nowhere/x: "), "{err}");
}

/// A program that turns on a light while button A is pressed, says `Hi!` when it is released, and then stays where it is.
#[test]
fn a_hand_can_press_a_button() {
    let body = format!(
        "main: {BEGIN} ldr r0, =0x50000000; movs r1, #0; str.w r1, [r0, #0x738]
        ldr r1, =0x10200000; str.w r1, [r0, #0x518]; ldr r7, =1<<14
up:     ldr.w r1, [r0, #0x510]; tst r1, r7; bne up
        ldr r1, =1<<21; str.w r1, [r0, #0x508]
down:   ldr.w r1, [r0, #0x510]; tst r1, r7; beq down
        {SAYS} said: b said"
    );
    let program = file("microbit-pressed", &[(0, &program(&body).bytes)]);
    let script = program.with_file_name("microbit-pressed.script");
    let how = format!("--serial-script={}", script.to_str().unwrap());
    std::fs::write(&script, "pause 2\npress a\npause 3\nrelease a\n").unwrap();
    let (code, out, err) = run(&program, &[&how]);
    assert_eq!((code, out.as_str()), (0, "Hi!\n"), "{err}");
    assert!(
        err.contains("what the lights showed last:\n # . . . .\n"),
        "{err}"
    );
    assert!(
        err.contains("the board was on for 0.005 s") && !err.contains("script"),
        "{err}"
    );
    // Nobody releases it.
    std::fs::write(&script, "press a\npause 1000000\nrelease a\n").unwrap();
    let (code, out, err) = run(&program, &[&how]);
    assert_eq!((code, out.as_str()), (3, ""), "{err}");
    assert!(
        err.ends_with(
            "\nthe script was still at `pause 1000000`, and 1 act(s) of a hand come after that\n"
        ),
        "{err}"
    );
    std::fs::write(&script, "press a\npress c\n").unwrap();
    let (code, _, err) = run(&program, &[&how]);
    assert_eq!(code, 2, "{err}");
    assert!(
        err.contains("line 2 is not ") && err.contains("`press PLACE`"),
        "{err}"
    );
}

/// A program that rests goes on when a hand comes, and one that nobody can wake has ended although the script is not at its end.
#[test]
fn a_board_that_rests_waits_for_the_hand() {
    let rests = file(
        "microbit-rests",
        &[(0, &program("main: wfi; b main").bytes)],
    );
    let script = rests.with_file_name("microbit-rests.script");
    std::fs::write(&script, "pause 20\npress b\npause 30\nrelease b\n").unwrap();
    let how = format!("--serial-script={}", script.to_str().unwrap());
    let (code, _, err) = run(&rests, &[&how]);
    assert_eq!(code, 0, "{err}");
    let time = err
        .split("the board was on for 0.")
        .nth(1)
        .expect("the time");
    let time: u32 = time[..3].parse().expect("a number");
    assert!((50..60).contains(&time), "{err}");
    assert!(!err.contains("script"), "{err}");
}
