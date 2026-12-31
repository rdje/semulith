//! `semulith board run --board=pico-2-lab-v0` from the outside (`MCU-RP2350.4`): programs for the Raspberry Pi Pico 2 and its RISC-V processors, written
//! with the project's assembler, with the header that the real board needs.
use super::pico::file_for;
use super::{scratch, semulith};
use semulith_core::asm::{assemble, Program};
use semulith_core::state_hazard3::ArchitecturalState;
use std::path::{Path, PathBuf};

const FLASH: u32 = 0x1000_0000;
const NAME: &str = "--board=pico-2-lab-v0";

/// The header, the crystal's clock for everything, all devices let go, and the serial port at 115,200 bits a second. S0 has its address.
const BEGIN: &str = "
        j     begin
        .balign 4
        .word 0xFFFFDED3, 0x11010142, 0x000001FF, 0, 0xAB123579
begin:  la    t0, fault
        csrw  mtvec, t0
        li    t0, 0x40020000; sw zero, (t0)
        li    t0, 0x40048000; li t1, 47; sw t1, 12(t0); li t1, 0xFABAA0; sw t1, (t0)
stable: lw    t1, 4(t0); bgez t1, stable
        li    t0, 0x40010000; li t1, 2; sw t1, 0x30(t0)
taken:  lw    t1, 0x38(t0); andi t1, t1, 4; beqz t1, taken
        sw    zero, 0x3C(t0)
first:  lw    t1, 0x44(t0); andi t1, t1, 1; beqz t1, first
        li    t1, 0x800; sw t1, 0x48(t0)
        li    s0, 0x40070000; li t1, 6; sw t1, 0x24(s0); li t1, 33; sw t1, 0x28(s0)
        li    t1, 0x70; sw t1, 0x2C(s0); li t1, 0x301; sw t1, 0x30(s0)
        li    t0, 0x40028000; li t1, 2; sw t1, 4(t0); sw t1, 12(t0)
        li    t0, 0x40038000; li t1, 0x56; sw t1, 4(t0); sw t1, 8(t0)
";

/// The program with its beginning. A handler that it does not have itself stays where it is.
fn image(program: &str) -> Program {
    let mut text = format!("{BEGIN}{program}\n");
    if !program.contains("fault:") {
        text += ".balign 4\nfault: j fault\n";
    }
    let hart = ArchitecturalState::zeroed_at(0);
    assemble(&hart, FLASH, &text).unwrap_or_else(|why| panic!("{why}"))
}

fn file(name: &str, parts: &[(u32, &[u8])]) -> PathBuf {
    let path = file_for(243, name, parts);
    let mut bytes = std::fs::read(&path).unwrap();
    // The other board's files begin at an odd address, as Arm has it.
    bytes[24..28].copy_from_slice(&FLASH.to_le_bytes());
    std::fs::write(&path, bytes).unwrap();
    path
}

fn run(program: &Path, how: &[&str]) -> (i32, String, String) {
    let mut args = vec!["board", "run", program.to_str().unwrap(), NAME];
    // So many steps are enough for all but the ones that say how many they need.
    args.push("--steps=300000");
    args.extend(how);
    semulith(&args)
}

fn run_of(name: &str, program: &str, how: &[&str]) -> (i32, String, String) {
    // As in real files, an area of the memory comes last, of which the file has nothing.
    run(
        &file(name, &[(FLASH, &image(program).bytes), (0x2000_0000, &[])]),
        how,
    )
}

/// The text at `text` goes to the serial port.
const SAYS: &str = "
        la    a3, text
next:   lbu   a1, (a3); beqz a1, said
full:   lw    a2, 0x18(s0); andi a2, a2, 0x20; bnez a2, full
        sw    a1, (s0); addi a3, a3, 1; j next
text:   .asciz \"Hi!\\n\"
        .balign 4
";

#[test]
fn a_program_says_something_and_ends() {
    for (name, last) in [
        ("pico-2-stays", "done: j done"),
        ("pico-2-waits", "done: wfi; j done"),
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
    }
}

/// An exception whose handler stays, one that comes again in its handler, and one from which a program goes on.
#[test]
fn a_program_that_fails() {
    let program = image("bad: .word 0");
    let [bad, handler] = ["bad", "fault"].map(|name| program.value(name).unwrap());
    let (code, _, err) = run_of("pico-2-fault", "bad: .word 0", &[]);
    assert_eq!(code, 1, "{err}");
    let why = format!("processor 0: illegal instruction at {bad:#x}, value 0x0, and its handler stays at {handler:#x}");
    assert!(err.contains(&why), "{err}");
    // As a program of the maker's library ends.
    let text = "bad: ebreak; .balign 4; fault: nop; again: ebreak";
    let program = image(text);
    let [bad, again] = ["bad", "again"].map(|name| program.value(name).unwrap());
    let (code, _, err) = run_of("pico-2-ends", text, &[]);
    assert_eq!(code, 1, "{err}");
    for what in [
        format!("processor 0: breakpoint at {bad:#x}, "),
        "(a program of the maker's library stays at one when it is over, and when it gives up)"
            .to_owned(),
        format!("and its handler never comes to an end: breakpoint at {again:#x}, "),
    ] {
        assert!(err.contains(&what), "{what}: {err}");
    }
    // The handler has a fault of its own, and goes back to where the first one was without an end of either.
    let text = "bad: ecall; .balign 4; fault: csrr t0, mcause; li t1, 3; beq t0, t1, round; ebreak; round: j bad";
    let bad = image(text).value("bad").unwrap();
    let (code, _, err) = run_of("pico-2-round", text, &[]);
    assert_eq!(code, 1, "{err}");
    let why = format!("and its handler never comes to an end: ecall from M at {bad:#x}, ");
    assert!(err.contains(&why), "{err}");
    // A fault in a handler, once, is none: the handler of the handler goes on behind it.
    let text = "bad: ecall; j done; .balign 4; fault: csrr t0, mepc; addi t0, t0, 4; la t1, inner; csrw mtvec, t1
        ebreak; csrw mepc, t0; mret; .balign 4; inner: csrr t1, mepc; addi t1, t1, 4; jr t1; done: j done";
    let (code, _, err) = run_of("pico-2-inner", text, &[]);
    assert_eq!(code, 0, "{err}");
    // A handler that comes back is no failure, however often it is called for. The last exception is told if the run ends early.
    let text = "li a0, 9; bad: ecall; addi a0, a0, -1; bnez a0, bad; done: j done
        .balign 4; fault: csrr t0, mepc; addi t0, t0, 4; csrw mepc, t0; mret";
    let (code, _, err) = run_of("pico-2-handled", text, &[]);
    assert_eq!(code, 0, "{err}");
    let bad = image(text).value("bad").unwrap();
    let (_, _, err) = run_of(
        "pico-2-handled",
        &text.replace("j done", "nop; j done"),
        &[],
    );
    let why = format!("the last exception: processor 0: ecall from M at {bad:#x}, ");
    assert!(err.contains(&why), "{err}");
}

/// The second processor fails, and the first one sleeps.
#[test]
fn the_second_processor_fails() {
    let text = "
        li    s1, 0xD0000000
        la    s2, words
        li    s3, 6
send:   lw    a0, (s2); sw a0, 0x54(s1)
back:   lw    a1, 0x50(s1); andi a1, a1, 1; beqz a1, back
        lw    a1, 0x58(s1); addi s2, s2, 4; addi s3, s3, -1; bnez s3, send
done:   wfi; j done
        .balign 4
words:  .word 0, 0, 1, fault, 0x20040000, other
other:  .word 0";
    let other = image(text).value("other").unwrap();
    let (code, _, err) = run_of("pico-2-other", text, &[]);
    assert_eq!(code, 1, "{err}");
    assert!(
        err.contains(&format!("processor 1: illegal instruction at {other:#x}, ")),
        "{err}"
    );
}

#[test]
fn a_file_that_the_board_does_not_start() {
    // A header for the Arm processors in a file for these ones.
    let arm = [0xFFFF_DED3, 0x1021_0142, 0x0000_01FF, 0, 0xAB12_3579_u32].map(u32::to_le_bytes);
    let (code, _, err) = run(&file("pico-2-arm", &[(FLASH, arm.as_flattened())]), &[]);
    assert_eq!(code, 1, "{err}");
    assert!(
        err.contains("the program is for the Arm processors of the chip, which have no model yet"),
        "{err}"
    );
    // And a file for them.
    let (code, _, err) = run(&file_for(40, "pico-2-arm-file", &[(FLASH, &[0; 4])]), &[]);
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("PICO_PLATFORM=rp2350-riscv"), "{err}");
}

/// Without a header the boot program looks in every way that it knows. That takes it long.
#[test]
fn a_program_without_its_header() {
    let mut program = image("done: j done").bytes;
    program[4..8].fill(0);
    let (code, _, err) = run(
        &file("pico-2-headless", &[(FLASH, &program)]),
        &["--steps=20000000"],
    );
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("the boot program has found nothing to start: no header for a program in the first 4096 bytes of the flash memory"), "{err}");
}

#[test]
fn a_file_that_does_not_fit_is_refused() {
    let one: &[u8] = &[0; 4];
    let end = FLASH + (4 << 20);
    for (parts, why) in [
        (
            vec![(FLASH, one), (0x2000_0000, one)],
            "4 bytes at 0x20000000 lie outside the flash memory, 0x10000000 to 0x10400000",
        ),
        (
            vec![(end - 4, &[0; 8][..])],
            "8 bytes at 0x103ffffc lie outside",
        ),
        (vec![], "no PT_LOAD segment"),
    ] {
        let (code, out, err) = run(&file("pico-2-refused", &parts), &[]);
        assert_eq!((code, out.as_str()), (2, ""), "{err}");
        assert!(err.contains(why), "{err}");
    }
    let (code, _, err) = run(Path::new("no-program"), &[]);
    assert_eq!(code, 2, "{err}");
}

/// Sends back what arrives, with an interrupt for each character, and sleeps meanwhile.
const ECHO: &str = "
        li    t1, 0x60; sw t1, 0x2C(s0); li t1, 0x10; sw t1, 0x38(s0)
        li    t1, 0x20002; csrw 0xBE0, t1; li t1, 0x800; csrw mie, t1; csrsi mstatus, 8
asleep: wfi; j asleep
        .balign 4
fault:  lw    t1, (s0); sw t1, (s0); mret";

#[test]
fn a_person_or_a_script_types() {
    let (code, out, err) = run_of("pico-2-echo", ECHO, &["--serial-input=abc"]);
    assert_eq!((code, out.as_str()), (0, "abc"), "{err}");
    // What the script still has to say keeps the board going, although it sleeps.
    let script = scratch("pico-2-script");
    std::fs::write(&script, "wait abc\ntype de\nwait never\ntype f\n").unwrap();
    let script = format!("--serial-script={}", script.to_str().unwrap());
    let (code, out, err) = run(
        &scratch("pico-2-echo"),
        &["--serial-input=abc", &script, "--steps=900000"],
    );
    assert_eq!((code, out.as_str()), (3, "abcde\r"), "{err}");
    assert!(err.contains("never"), "{err}");
    // Nobody can wake this one, whatever the script has.
    let (code, _, err) = run_of(
        "pico-2-deaf",
        "asleep: wfi; j asleep",
        &[&script, "--serial-input=abc"],
    );
    assert_eq!(code, 0, "{err}");
}

/// What a person would not see at the real board is told, a line each.
#[test]
fn what_went_wrong_is_told() {
    // Twice the rate.
    let text =
        format!("li t1, 3; sw t1, 0x24(s0); li t1, 0x70; sw t1, 0x2C(s0); {SAYS} said: j said");
    let (_, out, err) = run_of("pico-2-rate", &text, &[]);
    assert_ne!(out, "Hi!\n");
    assert!(
        err.contains(
            "characters that the terminal could not read (the shortest level was a bit at 214285"
        ),
        "{err}"
    );
    // DMA has no model, and nothing is at the other address. The handler goes on behind the instruction.
    let goes_on = ".balign 4; fault: csrr t2, mepc; addi t2, t2, 4; csrw mepc, t2; mret";
    let text = format!("li t1, 0x50000000; .balign 4; lw a1, 4(t1); li t1, 0x60000000; .balign 4; lw a1, 4(t1); done: j done; {goes_on}");
    let (code, _, err) = run_of("pico-2-nothing", &text, &[]);
    assert_eq!(code, 0, "{err}");
    for what in [
        "a block of the chip that has no model: 1",
        "an address where nothing is: 1",
    ] {
        assert!(err.contains(what), "{err}");
    }
    // The port is off, so nobody takes them.
    let (_, _, err) = run_of(
        "pico-2-off",
        "sw zero, 0x30(s0); done: j done",
        &["--serial-input=abc"],
    );
    assert!(
        err.contains("characters of the serial input that never left: "),
        "{err}"
    );
}

/// The light, the way a run can stop, and a chip that the watchdog starts again.
#[test]
fn a_run_tells_of_lights_and_starts() {
    let text = "
        li    t0, 0x40028000; li t1, 5; sw t1, 0xCC(t0)
        li    t0, 0x40038000; li t1, 0x56; sw t1, 0x68(t0)
        li    a0, 0xD0000000; li t1, 0x2000000
        sw    t1, 0x38(a0); sw t1, 0x18(a0); sw t1, 0x20(a0); sw t1, 0x18(a0)
here:   nop; nop
done:   j     done";
    let here = image(text).value("here").unwrap();
    let (code, _, err) = run_of("pico-2-light", text, &[&format!("--stop-at={here:#x}")]);
    assert_eq!(code, 0, "{err}");
    assert!(
        err.contains(&format!("stopped at {here:#x}, after ")),
        "{err}"
    );
    assert!(
        err.contains(&format!("pc = {here:#x}, a0 = 0xd0000000")),
        "{err}"
    );
    let (_, _, err) = run(&scratch("pico-2-light"), &[]);
    assert!(
        err.contains("the light went on 2 times, and is on"),
        "{err}"
    );
    // The watchdog begins everything again after a millisecond.
    let text = "li t0, 0x40018000; li t1, 0x1FFFFF3; sw t1, 8(t0)
        li    t0, 0x40108000; li t1, 12; sw t1, 0x34(t0); li t1, 1; sw t1, 0x30(t0)
        li    t0, 0x400D8000; li t1, 1000; sw t1, 4(t0); li t1, 0x40000000; sw t1, (t0)
loops:  j     loops";
    let (code, _, err) = run_of("pico-2-bites", text, &[]);
    assert_eq!(code, 3, "{err}");
    let times = err.split_once("the chip started ").expect(&err).1;
    let times: u32 = times.split(' ').next().unwrap().parse().unwrap();
    assert!(times > 2, "{err}");
}

/// A program can ask for the mode in which the real chip waits at its USB port.
#[test]
fn a_program_asks_for_the_usb_mode() {
    let text = "
        li    t0, 0x8000; lhu s1, 0x7DFA - 0x8000(t0)
        li    a0, 0x4252; li a1, 1; jalr s1
        mv    s1, a0; li a0, 2; li a1, 1; li a2, 0; li a3, 0; jalr s1
done:   j     done";
    let (code, _, err) = run_of("pico-2-usb", text, &[]);
    assert_eq!(code, 0, "{err}");
    assert!(
        err.contains("the boot program waits for a USB host, which this model does not have"),
        "{err}"
    );
    assert!(err.contains("the chip started 2 times"), "{err}");
}

#[test]
fn an_option_of_another_board_is_refused() {
    let program = file("pico-2-options", &[(FLASH, &image("done: j done").bytes)]);
    for (option, why) in [
        ("--save=x", "--save: pico-2-lab-v0 has none yet"),
        (
            "--restarts=1",
            "--restarts: pico-2-lab-v0 starts again by itself",
        ),
        ("--boot-rom=x", "--boot-rom: only pico-lab-v0 takes one"),
        ("--serial-rate=9600", "--serial-rate: only uno-r3-lab-v0"),
        ("--assembled", "not all parts of pico-2-lab-v0"),
    ] {
        let (code, _, err) = run(&program, &[option]);
        assert_eq!(code, 2, "{option}");
        assert!(err.contains(why), "{err}");
    }
}
