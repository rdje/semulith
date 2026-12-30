//! The pins, the serial ports, and the flash memory.
use super::*;
use crate::flash::Part as Memory;

/// A level that the outside drives at a pin from a time on.
fn driven(pin: u32, level: bool) -> Levels {
    Levels {
        driven: 1 << pin,
        pulled: 0,
        high: u32::from(level) << pin,
    }
}

/// UART0 at 115,200 from the crystal's clock (6.51 cycles for each pulse: 6 + 33/64), its pins, and a text.
const SERIAL: &str = "
        ldr  r0, =0x40034000        @ UART0
        movs r1, #6; str r1, [r0, #0x24]
        movs r1, #33; str r1, [r0, #0x28]
        movs r1, #0x70; str r1, [r0, #0x2c]
        ldr  r1, =0x301; str r1, [r0, #0x30]
        ldr  r1, =0x40014000        @ GPIO0_CTRL and GPIO1_CTRL
        movs r2, #2; str r2, [r1, #4]; str r2, [r1, #12]
";

#[test]
fn a_text_leaves_by_the_serial_port() {
    let mut bench = Bench::new(&format!(
        "main: {LET_GO} {FROM_CRYSTAL} {SERIAL}
        adr  r3, text
        next: ldrb r1, [r3]; cmp r1, #0; beq sent
        full: ldr r2, [r0, #0x18]; lsls r2, r2, #26; bmi full
        str  r1, [r0]; adds r3, #1; b next
        sent: ldr r2, [r0, #0x18]; lsls r2, r2, #28; bmi sent
        done: b done
        .balign 4, 0
        text: .asciz \"Hello from both sides of a wire, 40 characters.\\n\"
        .balign 4, 0"
    ));
    bench.until(0, "done").lasts(MS / 10);
    let heard = bench.outside.heard(0, 115_200);
    assert_eq!(heard, "Hello from both sides of a wire, 40 characters.\n");
    assert_eq!(bench.chip.rest.uarts[0].lost(), 0);
    // Nothing but this pin was driven by the chip.
    assert_eq!(bench.chip.levels().driven, 1);
}

/// What comes in at pin 1 goes out again at pin 0, by an interrupt for each character.
#[test]
fn a_text_comes_in() {
    let mut bench = Bench::new(&format!(
        "main: {LET_GO} {FROM_CRYSTAL} {SERIAL}
        movs r1, #0x60; str r1, [r0, #0x2c]; movs r1, #0x10; str r1, [r0, #0x38]
        ldr r2, =0xe000e100; ldr r1, =1<<20; str r1, [r2]
        ready: wfi; b ready
        irq: ldr r1, [r0]; adds r1, #1; str r1, [r0]; bx lr"
    ));
    // Before the port is ready the line is high.
    let bit = 1_000_000_000_000 / 115_200;
    let mut at = 20 * MS;
    bench.outside.plan.push((0, driven(1, true)));
    for byte in b"HAL" {
        let frame = 1 << 9 | u32::from(*byte) << 1;
        for n in 0..10 {
            let level = frame >> n & 1 != 0;
            bench.outside.plan.push((at, driven(1, level)));
            at += bit;
        }
        at += 3 * bit;
    }
    bench.until(0, "ready").lasts(25 * MS);
    assert_eq!(bench.outside.heard(0, 115_200), "IBM");
}

/// The port has the crystal's clock while the processors have that of the PLL. A read of the flash memory that takes 500 cycles does not
/// hold it up.
#[test]
fn a_port_with_its_own_clock() {
    let mut bench = Bench::new(&format!(
        "main: {LET_GO} {FROM_CRYSTAL} {FROM_FLASH} {SERIAL}
        movs r1, #1; str r1, [r0, #0x24]; movs r1, #0; str r1, [r0, #0x28]; movs r1, #0x70; str r1, [r0, #0x2c]
        ldr  r1, =0x40008048; ldr r2, =0x880; str r2, [r1]
        ldr  r3, =0x13000000; adr r4, text
        next: ldrb r1, [r4]; cmp r1, #0; beq sent; str r1, [r0]; ldr r2, [r3]; ldr r2, [r3]; ldr r2, [r3]; ldr r2, [r3]
        adds r4, #1; b next
        sent: ldr r2, [r0, #0x18]; lsls r2, r2, #28; bmi sent
        b done
        .balign 4, 0
        text: .asciz \"UPSIDE\"
        .balign 4, 0
        done: b done
        .ltorg"
    ));
    bench.until(0, "done").lasts(MS / 10);
    assert_eq!(bench.outside.heard(0, 750_000), "UPSIDE");
}

#[test]
fn the_clock_of_the_port_is_not_that_of_the_processors() {
    let mut bench = Bench::new(&format!(
        "main: {LET_GO} {FROM_CRYSTAL} {SERIAL} movs r1, #0x55; str r1, [r0]; done: b done"
    ));
    bench.until(0, "done");
    // The system goes on with the ring, whose clock is slower, and the port keeps the crystal.
    bench.write(0x4000_8048, 0x880);
    bench.write(0x4000_803C, 1 << 5 | 1);
    bench.lasts(MS);
    assert_ne!(
        bench.chip.frequency(Clock::Sys),
        bench.chip.frequency(Clock::Peri)
    );
    bench.write(0x4003_4000, 0x4B);
    bench.lasts(MS);
    assert_eq!(bench.outside.heard(0, 115_200), "UK");
}

/// The second port with its flow control: it sends when the other side is ready, and says when it is ready itself.
#[test]
fn the_second_port_waits_for_its_neighbour() {
    let mut bench = Bench::new(&format!(
        "main: {LET_GO} {FROM_CRYSTAL}
        ldr r0, =0x40038000; movs r1, #1; str r1, [r0, #0x24]; movs r1, #0x70; str r1, [r0, #0x2c]
        ldr r1, =0xc301; str r1, [r0, #0x30]
        ldr r1, =0x40014020; movs r2, #2; str r2, [r1, #4]; str r2, [r1, #0x14]; str r2, [r1, #0x1c]  @ pins 4, 6, 7
        movs r1, #0x41; str r1, [r0]
        done: b done"
    ));
    bench.outside.plan.push((0, driven(6, true)));
    bench.until(0, "done").lasts(MS / 10);
    assert_eq!(bench.outside.heard(4, 750_000), "");
    // RTS is low at pin 7: this side is ready.
    assert_eq!(
        (
            bench.chip.levels().driven,
            bench.chip.levels().high >> 7 & 1
        ),
        (0x90, 0)
    );
    bench
        .outside
        .plan
        .push((bench.outside.time, driven(6, false)));
    bench.lasts(MS / 10);
    assert_eq!(bench.outside.heard(4, 750_000), "A");
}

/// A program drives a pin, which is wired to another one, and sees the level two cycles later, or at once if it has asked for that.
#[test]
fn a_level_takes_two_cycles_to_be_seen() {
    let program = |bypassed: u32| {
        format!(
            "main: {LET_GO}
        ldr r0, =0x40004000; ldr r1, ={bypassed}; str r1, [r0, #0xc]
        ldr r0, =0x40014000; movs r1, #5; str r1, [r0, #0x14]; str r1, [r0, #0x1c]    @ pins 2 and 3 for SIO
        ldr r0, =0xd0000000; movs r1, #4; str r1, [r0, #0x24]                         @ pin 2 is an output
        nop; nop; nop; nop
        str r1, [r0, #0x14]
        ldr r2, [r0, #4]; ldr r3, [r0, #4]; ldr r4, [r0, #4]; ldr r5, [r0, #4]
        done: b done"
        )
    };
    for (bypassed, wanted) in [
        (0, [0, 0, 0xC, 0xC]),
        (0xC, [0xC; 4]),
        (8, [8, 8, 0xC, 0xC]),
    ] {
        let mut bench = Bench::new(&program(bypassed));
        bench.outside.wires.push((2, 3));
        bench.until(0, "done");
        let seen = [2, 3, 4, 5].map(|n| bench.r(n) & 0xC);
        assert_eq!(seen, wanted, "{bypassed:#x}");
        assert_eq!(bench.chip.levels().driven, 4);
        assert_eq!(bench.chip.levels().high & 0xC, 0xC);
    }
}

/// An edge at a pin interrupts the processor that has asked for it. A pull of the pad and one outside give a level too.
#[test]
fn an_edge_at_a_pin() {
    let mut bench = Bench::new(&format!(
        "main: {LET_GO}
        ldr r0, =0x40014100; movs r1, #8; str r1, [r0]                @ PROC0_INTE0: pin 0, rising
        ldr r0, =0xe000e100; ldr r1, =1<<13; str r1, [r0]
        movs r6, #0
        ready: wfi; b ready
        irq: ldr r2, =0x400140f0; movs r1, #8; str r1, [r2]; adds r6, #1; bx lr"
    ));
    bench.until(0, "ready");
    for (time, level) in [(1, true), (2, false), (3, true), (4, true), (5, false)] {
        let at = bench.outside.time + time * 100_000_000;
        bench.outside.plan.push((at, driven(0, level)));
    }
    bench.lasts(MS);
    assert_eq!(bench.r(6), 2);
    // The pads pull down after a reset. A resistor outside is stronger than they are.
    assert_eq!(bench.chip.levels().high, 0);
    let pulled = Levels {
        driven: 0,
        pulled: 6,
        high: 4,
    };
    bench.outside.plan.push((bench.outside.time, pulled));
    bench.lasts(MS / 100);
    assert_eq!(bench.chip.levels().high, 4);
    assert_eq!(bench.r(6), 2);
}

/// The oscillators stand until a pin moves, and time goes on without them.
#[test]
fn asleep_until_a_pin_wakes_it() {
    let mut bench = Bench::new(&format!(
        "main: {LET_GO} {FROM_CRYSTAL}
        ldr r0, =0x40060000; ldr r1, =0xd1eaa0; str r1, [r0]          @ the ring stands
        ldr r0, =0x40014160; ldr r1, =1<<23; str r1, [r0]             @ DORMANT_WAKE_INTE0: pin 5, rising
        ldr r0, =0x40024000; ldr r1, =0x636f6d61; movs r7, #1; asleep: str r1, [r0, #8]
        nop; movs r7, #2; done: b done"
    ));
    bench.until(0, "asleep").lasts(MS);
    assert_eq!(bench.r(7), 1);
    assert_eq!(bench.chip.frequency(Clock::Sys), None);
    let time = bench.outside.time;
    bench.lasts(5 * MS);
    assert_eq!((bench.r(7), bench.outside.time), (1, time + 5 * MS));
    // What is left of an instruction stays, and none begins.
    bench.chip.cores[1].left = 1000;
    bench.lasts(MS);
    assert_eq!(bench.chip.cores[1].left, 1000);
    bench.chip.cores[1].left = 0;
    assert_eq!(bench.step(), None);
    let time = bench.outside.time - 5 * MS;
    bench
        .outside
        .plan
        .push((bench.outside.time, driven(5, true)));
    bench.until(0, "done");
    // The crystal needs its time again: 47 times 256 cycles.
    let late = bench.outside.time - time - 5 * MS;
    assert!((1_000_000_000..1_010_000_000).contains(&late), "{late}");
    assert_eq!(bench.chip.frequency(Clock::Sys), Some(CRYSTAL));
}

/// The ring stands until a pin moves, and is there again at once.
#[test]
fn a_pin_wakes_the_ring() {
    let mut bench = Bench::new(&format!(
        "main: {LET_GO}
        ldr r0, =0x40014160; ldr r1, =1<<23; str r1, [r0]             @ pin 5, rising
        ldr r0, =0x40060000; ldr r1, =0x636f6d61; movs r7, #1; asleep: str r1, [r0, #0xc]
        nop; movs r7, #2; done: b done"
    ));
    bench.until(0, "asleep").lasts(MS);
    assert_eq!((bench.r(7), bench.chip.frequency(Clock::Sys)), (1, None));
    bench
        .outside
        .plan
        .push((bench.outside.time, driven(5, true)));
    bench.lasts(MS / 100);
    assert_eq!(
        (bench.r(7), bench.chip.frequency(Clock::Sys)),
        (2, Some(SLOW))
    );
}

/// Three who want a pin: a driver is stronger than a resistor, and a resistor outside than that of the pad.
#[test]
fn who_makes_the_level() {
    let mut bench = Bench::new(&format!(
        "main: {LET_GO}
        ldr r0, =0x40014014; movs r1, #5; str r1, [r0]; ldr r0, =0xd0000000; movs r1, #4; str r1, [r0, #0x24]
        done: b done"
    ));
    bench.until(0, "done");
    let pulled = Levels {
        driven: 0,
        pulled: 4,
        high: 4,
    };
    for (outside, high, is_fought_over) in [
        (pulled, 0, false),
        (driven(2, true), 4, true),
        (driven(2, false), 0, false),
    ] {
        bench.outside.plan.push((bench.outside.time, outside));
        bench.lasts(2_000_000);
        assert_eq!(
            bench.chip.rest.pads[0].is_fought_over(2),
            is_fought_over,
            "{outside:?}"
        );
        assert_eq!(bench.chip.levels().high & 4 != 0, high != 0, "{outside:?}");
    }
}

/// The interface for reads over one line with the command 03h, as the boot program sets it for the second stage, and the pins for it.
const FROM_FLASH: &str = "
        ldr  r0, =0x40018000        @ IO_QSPI
        movs r1, #0
        str  r1, [r0, #4]; str r1, [r0, #12]; str r1, [r0, #20]; str r1, [r0, #28]; str r1, [r0, #36]; str r1, [r0, #44]
        ldr  r0, =0x18000000        @ SSI
        str  r1, [r0, #8]
        movs r1, #4; str r1, [r0, #0x14]
        ldr  r1, =0x1f0300; str r1, [r0]
        movs r1, #0; str r1, [r0, #4]
        ldr  r1, =0x03000218; ldr r2, =0x180000f4; str r1, [r2]
        movs r1, #1; str r1, [r0, #0x10]
        str  r1, [r0, #8]
";

fn image(text: &str) -> Vec<u8> {
    let program = assemble(0x1000_0000, text).unwrap_or_else(|refused| panic!("{refused}"));
    program.bytes
}

/// A program in the flash memory, which runs through the cache.
#[test]
fn a_program_in_the_flash_memory() {
    let mut bench = Bench::new(&format!(
        "main: {LET_GO} {FROM_CRYSTAL} {FROM_FLASH}
        ldr r5, =0x10000101; blx r5; back: nop
        movs r1, #0; ldr r0, =0x14000000; str r1, [r0]; ldr r5, =0x10000101; blx r5; done: b done"
    ));
    let code = "
        .space 0x100
        movs r0, #0; movs r1, #100
        more: adds r0, r0, r1; subs r1, #1; bne more
        ldr r2, =0xcafe0001; ldr r3, =0x13000100; ldr r3, [r3]
        bx lr";
    assert!(bench.outside.flash.put(0, &image(code)));
    bench.until(0, "back");
    let first = bench.chip.processor(0).cycles();
    assert_eq!(
        (bench.r(0), bench.r(2), bench.r(3)),
        (5050, 0xCAFE_0001, 0x2164_2000)
    );
    bench.until(0, "done");
    assert_eq!((bench.r(0), bench.r(2)), (5050, 0xCAFE_0001));
    // Without the cache every fetch goes to the memory: 32 bits of command and address, 32 of data, 4 cycles for each bit.
    let notes = bench.outside.flash.notes();
    assert_eq!((notes.out_of_form, notes.unknown), (0, 0));
    let slow = bench.chip.processor(0).cycles() - first;
    assert!(slow > 100 * 2 * 64 * 4 / 2, "{slow}");
    assert_eq!(bench.chip.notes(), Notes::default());
}

/// The cycles of one read from the flash memory, and that the second processor waits for it too.
#[test]
fn how_long_the_flash_memory_takes() {
    let mut bench = Bench::new(&format!("main: {LET_GO} {FROM_FLASH} done: b done"));
    assert!(bench.outside.flash.put(0x20, &[1, 2, 3, 4, 5, 6, 7, 8]));
    let load = |addr| Request::Load {
        width: AccessWidth::W,
        addr,
    };
    // The cache clears itself after a reset, which takes 1025 cycles.
    bench.until(0, "done");
    let (_, early) = bench.access(1, load(0x1000_0020));
    assert!((900..1025 + 2 * 65 * 4).contains(&early), "{early}");
    bench.lasts(400_000_000);
    bench.write(0x1400_0004, 1);
    bench.lasts(400_000_000);
    // 65 clocks of 4 cycles for each word, and two words for a line.
    let (answer, first) = bench.access(0, load(0x1000_0020));
    assert_eq!(answer, Ok(0x0403_0201));
    assert!((2 * 65 * 4..2 * 65 * 4 + 8).contains(&first), "{first}");
    // The other processor asks at the same time and finds the word in the cache, once that is free.
    let (answer, second) = bench.access(1, load(0x1000_0024));
    assert_eq!((answer, second), (Ok(0x0807_0605), first));
    bench.lasts(200_000_000);
    assert_eq!(bench.access(1, load(0x1000_0024)), (Ok(0x0807_0605), 1));
    // Two reads in one instruction: the second one begins when the first one has ended.
    let mut held = None;
    let mut bus = OnBus::new(&mut bench.chip.rest, &mut bench.outside, 0, &mut held);
    assert_eq!(
        bus.request(load(0x1300_0020)),
        Ok(Response::Load(0x0403_0201))
    );
    let one = bus.cycles(0);
    assert_eq!(
        bus.request(load(0x1300_0024)),
        Ok(Response::Load(0x0807_0605))
    );
    assert!(
        (2 * one - 8..=2 * one).contains(&bus.cycles(0)),
        "{one} {}",
        bus.cycles(0)
    );
}

/// Without the interface a read has no answer, and a write is refused if the program wants it so.
#[test]
fn a_read_without_an_answer() {
    let mut bench = Bench::new("main: b main");
    bench.until(0, "main");
    let load = Request::Load {
        width: AccessWidth::W,
        addr: 0x1000_0000,
    };
    assert_eq!(bench.access(0, load).0, Err(Failure::AccessFault));
    assert_eq!(bench.chip.notes().unanswered, 1);
    let store = |addr| Request::Store {
        width: AccessWidth::W,
        addr,
        data: 0,
    };
    assert_eq!(
        bench.access(0, store(0x1300_0000)).0,
        Err(Failure::AccessFault)
    );
    assert_eq!(bench.access(0, store(0x1000_0000)).0, Ok(0));
    assert_eq!(bench.chip.notes().unanswered, 1);
    // The memory of the cache, once it is not used as a cache.
    assert_eq!(
        bench.access(0, store(0x1500_0000)).0,
        Err(Failure::AccessFault)
    );
    bench.write(0x1400_0000, 0);
    let bytes = Request::Store {
        width: AccessWidth::H,
        addr: 0x1500_0002,
        data: 0xBEEF,
    };
    assert_eq!(bench.access(0, bytes).0, Ok(0));
    bench.lasts(1_000_000);
    let half = Request::Load {
        width: AccessWidth::H,
        addr: 0x1500_0002,
    };
    assert_eq!(bench.access(0, half).0, Ok(0xBEEF));
    let byte = Request::Load {
        width: AccessWidth::B,
        addr: 0x1500_0002,
    };
    assert_eq!(bench.access(0, byte).0, Ok(0xEF));
}

/// While a processor waits thousands of cycles for a word from a slow flash memory, the serial port sends bit after bit.
#[test]
fn a_long_wait_holds_nothing_up() {
    let mut bench = Bench::new(&format!(
        "main: {LET_GO} {FROM_CRYSTAL} {FROM_FLASH}
        ldr  r0, =0x40010004; ldr r1, =1<<16; str r1, [r0]      @ nobody else makes steps meanwhile
        ldr  r0, =0x18000000; movs r1, #0; str r1, [r0, #8]; movs r1, #64; str r1, [r0, #0x14]; movs r1, #1; str r1, [r0, #8]
        {SERIAL}
        ldr  r2, =0x13000000; movs r1, #0x55; str r1, [r0]; movs r1, #0x48; str r1, [r0]
        reads: ldr r3, [r2]; ldr r3, [r2, #4]; ldr r3, [r2, #8]
        done: b done"
    ));
    let start = bench.until(0, "reads").outside.time;
    let end = bench.until(0, "done").outside.time;
    assert!(end - start > MS / 2, "{}", end - start);
    bench.lasts(MS);
    assert_eq!(bench.outside.heard(0, 115_200), "UH");
}

/// Frames of a program for the flash memory, and what they say.
fn say(bench: &mut Bench, sent: &[u8]) -> Vec<u8> {
    for byte in sent {
        bench.write(0x1800_0060, (*byte).into());
        bench.lasts(100_000_000);
    }
    sent.iter().map(|_| bench.read(0x1800_0060) as u8).collect()
}

/// The interface with frames of eight bits, sent as a program writes them, and the select pin in the hands of the program.
fn by_hand() -> Bench {
    let mut bench = Bench::new(&format!("main: {LET_GO} {FROM_FLASH} done: b done"));
    bench.outside.flash = Flash::of(Memory {
        size: 2 << 20,
        goes_on: true,
        has_second_status: true,
    });
    assert!(bench.outside.flash.put(0x123, &[0x5A, 0xA5]));
    bench.until(0, "done");
    for (addr, value) in [(0x1800_0008, 0), (0x1800_0000, 7 << 16), (0x1800_0008, 1)] {
        bench.write(addr, value);
    }
    bench
}

const DESELECTED: u32 = 3 << 8;
const SELECTED: u32 = 2 << 8;

/// The select pin is forced, so that several frames are one command.
#[test]
fn a_command_of_several_frames() {
    let mut bench = by_hand();
    bench.write(SS_CTRL, SELECTED);
    bench.lasts(1_000_000);
    let heard = say(&mut bench, &[3, 0, 1, 0x23, 0, 0]);
    assert_eq!(heard[4..], [0x5A, 0xA5]);
    bench.write(SS_CTRL, DESELECTED);
    bench.lasts(1_000_000);
    // While it is deselected it hears nothing, and nothing comes from it.
    let heard = say(&mut bench, &[3, 0]);
    assert_eq!(heard, [0xFF, 0xFF]);
    // Eight ones are no command that it could miss, and 77h is one that it does not have.
    for (byte, unknown) in [(0xFF, 0), (0x77, 1)] {
        for level in [SELECTED, DESELECTED] {
            bench.write(SS_CTRL, level);
            bench.lasts(1_000_000);
            say(&mut bench, &[byte]);
        }
        assert_eq!(bench.outside.flash.notes().unknown, unknown);
    }
    // Pin by pin: without its clock the memory hears nothing, and with a turned line it hears the complement.
    bench.write(0x4001_8004, 0x1F);
    say(&mut bench, &[1, 2, 3]);
    assert_eq!(bench.chip.notes().silent, 3);
    bench.write(0x4001_8004, 0);
    bench.write(0x4001_8014, 1 << 8);
    bench.write(SS_CTRL, SELECTED);
    bench.lasts(1_000_000);
    let heard = say(&mut bench, &[!3, !0, !1, !0x23, 0, 0]);
    assert_eq!(heard[4..], [0x5A, 0xA5]);
    // The answer through a turned input, and through one that is off.
    bench.write(0x4001_801C, 1 << 16);
    assert_eq!(
        say(&mut bench, &[0]),
        [0],
        "the memory is at its end of what was written"
    );
    // Without its function the pin brings nothing either.
    bench.write(0x4001_801C, 0x1F);
    assert_eq!(say(&mut bench, &[0]), [0]);
    bench.write(0x4001_801C, 0);
    assert_eq!(say(&mut bench, &[0]), [0xFF]);
    bench.write(0x4002_000C, 0x12);
    assert_eq!(say(&mut bench, &[0]), [0]);
    assert_eq!(bench.chip.notes().silent, 3);
}

/// The way out of reads without a command, as §2.8.1.2 describes it: with the outputs of the pads off, their pulls make the levels.
#[test]
fn the_end_of_reads_without_a_command() {
    let mut bench = by_hand();
    // A read over four lines whose mode bits say that the next one has no command.
    for (addr, value) in [
        (0x1800_0008, 0),
        (0x1800_0000, 2 << 21 | 31 << 16 | 3 << 8),
        (0x1800_0004, 0),
        (0x1800_00F4, 4 << 11 | 2 << 8 | 8 << 2 | 1),
        (0x1800_0010, 1),
        (0x1800_0008, 1),
    ] {
        bench.write(addr, value);
    }
    bench.write(0x1800_0060, 0xEB);
    bench.write(0x1800_0060, 0x0001_23A0);
    bench.lasts(100_000_000);
    assert_eq!(bench.outside.flash.notes().out_of_form, 0);
    bench.read(0x1800_0060);
    // Now it waits for an address. A command over one line is not understood.
    for (addr, value) in [
        (0x1800_0008, 0),
        (0x1800_0000, 7 << 16),
        (0x1800_0004, 0),
        (0x1800_0008, 1),
    ] {
        bench.write(addr, value);
    }
    let read = |bench: &mut Bench| {
        bench.write(SS_CTRL, SELECTED);
        bench.lasts(1_000_000);
        let heard = say(bench, &[3, 0, 1, 0x23, 0, 0]);
        bench.write(SS_CTRL, DESELECTED);
        bench.lasts(1_000_000);
        [heard[4], heard[5]]
    };
    assert_ne!(read(&mut bench), [0x5A, 0xA5]);
    // Every data pad has its output off and pulls up, and 32 clocks pass while the memory is selected.
    let pads = [0x4002_0008, 0x4002_000C, 0x4002_0010, 0x4002_0014];
    for pad in pads {
        bench.write(pad, 0xD8);
    }
    bench.write(SS_CTRL, SELECTED);
    bench.lasts(1_000_000);
    say(&mut bench, &[0, 0, 0, 0]);
    bench.write(SS_CTRL, DESELECTED);
    for pad in pads {
        bench.write(pad, 0x52);
    }
    bench.lasts(1_000_000);
    assert_eq!(read(&mut bench), [0x5A, 0xA5]);
}

/// A button pulls the select line low: a program sees that at its input, and the memory is selected.
#[test]
fn a_button_at_the_select_line() {
    const GPIO_HI_IN: u32 = 0xD000_0008;
    let mut bench = by_hand();
    bench.write(SS_CTRL, 0x1F);
    bench.lasts(2_000_000);
    assert_eq!(bench.read(GPIO_HI_IN) & 2, 2, "the pad pulls it up");
    bench.outside.on_select = Button::Pulled(false);
    bench.lasts(2_000_000);
    assert_eq!(bench.read(GPIO_HI_IN) & 2, 0);
    assert_eq!(say(&mut bench, &[3, 0, 1, 0x23, 0, 0])[4..], [0x5A, 0xA5]);
    // A pad that drives is stronger than the resistor behind the button.
    bench.write(SS_CTRL, DESELECTED);
    bench.lasts(2_000_000);
    assert_eq!(bench.read(GPIO_HI_IN) & 2, 2);
    bench.write(SS_CTRL, 0x1F);
    bench.outside.on_select = Button::Open;
    bench.lasts(2_000_000);
    assert_eq!(bench.read(GPIO_HI_IN) & 2, 2);
}

/// A program takes the select line into its own hands. Its inputs come two cycles later, or at once if it has asked for that.
#[test]
fn a_program_selects_the_memory_itself() {
    const GPIO_HI_IN: u32 = 0xD000_0008;
    let mut bench = by_hand();
    for (addr, value) in [(SS_CTRL, 5), (0xD000_0034, 2), (0xD000_0044, 2)] {
        bench.write(addr, value);
    }
    bench.lasts(2_000_000);
    assert_eq!(bench.chip.rest.wiring.is_deselected, Some(true));
    bench.write(0xD000_0038, 2);
    bench.lasts(2_000_000);
    assert_eq!(say(&mut bench, &[3, 0, 1, 0x23, 0, 0])[4..], [0x5A, 0xA5]);
    bench.write(0xD000_0034, 2);
    bench.lasts(2_000_000);
    assert_eq!(bench.chip.rest.wiring.is_deselected, Some(true));
    // PROC_IN_SYNC_BYPASS_HI.
    for (bypassed, wanted) in [(0, 2), (2, 0), (0x3D, 2)] {
        bench.write(0x4000_4010, bypassed);
        bench.write(0xD000_0034, 2);
        bench.lasts(2_000_000);
        bench.write(0xD000_0038, 2);
        bench.chip.rest.pins_move(&mut bench.outside);
        assert_eq!(bench.read(GPIO_HI_IN) & 2, wanted, "{bypassed:#x}");
    }
    // The memory is told of its pin when that moves.
    assert!(bench
        .outside
        .selections
        .windows(2)
        .all(|pair| pair[0] != pair[1]));
}

/// Over four lines and with short frames, once as the interface does it and once line by line, because the clock's pad is not read.
#[test]
fn the_same_over_each_line() {
    let reads = |is_plain: bool| {
        let mut bench = by_hand();
        if !is_plain {
            bench.write(0x4002_0004, 0x16);
        }
        bench.lasts(1_000_000);
        assert_eq!(bench.chip.rest.wiring.is_plain, is_plain);
        // Frames of four bits. The model of the memory hears only whole bytes, but it gets these.
        let first = bench.outside.frames.len();
        for (addr, value) in [
            (0x1800_0008, 0),
            (0x1800_0000, 3 << 16),
            (0x1800_0008, 1),
            (SS_CTRL, SELECTED),
        ] {
            bench.write(addr, value);
        }
        bench.lasts(1_000_000);
        say(&mut bench, &[0, 3, 0xA, 9]);
        let narrow = bench.outside.frames[first..].to_vec();
        // After the last answer nothing holds the lines.
        let pads = &bench.chip.rest.pads[1];
        assert_eq!(
            [1, 2].map(|pad| (pads.driven(pad), pads.is_floating(pad))),
            [(None, true); 2]
        );
        bench.write(SS_CTRL, DESELECTED);
        bench.lasts(1_000_000);
        // EBh: its address, the mode bits and the data over four lines, with four cycles between them.
        for (addr, value) in [
            (0x1800_0008, 0),
            (0x1800_0000, 2 << 21 | 31 << 16 | 3 << 8),
            (0x1800_0004, 1),
            (0x1800_00F4, 4 << 11 | 2 << 8 | 8 << 2 | 1),
            (0x1800_0008, 1),
            (SS_CTRL, 0),
            (0x1800_0060, 0xEB),
            (0x1800_0060, 0x0001_2300),
        ] {
            bench.write(addr, value);
        }
        bench.lasts(100_000_000);
        let wide = [bench.read(0x1800_0060), bench.read(0x1800_0060)];
        let notes = bench.outside.flash.notes();
        assert_eq!((notes.out_of_form, notes.unknown), (1, 0));
        (narrow, bench.outside.frames[first..].to_vec(), wide)
    };
    let (narrow, frames, wide) = reads(true);
    let bits: Vec<_> = narrow
        .iter()
        .map(|frame| (frame.bits, frame.sent))
        .collect();
    assert_eq!(
        bits,
        [
            (4, Some(0)),
            (4, Some(0x30)),
            (4, Some(0xA0)),
            (4, Some(0x90))
        ]
    );
    assert_eq!(wide, [0x5AA5_FFFF, 0xFFFF_FFFF]);
    assert_eq!(reads(false), (narrow, frames, wide));
}
