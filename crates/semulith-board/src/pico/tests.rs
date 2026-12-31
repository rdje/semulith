use super::*;
use crate::rp2040::Around;
use crate::rp2040_clocks::Clock;
use crate::serial_line::Time;
use crate::spi::Frame;
use semulith_armv6m::asm::{assemble, Program};

const MS: u64 = 1_000_000_000;

/// A second stage and a program behind it, for reads over one line with a command.
fn image(program: &str) -> (Vec<u8>, Program) {
    let assembled = |base, text: &str| assemble(base, text).unwrap_or_else(|why| panic!("{why}"));
    let second = "
        ldr  r0, =0x18000000; movs r1, #0; str r1, [r0, #8]
        movs r1, #2; str r1, [r0, #0x14]; ldr r1, =0x1f0300; str r1, [r0]; movs r1, #0; str r1, [r0, #4]
        ldr  r1, =0x03000218; ldr r2, =0x180000f4; str r1, [r2]; movs r1, #1; str r1, [r0, #0x10]; str r1, [r0, #8]
        ldr  r0, =0x10000100; ldr r1, =0xe000ed08; str r0, [r1]
        ldr  r1, [r0]; msr msp, r1; ldr r1, [r0, #4]; bx r1";
    let mut image = assembled(0x2004_1F00, second).bytes;
    image.resize(SECOND_STAGE - 4, 0);
    image.extend(checksum(&image).to_le_bytes());
    let program = assembled(0x1000_0100, program);
    image.extend(&program.bytes);
    (image, program)
}

/// The vectors, the crystal's clock for everything, the devices let go, and the serial port at the terminal's rate.
const BEGIN: &str = "
        .word 0x20040000, begin+1, stop+1, stop+1, 0, 0, 0, 0, 0, 0, 0, stop+1, 0, 0, stop+1, stop+1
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

struct Run {
    board: Pico,
    program: Program,
}

fn starts(program: &str, serial_input: &[u8]) -> Run {
    let has_irq = program.contains("irq:");
    let text = format!(
        "{BEGIN}{program}\n{}\n.ltorg",
        if has_irq { "" } else { "irq: b irq" }
    );
    let (image, program) = image(&text);
    let mut board = Pico::new(None, serial_input);
    board.load_image(FLASH, &image).expect("it fits");
    Run { board, program }
}

impl Run {
    fn lasts(&mut self, time: u64) -> &mut Self {
        let end = self.board.time() + time;
        while self.board.time() < end {
            self.board.step().expect("the contract");
        }
        self
    }

    /// Run until nothing can happen, and how long that took.
    fn ends(&mut self) -> u64 {
        for _ in 0..20_000_000 {
            self.board.step().expect("the contract");
            if self.board.rests() {
                return self.board.time();
            }
        }
        panic!("it goes on at {:#x}", self.board.chip().processor(0).pc());
    }

    /// Run until the program is at `label`, and see that the board never says before that nothing can come.
    fn comes_to(&mut self, label: &str) -> &mut Self {
        for _ in 0..2_000_000 {
            if self.is_at(label) {
                return self;
            }
            self.board.step().expect("the contract");
            assert!(!self.board.rests() || self.is_at(label));
        }
        panic!("it never comes to `{label}`");
    }

    fn is_at(&self, label: &str) -> bool {
        self.board.chip().processor(0).pc() == self.program.value(label).expect(label)
    }
}

/// The program prints, answers what is typed, and ends when an x comes.
const ECHO: &str = "
        adr  r3, text
next:   ldrb r1, [r3]; cmp r1, #0; beq answers
full:   ldr  r2, [r0, #0x18]; lsls r2, r2, #26; bmi full
        str  r1, [r0]; adds r3, #1; b next
answers: ldr r2, [r0, #0x18]; lsls r2, r2, #27; bmi answers
        ldr  r1, [r0]; adds r1, #1; str r1, [r0]; cmp r1, #0x79; bne answers
done:   b    done
        .balign 4, 0
text:   .asciz \"Pico\\n\"
        .balign 4, 0
";

#[test]
fn a_program_prints_and_answers() {
    let mut run = starts(ECHO, b"HAL");
    run.lasts(30 * MS);
    assert_eq!(run.board.terminal().heard(), b"Pico\nIBM");
    assert!(!run.board.rests(), "it waits in a loop for more");
    run.board.type_in(b"wx");
    run.ends();
    // The last character has left before the board rests.
    assert_eq!(run.board.terminal().heard(), b"Pico\nIBMxy");
    assert_eq!(run.board.terminal().broken().0, 0);
    assert!(run.is_at("done"));
}

/// What was typed while nobody listens stays with the terminal.
#[test]
fn nobody_listens() {
    let mut run = starts("ldr r1, =0x101; str r1, [r0, #0x30]; rest: b rest", b"abc");
    run.ends();
    assert_eq!(run.board.terminal().left(), 3);
    run.lasts(MS);
    assert_eq!(run.board.terminal().left(), 3);
}

/// The light goes on when its pin is high, and only if the chip drives it.
#[test]
fn the_light() {
    let mut run = starts(
        "
        ldr r0, =0x400140c8; ldr r1, =0xd0000000; ldr r2, =1<<25
        str r2, [r1, #0x14]                                 @ high, but no output yet
        movs r3, #5; str r3, [r0, #4]
        nop; nop; dark: nop
        str r2, [r1, #0x24]; bl waits
        str r2, [r1, #0x1c]; bl waits
        str r2, [r1, #0x1c]; bl waits
        done: b done
        waits: ldr r4, =3000; more: subs r4, #1; bne more; bx lr",
        &[],
    );
    while !run.is_at("dark") {
        run.board.step().expect("the contract");
    }
    assert_eq!(
        (run.board.light().is_on, run.board.light().times),
        (false, 0)
    );
    run.ends();
    let light = run.board.light();
    assert_eq!((light.is_on, light.times), (true, 2));
    // Three thousand turns of a loop of three cycles, at 12 MHz: twice, with what reading the flash memory takes.
    let twice = 2 * 3000 * 3 * 1_000_000 / 12;
    assert!(
        (twice..twice + twice / 10).contains(&light.lasted),
        "{}",
        light.lasted
    );
}

/// What the board gives the two pins of its supply.
#[test]
fn the_pins_of_the_supply() {
    let mut run = starts(
        "ldr r0, =0x4001c060; ldr r1, =0x4a; str r1, [r0]; str r1, [r0, #4]  @ no pulls of the chip
        nop; nop; nop; nop; ldr r1, =0xd0000000; ldr r5, [r1, #4]; done: b done",
        &[],
    );
    run.ends();
    assert_eq!(run.board.chip().processor(0).r(5) >> 23 & 3, 0b10);
}

/// A program sleeps until an alarm comes, and the board does not take that for its end.
#[test]
fn a_sleeping_program_has_not_ended() {
    let mut run = starts(
        "
        ldr r0, =0x40054000; movs r1, #1; str r1, [r0, #0x38]
        ldr r1, [r0, #0x28]; ldr r2, =2000; adds r1, r1, r2; str r1, [r0, #0x10]
        ldr r0, =0xe000e100; movs r1, #1; str r1, [r0]
        movs r7, #0; asleep: wfi; cmp r7, #0; beq asleep
        ends: wfi; b ends
        irq: ldr r3, =0x40054034; movs r7, #1; str r7, [r3]; bx lr",
        &[],
    );
    let time = run.ends();
    assert_eq!(run.board.chip().processor(0).r(7), 1);
    assert!(time > 2 * MS, "{time}");
}

/// Other sources that will come: the timer of a processor, and the watchdog.
#[test]
fn what_will_still_come() {
    let ticks =
        "ldr r0, =0xe000e010; ldr r1, =0x80000; str r1, [r0, #4]; movs r1, #7; str r1, [r0]\n";
    let mut run = starts(&format!("{ticks} loops: b loops"), &[]);
    while !run.is_at("loops") {
        run.board.step().expect("the contract");
    }
    run.lasts(MS);
    assert!(run.is_at("loops") && !run.board.rests());
    // It comes to a handler that stays where it is, and that no other tick interrupts.
    run.ends();
    assert!(run.is_at("stop"));
    // Nor does it interrupt a program that has said so. An alarm that nobody asked for changes nothing either.
    let alarm = "ldr r0, =0x40054000; movs r1, #1; str r1, [r0, #0x38]; ldr r1, =0x7fffffff; str r1, [r0, #0x10]\n";
    for text in [format!("cpsid i\n{ticks} loops: b loops"), format!("{alarm} loops: b loops"),
        // The processor would take it, and the timer does not ask.
        format!("ldr r0, =0xe000e100; movs r1, #1; str r1, [r0]\n{alarm} movs r1, #0; str r1, [r0, #0x38]; loops: b loops")] {
        let mut run = starts(&text, &[]);
        let time = run.ends();
        assert!(run.is_at("loops") && time < 20 * MS, "{time}");
    }
    // Asleep, both would come: a wait ends although the interrupt is masked.
    let on = "ldr r0, =0xe000e100; movs r1, #1; str r1, [r0]\n";
    for text in [
        format!("cpsid i\n{ticks} wfi; loops: b loops"),
        format!("cpsid i\n{on}{alarm} wfi; loops: b loops"),
    ] {
        let mut run = starts(&text, &[]);
        run.lasts(20 * MS);
        assert!(!run.board.rests());
    }
    // The watchdog starts the chip again and again.
    let mut run = starts(
        "ldr r0, =0x40010008; ldr r1, =0x1fffc; str r1, [r0]
        ldr r0, =0x40058000; ldr r1, =20000; str r1, [r0, #4]; ldr r1, =1<<30; str r1, [r0]; loops: b loops",
        &[],
    );
    for _ in 0..3 {
        run.comes_to("loops").comes_to("begin");
    }
}

/// Moments at which it looks as if nothing could come.
#[test]
fn it_does_not_rest_too_early() {
    // A processor that comes to the same instruction again, with another stack.
    let mut run = starts(
        "adr r1, places; mov sp, r1; same: pop {pc}
        .balign 4, 0
        places: .word same+1, same+1, same+1, same+1, done+1
        done: b done",
        &[],
    );
    run.comes_to("done");
    // The chip waits for a crystal that has just been switched on: its clock changes over once there is one.
    let mut run = starts(
        "ldr r0, =0x40008000; movs r1, #0; str r1, [r0, #0x30]; movs r2, #1
        ring: ldr r1, [r0, #0x38]; tst r1, r2; beq ring
        ldr r3, =0x40024000; ldr r1, =0xd1eaa0; str r1, [r3]; ldr r1, =0xfabaa0; str r1, [r3]
        movs r1, #2; str r1, [r0, #0x30]; nop; nop; done: b done",
        &[],
    );
    run.comes_to("done");
    // The timer of the processor has asked, and will not count another round.
    let mut run = starts(
        "ldr r0, =0xe000e010; ldr r1, =500; str r1, [r0, #4]; str r1, [r0, #8]; movs r1, #7; str r1, [r0]; nop; nop
        movs r1, #0; str r1, [r0, #4]; done: b done",
        &[],
    );
    run.comes_to("done").comes_to("stop");
    // An alarm is the interrupt that nothing masks, and that no register of the processor has to allow.
    let mut run = starts(
        "ldr r0, =0x40004000; movs r1, #1; str r1, [r0]
        ldr r0, =0x40054000; str r1, [r0, #0x38]; ldr r1, [r0, #0x28]; adds r1, #200; str r1, [r0, #0x10]; done: b done",
        &[],
    );
    run.comes_to("done").comes_to("stop");
    // Two characters wait in the port. Between them the line is at rest for a moment.
    let mut run = starts(
        "movs r1, #0x61; str r1, [r0]; str r1, [r0]; done: b done",
        &[],
    );
    run.ends();
    assert_eq!(run.board.terminal().heard(), b"aa");
    // One that leaves at a pin where no terminal is, at 1,200 bits a second. It waits in the port before it begins.
    let elsewhere = "ldr r1, =0x40014000; movs r2, #31; str r2, [r1, #4]
        ldr r1, =625; str r1, [r0, #0x24]; movs r1, #0; str r1, [r0, #0x28]; movs r1, #0x70; str r1, [r0, #0x2c]
        movs r1, #0x61; str r1, [r0]; done: b done";
    let mut run = starts(elsewhere, &[]);
    let start = run.comes_to("done").board.time();
    let lasted = run.ends() - start;
    assert!((8 * MS..9 * MS).contains(&lasted), "{lasted}");
    // The clock changes over to the ring, which takes a while.
    let mut run = starts(
        "ldr r0, =0x40008000; movs r1, #0; str r1, [r0, #0x30]; done: b done",
        &[],
    );
    run.ends();
    assert_eq!(run.board.chip().frequency(Clock::Sys), Some(6_500_000));
    // The clock of the processors stops, and the chip finds that out and gives them another one (data sheet of the chip, §2.15.5).
    let mut run = starts(
        "ldr r0, =0x40008000; movs r1, #0x40; str r1, [r0, #0x3c]; movs r1, #0x41; str r1, [r0, #0x3c]; movs r2, #2
        ring: ldr r1, [r0, #0x44]; tst r1, r2; beq ring
        ldr r1, =0x1ff; str r1, [r0, #0x78]
        ldr r0, =0x40060000; ldr r1, =0xd1eaa0; str r1, [r0]; nop; nop; nop; nop; done: b done",
        &[],
    );
    run.comes_to("done");
    // Those in a port that was switched off leave no more.
    let off = "movs r1, #0x61; str r1, [r0]; str r1, [r0]; str r1, [r0]; movs r1, #0; str r1, [r0, #0x30]; done: b done";
    starts(off, &[]).ends();
}

/// The button at power-on, and the pin that begins the chip anew.
#[test]
fn the_button_and_the_pin_run() {
    let mut run = starts("done: b done", &[]);
    run.board.press_button(true);
    run.ends();
    assert!(!run.is_at("done"));
    run.board.press_button(false);
    run.board.hold(true);
    run.lasts(MS);
    assert!(!run.board.chip().is_out(0));
    run.board.hold(false);
    run.comes_to("done").ends();
}

/// What does not fit, and a boot program of somebody else.
#[test]
fn what_the_board_holds() {
    let mut board = Pico::new(Some(vec![0; 16]), &[]);
    assert_eq!(board.load_image(FLASH - 1, &[0]), Err(NoMemory));
    let end = FLASH + FLASH_SIZE as u32;
    assert_eq!(board.load_image(end - 1, &[1, 2]), Err(NoMemory));
    assert_eq!(board.load_image(end - 2, &[1, 2]), Ok(()));
    assert_eq!(board.flash().bytes()[FLASH_SIZE - 2..], [1, 2]);
    // Its first instruction is at 0, which no processor can run: both lock up, and nothing more comes.
    for _ in 0..1000 {
        board.step().expect("the contract");
    }
    assert!(board.rests());
    assert!(board.chip().processor(0).locked_up());
}

/// A program that sleeps until the port interrupts is one that a key can wake. One that has switched the interrupt off is not.
#[test]
fn a_key_that_would_be_answered() {
    for (port, enabled, answers) in [(0x10, 20, true), (0x10, 21, false), (0, 13, true)] {
        let text = format!(
            "movs r1, #0x60; str r1, [r0, #0x2c]; movs r1, #{port}; str r1, [r0, #0x38]; ldr r0, =0xe000e100; ldr r1, =1<<{enabled}; str r1, [r0]
            asleep: wfi; b asleep
            irq: ldr r0, =0x40034000; ldr r1, [r0]; str r1, [r0]; bx lr"
        );
        let mut run = starts(&text, &[]);
        run.ends();
        assert_eq!(run.board.answers_a_key(), answers, "{enabled}");
        run.board.type_in(b"k");
        if port != 0 {
            run.ends();
            assert_eq!(run.board.terminal().heard() == b"k", answers);
        }
    }
    let mut run = starts("ldr r1, =0x101; str r1, [r0, #0x30]; done: b done", &[]);
    run.ends();
    assert!(!run.board.answers_a_key());
}

#[test]
fn the_checksum_of_the_second_stage() {
    // CRC-32/MPEG-2 of the usual text.
    assert_eq!(checksum(b"123456789"), 0x0376_E6E7);
    let run = starts("done: b done", &[]);
    let [has, wants] = run.board.second_stage();
    assert_eq!(has, wants);
    let empty = Pico::new(None, &[]).second_stage();
    assert_eq!(empty, [!0, checksum(&[0xFF; 252])]);
}

/// Characters from the terminal are on their way for a while, and the program sleeps until they are there.
#[test]
fn what_is_still_to_come_is_awaited() {
    // The port interrupts when no other character has come for a while.
    let sleeps =
        "movs r1, #0x50; str r1, [r0, #0x38]; ldr r2, =0xe000e100; ldr r1, =1<<20; str r1, [r2]
        movs r4, #0; movs r5, #0; asleep: wfi; b asleep
irq:    ldr r0, =0x40034000; ldr r5, [r0]; movs r1, #0x50; str r1, [r0, #0x44]; adds r4, #1; bx lr";
    // A single one: nothing is left as soon as it has begun, and it goes for a millisecond.
    let mut run = starts(sleeps, b"k");
    run.comes_to("irq").comes_to("asleep");
    assert_eq!(run.board.terminal().left(), 0);
    run.ends();
    // Before the first one the line is at rest for a while.
    let mut run = starts(sleeps, b"");
    run.comes_to("asleep");
    assert!(run.board.answers_a_key());
    run.board.type_in(b"kl");
    run.comes_to("irq");
    assert_eq!(run.board.terminal().left(), 0);
    // The same for a port that has just been switched on, by a program that sleeps with the next instruction.
    let at_once = "movs r1, #0; str r1, [r0, #0x30]; movs r1, #0x50; str r1, [r0, #0x38]; ldr r2, =0xe000e100; ldr r1, =1<<20; str r1, [r2]
        ldr r5, =0x301; b on; .balign 8, 0; on: str r5, [r0, #0x30]; asleep: wfi; b asleep
irq:    b irq";
    let mut run = starts(at_once, b"k");
    run.comes_to("asleep");
    assert_eq!(run.board.terminal().left(), 1);
    run.comes_to("irq");
    // It reminds once.
    for (from, to, times) in [
        ("ldr r5, [r0]; ", "", 1),
        (
            "#0x50; str r1, [r0, #0x38]",
            "#0x10; str r1, [r0, #0x38]",
            0,
        ),
    ] {
        assert!(sleeps.contains(from));
        let mut run = starts(&sleeps.replace(from, to), b"k");
        let time = run.ends();
        let reminded = run.board.chip().processor(0).r(4);
        assert!(
            reminded == times && time < 20 * MS,
            "{reminded} times, {time}"
        );
    }
    // Nor does an empty port.
    starts(sleeps, b"").ends();
    // The interrupt alone is not enough: the pin has to lead to the port.
    let deaf = format!("ldr r1, =0x40014000; movs r2, #31; str r2, [r1, #12]\n{sleeps}");
    let mut run = starts(&deaf, b"");
    run.ends();
    assert!(!run.board.answers_a_key());
}

/// The line may also be driven by hand, and the terminal still reads what it does.
#[test]
fn a_program_that_holds_the_line_low() {
    let by_hand = "ldr r0, =0xd0000000; movs r1, #1; str r1, [r0, #0x24]
        ldr r0, =0x40014000; movs r1, #5; str r1, [r0, #4]; done: b done";
    let mut run = starts(by_hand, &[]);
    run.ends();
    assert_eq!(
        (
            run.board.terminal().heard(),
            run.board.terminal().broken().0
        ),
        (&b""[..], 1)
    );
}

/// A pin that is not driven gives no light, whatever level a program has asked for.
#[test]
fn a_light_needs_a_driver() {
    let asks = "ldr r0, =0xd0000000; ldr r1, =1<<25; str r1, [r0, #0x14]
        ldr r2, =0x400140cc; movs r3, #5; str r3, [r2]; nop; dark: nop";
    let mut run = starts(&format!("{asks}\nstr r1, [r0, #0x24]; done: b done"), &[]);
    run.comes_to("dark").lasts(MS / 1000);
    run.ends();
    assert_eq!(run.board.light().times, 1);
    let mut run = starts(&format!("{asks}\ndone: b done"), &[]);
    run.ends();
    assert_eq!((run.board.light().times, run.board.light().lasted), (0, 0));
    // The pin is high, by a weak pull alone.
    let mut run = starts(
        "ldr r0, =0x4001c068; movs r1, #0x5a; str r1, [r0]; nop; done: b done",
        &[],
    );
    run.ends();
    assert_eq!(run.board.light().times, 0);
}

/// The crystal of the board, and the time that its flash memory takes.
#[test]
fn what_is_on_the_board() {
    let mut run = starts("done: b done", &[]);
    run.ends();
    assert_eq!(run.board.chip().frequency(Clock::Ref), Some(12_000_000));
    let outside = &mut run.board.outside;
    let mut sends = |bytes: &[u8]| {
        let flash = outside.flash();
        flash.select(1);
        flash.select(0);
        let answer = bytes
            .iter()
            .map(|byte| {
                flash.transfer(Frame {
                    mode: 0,
                    lanes: 1,
                    bits: 8,
                    sent: Some(*byte),
                })
            })
            .last();
        flash.select(1);
        outside.passes(100, 12_000_000);
        answer.unwrap()
    };
    sends(&[0x06]);
    sends(&[0x20, 0, 0, 0]);
    assert_eq!(sends(&[0x05, 0]) & 1, 1, "it erases");
    let steps = (0..1_000_000).find(|_| sends(&[0x05, 0]) & 1 == 0);
    // 45 ms are 5400 times 100 cycles, and two have passed before.
    assert_eq!(steps, Some(5_398));
    assert_eq!(run.board.flash().bytes()[0], 0xFF);
}

/// What is left of a picosecond belongs to the clock that made it.
#[test]
fn time_is_exact() {
    let mut time = Time::default();
    time.passes(1, 3);
    assert_eq!(time.now(), 333_333_333_333);
    time.passes(1, 73);
    assert_eq!(time.now(), 333_333_333_333 + 13_698_630_136);
    time.passes(72, 73);
    assert_eq!(time.now(), 1_333_333_333_333);
}
