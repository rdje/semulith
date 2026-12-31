//! The Raspberry Pi Pico at a USB cable, from the outside (`MCU-RP2040.4`): a program of this project opens a serial port over USB, and the
//! computer that `--console=usb` puts at the cable finds it. And programs in the form in which a person drops them onto the board.
use super::pico::{file, image, run, run_of, FLASH};
use super::scratch;

/// 48 MHz for the bus and 60 MHz for the processors, which they take when the computer resets the bus: from then on they have to be the faster ones.
/// The controller is a device, and all that follows is done at its interrupt.
/// R4 has the program's own words, R5 and R7 the registers, and R6 the memory of the controller. The kinds of the next data of each line
/// are at R4 + 4 * line, and the new address at R4 + 0x7c.
const PORT: &str = "
        ldr  r0, =0x4002c000; movs r1, #100; ldr r2, =0x55000; bl pll
        ldr  r0, =0x40028000; movs r1, #75; ldr r2, =0x53000; bl pll
        ldr  r0, =0x40008000; ldr r1, =0x800; str r1, [r0, #0x54]
        ldr  r4, =0x20000000; ldr r5, =0x50110080; ldr r6, =0x50100000; ldr r7, =0x50110000
        movs r0, #0; movs r1, #0
empty:  str  r0, [r6, r1]; adds r1, #4; lsrs r2, r1, #12; beq empty
        movs r1, #0
own:    str  r0, [r4, r1]; adds r1, #4; cmp r1, #128; bne own
        movs r0, #9; str r0, [r7, #0x74]; movs r0, #0xc; str r0, [r7, #0x78]; movs r0, #1; str r0, [r7, #0x40]
        ldr  r0, =0x20000000; str r0, [r7, #0x4c]; ldr r0, =0x11010; str r0, [r5, #0x10]
        ldr  r0, =0xa8000180; str r0, [r6, #16]; str r0, [r6, #20]
        ldr  r0, =0xe000e100; movs r1, #32; str r1, [r0]
        ldr  r0, =0x5011204c; ldr r1, =0x10000; str r1, [r0]
sleeps: wfi; b sleeps
pll:    movs r3, #1; str r3, [r0]; str r1, [r0, #8]
        ldr  r1, =0x3004; adds r1, r1, r0; movs r3, #0x21; str r3, [r1]
locks:  ldr  r3, [r0]; asrs r3, r3, #31; beq locks
        str  r2, [r0, #12]; movs r3, #8; str r3, [r1]; bx lr
        .ltorg

irq:    push {lr}
        ldr  r0, [r5, #0x18]; lsls r1, r0, #19; bpl buffers
        ldr  r1, =0x80000; str r1, [r7, #0x50]; movs r1, #0; str r1, [r7]
        ldr  r2, =0x40008000; movs r1, #1; str r1, [r2, #0x3c]
buffers: ldr r0, [r5, #0x18]; lsls r1, r0, #27; bpl asked
        ldr  r0, [r7, #0x58]; str r0, [r7, #0x58]; push {r0}
        lsls r1, r0, #31; bpl coded
        ldr  r1, [r4, #0x7c]; cmp r1, #0; beq coded
        str  r1, [r7]; movs r1, #0; str r1, [r4, #0x7c]
coded:  ldr  r0, [sp]; lsls r1, r0, #30; bpl told
        ldrb r1, [r6, #1]; cmp r1, #0x20; bne told
        bl   nothing
told:   ldr  r0, [sp]; lsls r1, r0, #27; bpl heard
        movs r0, #20; movs r1, #64; bl give
heard:  pop  {r0}; lsls r1, r0, #26; bpl asked
        movs r1, #0x94; ldr r1, [r6, r1]; movs r0, #0x7f; ands r1, r0
        movs r0, #16; bl full
asked:  ldr  r0, [r5, #0x18]; lsls r1, r0, #15; bpl done
        ldr  r0, =0x20000; str r0, [r7, #0x50]
        ldr  r0, =0x2000; str r0, [r4]; str r0, [r4, #4]
        ldrb r0, [r6, #1]; ldrh r1, [r6, #2]
        cmp  r0, #6; beq tells
        cmp  r0, #0x20; beq takes
        cmp  r0, #5; bne lines
        str  r1, [r4, #0x7c]
lines:  push {r0}; bl nothing; pop {r0}
        cmp  r0, #0x22; bne done
        ldr  r1, greets; movs r0, #0xc0; lsls r0, r0, #1; str r1, [r6, r0]
        movs r0, #16; movs r1, #4; bl full
done:   pop  {pc}
takes:  movs r0, #4; movs r1, #64; bl give; pop {pc}
        .ltorg
        .balign 4, 0
greets: .ascii \"Hi!\\n\"

tells:  lsrs r0, r1, #8; lsls r1, r1, #24
        adr  r2, device; cmp r0, #1; beq copy
        adr  r2, parts; cmp r0, #2; beq copy
        adr  r2, words; cmp r1, #0; beq copy
        adr  r2, name
copy:   ldrb r1, [r2]; cmp r0, #2; bne whole
        ldrb r1, [r2, #2]
whole:  ldrh r0, [r6, #6]; cmp r0, r1; bhs fits
        movs r1, r0
fits:   ldr  r3, =0x50100100; push {r1}
more:   subs r1, #1; bmi copied
        ldrb r0, [r2, r1]; strb r0, [r3, r1]; b more
copied: pop  {r1}; movs r0, #0; bl full
        movs r0, #4; movs r1, #64; bl give; pop {pc}

nothing: movs r0, #0; movs r1, #0
full:   movs r2, #0x80; lsls r2, r2, #8; orrs r1, r2
give:   ldr  r2, [r4, r0]; orrs r1, r2
        ldr  r3, =0x2000; eors r2, r3; str r2, [r4, r0]
        adds r0, #0x80; str r1, [r6, r0]
        lsrs r3, r3, #3; orrs r1, r3; nop; nop; str r1, [r6, r0]; bx lr
        .ltorg

        .balign 4, 0
device: .byte 18, 1, 0, 2, 2, 0, 0, 64, 0x34, 0x12, 0x78, 0x56, 0, 1, 0, 1, 0, 1
        .balign 4, 0
parts:  .byte 9, 2, 58, 0, 2, 1, 0, 0x80, 50
        .byte 9, 4, 0, 0, 1, 2, 2, 0, 0,  5, 0x24, 0, 0x20, 1,  5, 0x24, 6, 0, 1,  7, 5, 0x81, 3, 8, 0, 16
        .byte 9, 4, 1, 0, 2, 10, 0, 0, 0,  7, 5, 2, 2, 64, 0, 0,  7, 5, 0x82, 2, 64, 0, 0
        .balign 4, 0
words:  .byte 4, 3, 9, 4
name:   .byte 10, 3, 0x45, 0, 0x63, 0, 0x68, 0, 0x6f, 0
        .balign 4, 0
";

const USB: &str = "--console=usb";
const LONG: &str = "--steps=12000000";

/// The computer finds the port, opens it, sees what the program says, and gets back what the user types.
#[test]
fn a_serial_port_over_usb() {
    let (code, out, err) = run_of(
        "pico-usb-port",
        PORT,
        &[USB, LONG, "--serial-input=one, two\n"],
    );
    assert_eq!((code, out.as_str()), (3, "Hi!\none, two\n"), "{err}");
    assert!(
        err.contains(
            "the computer at the USB cable found \"Echo\" (1234:5678), and its serial port is open"
        ),
        "{err}"
    );
    assert!(
        !err.contains("has no model") && !err.contains("never left") && !err.contains("E16"),
        "{err}"
    );
    // The clock of the processors stays at that of the crystal: here it works, and the report warns.
    let slow = PORT.replace("movs r1, #1; str r1, [r2, #0x3c]", "nop");
    assert_ne!(slow, PORT);
    let (_, out, err) = run_of("pico-usb-port-slow", &slow, &[USB, LONG]);
    assert_eq!(out, "Hi!\n", "{err}");
    assert!(
        err.contains("where the real chip may lose some (its known error RP2040-E16): "),
        "{err}"
    );
    // A user who waits for the greeting, and types then.
    let script = scratch("pico-usb-port.script");
    std::fs::write(&script, "wait Hi!\ntype three\nwait three\n").unwrap();
    let script = format!("--serial-script={}", script.to_str().unwrap());
    let (code, out, err) = run(&scratch("pico-usb-port"), &[USB, LONG, &script]);
    assert_eq!((code, out.as_str()), (3, "Hi!\nthree\r"), "{err}");
}

/// Without a computer the program waits, and the report says what the board wants.
#[test]
fn a_cable_without_a_computer() {
    for how in [&[LONG][..], &[LONG, "--console=uart"]] {
        let (code, out, err) = run_of("pico-alone", PORT, how);
        assert_eq!((code, out.as_str()), (0, ""), "{err}");
        assert!(err.contains("the program shows itself at the USB cable, where nobody is: --console=usb puts a computer there"), "{err}");
    }
}

/// The user is at one of two places. With a computer at the cable what is typed waits for a port over USB, and the serial port hears nothing of it.
#[test]
fn who_gets_the_keys() {
    // Each character that comes to the serial port turns the light on or off.
    let program = "
        ldr  r2, =0x400140cc; movs r1, #5; str r1, [r2]
        ldr  r3, =0xd0000000; ldr r1, =1<<25; str r1, [r3, #0x24]
hears:  ldr  r2, [r0, #0x18]; lsls r2, r2, #27; bmi hears
        ldr  r2, [r0]; str r1, [r3, #0x1c]; b hears";
    let how = ["--serial-input=abc", "--steps=300000"];
    let (_, _, err) = run_of("pico-keys", program, &how);
    assert!(
        err.contains("the light went on 2 times, and is on"),
        "{err}"
    );
    assert!(
        !err.contains("USB cable") && !err.contains("never left"),
        "{err}"
    );
    let (_, _, err) = run(&scratch("pico-keys"), &[&how[..], &[USB]].concat());
    assert!(!err.contains("the light"), "{err}");
    assert!(
        err.contains("characters of the serial input that never left: 3"),
        "{err}"
    );
    // This one sleeps until a character comes to its serial port. With the computer at the cable nobody types there, so it is over.
    let program = "
        movs r1, #0x60; str r1, [r0, #0x2c]; movs r1, #0x10; str r1, [r0, #0x38]
        ldr  r1, =0xe000e100; ldr r2, =1<<20; str r2, [r1]
asleep: wfi; b asleep";
    let script = scratch("pico-keys.script");
    std::fs::write(&script, "wait never\ntype f\n").unwrap();
    let script = format!("--serial-script={}", script.to_str().unwrap());
    for (console, due) in [("--console=uart", 3), (USB, 0)] {
        let (code, _, err) = run_of(
            "pico-sleeps",
            program,
            &[console, &script, "--steps=300000"],
        );
        assert_eq!(code, due, "{console}: {err}");
    }
}

/// What the computer says of a board that it can do nothing with.
#[test]
fn devices_that_a_computer_gives_up() {
    let look = |name: &str, program: &str| {
        let (_, out, err) = run_of(name, program, &[USB, LONG]);
        assert_eq!(out, "", "{err}");
        let line = err
            .lines()
            .find(|line| line.starts_with("the computer at the USB cable"));
        line.unwrap_or_else(|| panic!("{err}")).to_owned()
    };
    let given_up = "the computer at the USB cable has given the board up: ";
    assert_eq!(
        look("pico-no-usb", "done: b done"),
        "the computer at the USB cable has found nothing there"
    );
    // It hears, and never does anything about it.
    let deaf = PORT.replace(
        "asked:  ldr  r0, [r5, #0x18]; lsls r1, r0, #15; bpl done",
        "asked:  b forgets\nforgets: ldr r0, =0x20000; str r0, [r7, #0x50]; pop {pc}",
    );
    assert_ne!(deaf, PORT);
    assert_eq!(
        look("pico-deaf-usb", &deaf),
        "the computer at the USB cable is not through with it yet"
    );
    let wrong = PORT.replace("parts:  .byte 9, 2, 58", "parts:  .byte 9, 3, 58");
    assert_ne!(wrong, PORT);
    assert_eq!(
        look("pico-wrong-usb", &wrong),
        format!("{given_up}what it tells about itself does not fit together")
    );
}

/// The same program as a file that a person drops onto the board, in blocks of 256 bytes.
#[test]
fn a_program_in_a_uf2_file() {
    let blocks = |bytes: &[u8], base: u32, family: u32| -> Vec<u8> {
        let count = bytes.len().div_ceil(256) as u32;
        let mut all = Vec::new();
        for (n, part) in (0..).zip(bytes.chunks(256)) {
            let begin = all.len();
            for word in [
                0x0A32_4655,
                0x9E5D_5157,
                0x2000,
                base + 256 * n,
                256,
                n,
                count,
                family,
            ] {
                all.extend(u32::to_le_bytes(word));
            }
            all.extend(part);
            all.resize(begin + 508, 0);
            all.extend(0x0AB1_6F30_u32.to_le_bytes());
        }
        all
    };
    let says = "ldr r1, =0x21; str r1, [r0]; done: b done";
    let (bytes, _) = image(says);
    let (code, out, err) = run_of("pico-as-elf", says, &[]);
    assert_eq!((code, out.as_str()), (0, "!"), "{err}");
    let path = scratch("pico-as-uf2");
    let mine = 0xE48B_FF56;
    let mut both = blocks(&[0xEE; 700], 0x1000_0000, 0xE48B_FF59);
    both.extend(blocks(&bytes, FLASH, mine));
    std::fs::write(&path, &both).unwrap();
    let (code, out, same) = run(&path, &[]);
    assert_eq!((code, out.as_str(), same), (0, "!", err));
    for (file, why) in [
        (
            blocks(&bytes, FLASH, 7),
            "the UF2 file has no block for the RP2040",
        ),
        (
            blocks(&bytes, 0x2000_0000, mine),
            "256 bytes at 0x20000000 lie outside the flash memory, 0x10000000 to 0x10200000",
        ),
        (
            both[..both.len() - 512].to_vec(),
            "the program in the UF2 file should have",
        ),
        (
            both[..both.len() - 1].to_vec(),
            "of the UF2 file is not whole",
        ),
    ] {
        std::fs::write(&path, file).unwrap();
        let (code, out, err) = run(&path, &[]);
        assert_eq!((code, out.as_str()), (2, ""), "{err}");
        assert!(err.contains(why), "{err}");
    }
}

#[test]
fn which_consoles_there_are() {
    let program = file("pico-console", &[(FLASH, &image("done: b done").0)]);
    let (code, _, err) = run(&program, &["--console=screen"]);
    assert_eq!(code, 2);
    assert!(
        err.contains("--console: screen is neither uart nor usb"),
        "{err}"
    );
    let (code, _, err) = super::semulith(&[
        "board",
        "run",
        program.to_str().unwrap(),
        "--board=hifive1b-lab-v0",
        USB,
    ]);
    assert_eq!(code, 2);
    assert!(
        err.contains("--console: only pico-lab-v0 has more than one"),
        "{err}"
    );
}
