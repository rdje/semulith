use super::*;
use crate::two_wire::tests::{receive, send, start, stop, Listens};
use semulith_armv7m::asm::{assemble, Program};

/// Cycles of the devices in a millisecond, in picoseconds.
const MS: u64 = 1_000_000_000;

struct Bench {
    board: Microbit,
    program: Program,
}

impl Bench {
    /// A program that begins at `main`. Every interrupt goes to `irq`, and every fault to `stuck`.
    fn new(input: &str, body: &str) -> Self {
        let vectors = "irq+1,".repeat(47);
        let irq = if body.contains("irq:") {
            ""
        } else {
            "irq: b irq"
        };
        let text = format!(
            "
            .word 0x20020000, main+1, stuck+1, stuck+1, stuck+1, stuck+1, stuck+1, 0, 0, 0, 0, stuck+1, 0, 0, stuck+1, stuck+1
            .word {vectors} irq+1
            stuck: b stuck
            {irq}
            {body}
            "
        );
        let program = assemble(0, &text).unwrap_or_else(|refused| panic!("{refused:?}"));
        let mut board = Microbit::new(input.as_bytes());
        board.load_image(0, &program.bytes).expect("it fits");
        board.start().expect("the contract");
        Self { board, program }
    }

    fn run_for(&mut self, time: u64) {
        let end = self.board.time() + time;
        let stuck = self.program.value("stuck").expect("the label");
        while self.board.time() < end {
            self.board.step().expect("the contract");
            assert_ne!(self.board.chip().processor().pc(), stuck, "a fault");
        }
    }

    /// The lights that are on, as five rows.
    fn picture(&self) -> [String; 5] {
        std::array::from_fn(|row| {
            let lights = &self.board.lights()[5 * row..][..5];
            lights
                .iter()
                .map(|light| if light.is_on { '#' } else { '.' })
                .collect()
        })
    }
}

/// One row and two columns, and the light of the microphone.
#[test]
fn a_light_needs_its_row_and_its_column() {
    let mut bench = Bench::new(
        "",
        "main:
         ldr r0, =0x50000000
         ldr r1, =0x00300000; str.w r1, [r0, #0x518]; ldr r1, =0x10200000; str.w r1, [r0, #0x518]   @ rows 1, column 1, microphone
         ldr r1, =0x00300000; str.w r1, [r0, #0x508]
         ldr r1, =0x50000300; movs r2, #0x20; str.w r2, [r1, #0x518]                                @ column 4
         done: b done",
    );
    bench.run_for(MS / 10);
    assert_eq!(
        bench.picture(),
        ["#..#.", ".....", ".....", ".....", "....."]
    );
    assert!(bench.board.microphone().is_on);
    assert!(bench.board.rests());
}

/// Both buttons, the logo and the rings are high until a finger comes.
#[test]
fn a_finger_pulls_a_pin_down() {
    let mut bench = Bench::new(
        "",
        "main:
         ldr r0, =0x50000000; ldr r3, =0x50000300; movs r1, #0
         str.w r1, [r0, #0x738]; str.w r1, [r0, #0x75c]; str.w r1, [r0, #0x708]; str.w r1, [r0, #0x70c]
         str.w r1, [r0, #0x710]; str.w r1, [r3, #0x710]
         look: ldr.w r4, [r0, #0x510]; ldr.w r5, [r3, #0x510]; b look",
    );
    let all = 1 << 14 | 1 << 23 | 0b11100;
    let mut see = |touched: &[Touch]| {
        for what in [
            Touch::A,
            Touch::B,
            Touch::Logo,
            Touch::Ring(0),
            Touch::Ring(1),
            Touch::Ring(2),
        ] {
            bench.board.touch(what, touched.contains(&what));
        }
        // Long enough for a place that the finger has left.
        bench.run_for(MS / 5);
        let cpu = bench.board.chip().processor();
        (cpu.r(4), cpu.r(5))
    };
    assert_eq!(see(&[]), (all, 1 << 4));
    assert_eq!(see(&[Touch::A]), (all & !(1 << 14), 1 << 4));
    assert_eq!(see(&[Touch::B, Touch::Logo]), (all & !(1 << 23), 0));
    assert_eq!(
        see(&[Touch::Ring(0), Touch::Ring(2)]),
        (all & !(1 << 2 | 1 << 4), 1 << 4)
    );
}

/// The program sends back what it hears, one character more.
#[test]
fn the_terminal_talks_with_the_chip() {
    let mut bench = Bench::new(
        "HAL",
        "main:
         ldr r0, =0x50000300; movs r1, #0; str.w r1, [r0, #0x720]
         ldr r2, =0x40002000; ldr r1, =0x01d7e000; str.w r1, [r2, #0x524]
         movs r1, #6; str.w r1, [r2, #0x50c]; movs r1, #40; str.w r1, [r2, #0x514]; movs r1, #8; str.w r1, [r2, #0x500]
         ldr r0, =0x20000100; str.w r0, [r2, #0x534]; str.w r0, [r2, #0x544]
         movs r1, #1; str.w r1, [r2, #0x538]; str.w r1, [r2, #0x548]; movs r4, #0
         next: str.w r4, [r2, #0x110]; str r1, [r2]
         hears: ldr.w r3, [r2, #0x110]; cmp r3, #0; beq hears
         ldrb r3, [r0]; adds r3, #1; strb r3, [r0]
         str.w r4, [r2, #0x120]; str r1, [r2, #8]
         sends: ldr.w r3, [r2, #0x120]; cmp r3, #0; beq sends
         b next",
    );
    bench.run_for(2 * MS);
    assert_eq!(bench.board.terminal().heard(), b"IBM");
    bench.board.type_in(b"1");
    bench.run_for(MS);
    assert_eq!(bench.board.terminal().heard(), b"IBM2");
}

/// The receiver begins while the processor already sleeps, and what the terminal has for it still counts.
#[test]
fn a_port_that_begins_to_listen_in_a_sleep() {
    let mut bench = Bench::new(
        "A",
        "main:
         ldr r0, =0x50000300; movs r1, #0; str.w r1, [r0, #0x720]
         ldr r2, =0x40002000; movs r1, #40; str.w r1, [r2, #0x514]; ldr r1, =0x01d7e000; str.w r1, [r2, #0x524]
         movs r1, #8; str.w r1, [r2, #0x500]; ldr r0, =0x20000100; str.w r0, [r2, #0x534]
         movs r1, #1; str.w r1, [r2, #0x538]; str r1, [r2]
         asleep: wfi; b asleep",
    );
    let end = bench.board.time() + MS;
    while !bench.board.rests() {
        assert!(bench.board.time() < end, "it never rests");
        bench.board.step().expect("the contract");
    }
    let mut byte = [0];
    bench
        .board
        .chip()
        .read_ram(0x2000_0100, &mut byte)
        .expect("the memory");
    assert_eq!((byte, bench.board.terminal().left()), (*b"A", 0));
}

/// A character wakes the processor if the chip listens at the right pin, and the program to the port's interrupt or to that of the pins.
#[test]
fn whether_a_key_can_wake_the_program() {
    for (pin, line, answers) in [(40, 2, true), (40, 6, true), (40, 3, false), (39, 2, false)] {
        let mut bench = Bench::new(
            "",
            &format!(
                "main:
                 ldr r2, =0x40002000; movs r1, #{pin}; str.w r1, [r2, #0x514]; movs r1, #8; str.w r1, [r2, #0x500]
                 ldr r0, =0x20000100; str.w r0, [r2, #0x534]; movs r1, #1; str.w r1, [r2, #0x538]; str r1, [r2]
                 ldr r0, =0xe000e100; movs r1, #1 << {line}; str r1, [r0]
                 asleep: wfi; b asleep"
            ),
        );
        bench.run_for(MS / 10);
        assert!(bench.board.rests(), "{pin} {line}");
        assert_eq!(bench.board.answers_a_key(), answers, "{pin} {line}");
    }
}

/// The user's settings have a place too, and nothing else has.
#[test]
fn an_image_has_to_fit() {
    let mut board = Microbit::new(b"");
    assert_eq!(board.load_image(0x7_FFFE, &[1, 2]), Ok(()));
    assert_eq!(board.load_image(0x7_FFFF, &[1, 2]), Err(NoMemory));
    assert_eq!(board.load_image(0x8_0000, &[]), Err(NoMemory));
    assert_eq!(
        board.load_image(0x1000_120C, &[0xFE, 0xFF, 0xFF, 0xFF]),
        Ok(())
    );
    assert_eq!(board.load_image(0x1000_1306, &[1, 2, 3]), Err(NoMemory));
    assert_eq!(board.load_image(0x1000_0FFF, &[1]), Err(NoMemory));
    assert_eq!(board.load_image(0x2000_0000, &[1]), Err(NoMemory));
    assert_eq!(board.chip().flash().code()[0x7_FFFE..], [1, 2]);
}

/// The pins that are up when nobody does anything: those of the rings and the logo, the serial line, the buttons and the wires.
const UP: [u32; 11] = [2, 3, 4, 36, 6, 14, 23, 8, 16, 26, 32];

/// The bits of these pins.
fn bits(pins: &[u32]) -> u64 {
    pins.iter().map(|pin| 1 << pin).sum()
}

/// What the board does with the pins of a chip that does nothing, and what changes when the chip or a finger pulls one down.
#[test]
fn what_the_board_does_with_the_pins() {
    let mut outside = Microbit::new(b"").outside;
    let still = Levels {
        driven: 1 << 40,
        pulled: bits(&UP),
        high: bits(&UP) | 1 << 40,
    };
    assert_eq!(outside.passes(Levels::default()), still);
    // The resistor in the chip is stronger than that of a ring, if it pulls down.
    for (pin, high) in [
        (2, 0),
        (3, 0),
        (4, 0),
        (36, 0),
        (2, 1 << 2),
        (14, 0),
        (8, 0),
    ] {
        let ours = Levels {
            pulled: 1 << pin,
            high,
            ..Levels::default()
        };
        let gone = if FEELERS >> pin & 1 != 0 && high == 0 {
            1 << pin
        } else {
            0
        };
        let wanted = Levels {
            pulled: still.pulled & !gone,
            high: still.high & !gone,
            ..still
        };
        assert_eq!(outside.passes(ours), wanted, "{pin} {high}");
        assert_eq!(
            rises(&mut outside, &still),
            if gone == 0 { 1 } else { RISE },
            "{pin} {high}"
        );
    }
    let mut board = Microbit::new(b"");
    for (what, pin) in [
        (Touch::A, 14),
        (Touch::B, 23),
        (Touch::Logo, 36),
        (Touch::Ring(0), 2),
        (Touch::Ring(1), 3),
        (Touch::Ring(2), 4),
    ] {
        board.touch(what, true);
        let is_slow = FEELERS >> pin & 1 != 0;
        let wanted = Levels {
            driven: still.driven | 1 << pin,
            pulled: still.pulled & !if is_slow { 1 << pin } else { 0 },
            high: still.high & !(1 << pin),
        };
        assert_eq!(board.outside.passes(Levels::default()), wanted, "{what:?}");
        board.touch(what, false);
        assert_eq!(
            rises(&mut board.outside, &still),
            if is_slow { RISE } else { 1 },
            "{what:?}"
        );
    }
}

/// The cycles of 16 MHz until a place for a finger is high again: 120 microseconds, and the one in which it was held low last.
const RISE: u32 = 120 * 16;

/// The cycles until the board does this with the pins, if the chip lets go of them.
fn rises(outside: &mut Outside, still: &Levels) -> u32 {
    let is_still = (1..=2 * RISE).find(|_| outside.passes(Levels::default()) == *still);
    is_still.expect("it comes to rest")
}

/// Programs find a finger by how long such a place needs. It begins anew whenever something holds it low, and each has a time of its own.
#[test]
fn a_place_for_a_finger_is_high_again_after_its_time() {
    let mut outside = Microbit::new(b"").outside;
    let still = outside.passes(Levels::default());
    let low = |pin: u32| Levels {
        driven: 1 << pin,
        ..Levels::default()
    };
    for pin in [2, 3, 4, 36] {
        for _ in 0..50 {
            outside.passes(low(pin));
        }
        for _ in 1..RISE {
            assert_eq!(
                outside.passes(Levels::default()).high,
                still.high & !(1 << pin),
                "{pin}"
            );
        }
        // It was not yet high.
        outside.passes(low(pin));
        assert_eq!(rises(&mut outside, &still), RISE, "{pin}");
        // What the chip drives high is no longer empty for the board after the same time.
        outside.passes(low(pin));
        let high = Levels {
            high: 1 << pin,
            ..low(pin)
        };
        for _ in 0..RISE {
            outside.passes(high);
        }
        assert_eq!(outside.passes(Levels::default()), still, "{pin}");
    }
    outside.passes(low(2));
    for _ in 0..100 {
        outside.passes(low(36));
    }
    let highs: Vec<u32> = [2, 36]
        .map(|pin| {
            let is_high = |_: &u32| outside.passes(Levels::default()).high >> pin & 1 != 0;
            (1..=2 * RISE).find(is_high).expect("it comes to rest")
        })
        .to_vec();
    assert_eq!(highs, [RISE - 100, 100]);
}

/// A program could wait for that level, so the board is not at rest before.
#[test]
fn a_board_does_not_rest_while_a_pin_rises() {
    let mut bench = Bench::new("", "main: b main");
    bench.run_for(MS / 100);
    assert!(bench.board.rests());
    bench.board.touch(Touch::Logo, true);
    bench.run_for(MS / 100);
    assert!(bench.board.rests(), "the finger stays");
    bench.board.touch(Touch::Logo, false);
    bench.run_for(MS / 10);
    assert!(!bench.board.rests());
    bench.run_for(MS / 40);
    assert!(bench.board.rests());
}

/// Every pair of pins, the one high and the other low: 25 of them are a light, and no other pair is.
#[test]
fn every_light_has_its_two_pins() {
    let (rows, columns) = ([21, 22, 15, 24, 19], [28, 11, 31, 37, 30]);
    let mut outside = Microbit::new(b"").outside;
    let mut is_on = |ours: Levels| {
        outside.passes(ours);
        let on: Vec<usize> = (0..25).filter(|at| outside.lights[*at].is_on).collect();
        (on, outside.microphone.is_on)
    };
    for high in 0..42 {
        for low in (0..42).filter(|low| *low != high) {
            let place = |pins: [u32; 5], pin| pins.iter().position(|one| *one == pin);
            let light = place(rows, high).zip(place(columns, low));
            let wanted: Vec<usize> = light.iter().map(|(row, column)| 5 * row + column).collect();
            let ours = Levels {
                driven: 1 << high | 1 << low,
                pulled: 0,
                high: 1 << high,
            };
            assert_eq!(is_on(ours), (wanted, high == 20), "{high} {low}");
            assert_eq!(is_on(Levels::default()), (vec![], false), "{high} {low}");
        }
    }
}

/// A cycle of the devices is a sixteenth of a microsecond, and the terminal has 115,200 bits a second.
#[test]
fn the_time_on_the_board() {
    let mut bench = Bench::new("", "main: b main");
    bench.run_for(MS / 10);
    let ticks = bench.board.chip().ticks();
    assert!(ticks >= 1600);
    assert_eq!(bench.board.time(), ticks * 62_500);
    let wanted = format!("{:?}", Line::new(115_200));
    assert_eq!(format!("{:?}", bench.board.terminal()), wanted);
}

/// A chip that moves the two wires to the sensor itself, a microsecond for each step.
struct Master {
    outside: Outside,
    answer: Levels,
}

impl Listens for Master {
    fn sees(&mut self, scl: bool, sda: bool) {
        let ours = Levels {
            driven: u64::from(!scl) << 8 | u64::from(!sda) << 16,
            ..Levels::default()
        };
        for _ in 0..16 {
            self.answer = self.outside.passes(ours);
        }
    }

    fn sda(&self) -> bool {
        self.answer.driven >> 16 & 1 == 0
    }
}

impl Master {
    fn new() -> Self {
        let mut outside = Microbit::new(b"").outside;
        let answer = outside.passes(Levels::default());
        Self { outside, answer }
    }

    fn write(&mut self, address: u8, place: u8, byte: u8) {
        start(self);
        for byte in [address << 1, place, byte] {
            assert!(send(self, byte), "{address:#x} {place:#x}");
        }
        stop(self);
    }

    fn read(&mut self, address: u8, place: u8, count: usize) -> Vec<u8> {
        start(self);
        assert!(send(self, address << 1) && send(self, place));
        start(self);
        assert!(send(self, address << 1 | 1));
        let bytes = (1..=count).map(|n| receive(self, n < count)).collect();
        stop(self);
        bytes
    }

    /// The cycles until the sensor pulls its pin down.
    fn wait(&mut self) -> u64 {
        for cycles in 0..50_000 {
            if self.answer.driven >> 25 & 1 != 0 {
                return cycles;
            }
            self.answer = self.outside.passes(Levels::default());
        }
        panic!("the sensor does not call");
    }

    fn calls(&self) -> bool {
        self.answer.driven >> 25 & 1 != 0
    }
}

/// The sensor for movement answers at its address, measures in its time, and calls at P0.25.
#[test]
fn the_sensor_for_movement_is_at_its_wires() {
    let mut master = Master::new();
    assert_eq!(master.read(0x19, 0x0F, 1), [0x33]);
    assert!(!master.calls());
    // 1,344 values a second with 10 bits each, and INT_1_XL when there is one.
    master.write(0x19, 0x22, 0x10);
    master.write(0x19, 0x20, 0x97);
    master.wait();
    for _ in 0..3 {
        let from = master.outside.time.now();
        // The lights are up: Z has -1 g, and 2 g are 0x8000.
        assert_eq!(master.read(0x19, 0xA8, 6), [0, 0, 0, 0, 0, 0xC0]);
        assert!(!master.calls());
        master.wait();
        let cycles = (master.outside.time.now() - from) / 62_500;
        assert!((11_904..=11_905).contains(&cycles), "{cycles}");
    }
}

/// The sensor for the direction has an address of its own, and calls at the same pin.
#[test]
fn the_sensor_for_the_direction_is_at_its_wires() {
    let mut master = Master::new();
    assert_eq!(master.read(0x1E, 0x4F, 1), [0x40]);
    master.write(0x1E, 0x62, 0x01);
    master.write(0x1E, 0x60, 0x0C);
    assert!(!master.calls());
    master.outside.sensor.passes(20 * MS);
    master.wait();
    // 1.5 thousandths of a gauss for each step.
    let field: Vec<i16> = master
        .read(0x1E, 0xE8, 6)
        .chunks(2)
        .map(|two| i16::from_le_bytes([two[0], two[1]]))
        .collect();
    assert_eq!(field, [0, 133, 293]);
}

/// The second microcontroller answers on the same two wires, and calls at the same pin as the sensors.
#[test]
fn the_second_microcontroller_is_at_its_wires() {
    let mut master = Master::new();
    master.write(0x72, 0x03, 1);
    assert!(!master.calls(), "it needs a moment");
    // 50 microseconds are 800 cycles. The STOP lasts for 31 more after it has begun.
    assert_eq!(master.wait() + 31, 800);
    start(&mut master);
    assert!(send(&mut master, 0xE5));
    let answer = [receive(&mut master, true), receive(&mut master, false)];
    assert!(master.calls(), "until the answer has been read");
    stop(&mut master);
    assert_eq!(answer, [3, 1]);
    assert!(!master.calls());
    assert!(master.outside.interface.file().is_visible);
    // The sensor answers as before.
    assert_eq!(master.read(0x19, 0x0F, 1), [0x33]);
}

/// How the board lies when nobody moves it, and that it can be moved.
#[test]
fn the_board_lies_still_until_it_is_moved() {
    let mut board = Microbit::new(b"");
    let still = Surroundings {
        acceleration: [0, 0, -1000],
        field: [0, 200, 440],
        temperature: 100,
    };
    assert_eq!(*board.sensor().surroundings(), still);
    let stands = Surroundings {
        acceleration: [0, 1000, 0],
        ..still
    };
    board.moves(stands);
    assert_eq!(*board.sensor().surroundings(), stands);
}

/// What the factory wrote into the chip, and what its thermometer says at 25 degrees.
#[test]
fn what_the_chip_of_the_board_knows_about_itself() {
    let mut bench = Bench::new(
        "",
        "main:
         ldr r0, =0x4000c000; movs r1, #1; str r1, [r0]
         ldr r0, =0x10000000; ldr r1, =0x20000000; movs r2, #0; mov.w r4, #0x460
         next: ldr r3, [r0, r2]; str r3, [r1, r2]; adds r2, #4; cmp r2, r4; bne next
         ldr r0, =0x4000c000
         wait: ldr.w r3, [r0, #0x100]; cmp r3, #0; beq wait
         ldr.w r5, [r0, #0x508]
         done: b done",
    );
    bench.run_for(MS);
    let chip = bench.board.chip();
    assert_eq!(
        chip.processor().pc(),
        bench.program.value("done").expect("the label")
    );
    assert_eq!(chip.processor().r(5), 100);
    let words = |offset: u64, count: usize| -> Vec<u32> {
        let mut bytes = vec![0; 4 * count];
        chip.read_ram(0x2000_0000 + offset, &mut bytes)
            .expect("the memory");
        bytes
            .chunks(4)
            .map(|four| u32::from_le_bytes([four[0], four[1], four[2], four[3]]))
            .collect()
    };
    assert_eq!(words(0x60, 2), [0x0B17_2026, 0x5EC0_17D0]);
    assert_eq!(words(0x80, 4), [0x11, 0x22, 0x33, 0x44]);
    assert_eq!(words(0x90, 4), [0x55, 0x66, 0x77, 0x88]);
    assert_eq!(words(0xA0, 3), [0xFFFF_FFFF, 0x0052_0833, 0xFFFF_C0DE]);
    assert_eq!(words(0x100, 5), [0x52833, 0x4141_4230, 0x2004, 128, 512]);
    assert_eq!(words(0x404, 6), [0x326, 0x348, 0x3AA, 0x40E, 0x4BD, 0x5A3]);
    assert_eq!(
        words(0x41C, 6),
        [0x3FEF, 0x3FBE, 0x3FBE, 0x012, 0x124, 0x27C]
    );
    assert_eq!(words(0x434, 5), [0xE2, 0x00, 0x19, 0x3C, 0x50]);
    assert_eq!(words(0x450, 4)[1..], [0, 0, 0]);
}
