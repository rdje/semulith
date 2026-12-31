use super::*;
use crate::rp2350_clocks::Clock;
use semulith_core::asm::{assemble, Program};
use semulith_core::exec_rv64gc::NoHartObserver;
use semulith_core::state_hazard3::ArchitecturalState;

const MS: u64 = 1_000_000_000;

/// The header of a program for the RISC-V processors, the crystal's clock for everything, the devices let go, and the serial port at the terminal's
/// rate. S0 has its address.
const BEGIN: &str = "
        j     begin
        .balign 4
        .word 0xFFFFDED3, 0x11010142, 0x000001FF, 0, 0xAB123579
begin:  li    t0, 0x40020000            # nothing is held in its reset
        sw    zero, (t0)
        li    t0, 0x40048000            # the crystal: how long it needs, and on
        li    t1, 47
        sw    t1, 12(t0)
        li    t1, 0xFABAA0
        sw    t1, (t0)
stable: lw    t1, 4(t0)
        bgez  t1, stable
        li    t0, 0x40010000            # it is the reference, and all devices have the system's clock
        li    t1, 2
        sw    t1, 0x30(t0)
taken:  lw    t1, 0x38(t0)
        andi  t1, t1, 4
        beqz  t1, taken
        sw    zero, 0x3C(t0)            # and that is the source of the system's clock now
first:  lw    t1, 0x44(t0)
        andi  t1, t1, 1
        beqz  t1, first
        li    t1, 0x800
        sw    t1, 0x48(t0)
        li    s0, 0x40070000            # 12 MHz / (6 + 33/64) / 16
        li    t1, 6
        sw    t1, 0x24(s0)
        li    t1, 33
        sw    t1, 0x28(s0)
        li    t1, 0x70
        sw    t1, 0x2C(s0)
        li    t1, 0x301
        sw    t1, 0x30(s0)
        li    t0, 0x40028000            # pins 0 and 1 are its
        li    t1, 2
        sw    t1, 4(t0)
        sw    t1, 12(t0)
        li    t0, 0x40038000            # without the latch, and pin 1 can be read
        li    t1, 0x56
        sw    t1, 4(t0)
        sw    t1, 8(t0)
";

struct Run {
    board: Pico2,
    program: Program,
}

fn starts(program: &str, serial_input: &[u8]) -> Run {
    let hart = ArchitecturalState::zeroed_at(0);
    let program = assemble(&hart, FLASH, &format!("{BEGIN}{program}\n"));
    let program = program.unwrap_or_else(|why| panic!("{why}"));
    let mut board = Pico2::new(serial_input);
    board.load_image(FLASH, &program.bytes).expect("it fits");
    Run { board, program }
}

impl Run {
    fn step(&mut self) {
        self.board.step(&mut NoHartObserver).expect("the contract");
    }

    fn lasts(&mut self, time: u64) -> &mut Self {
        let end = self.board.time() + time;
        while self.board.time() < end {
            self.step();
        }
        self
    }

    /// Run until nothing can happen, and how long that took.
    fn ends(&mut self) -> u64 {
        for _ in 0..5_000_000 {
            self.step();
            if self.board.rests() {
                return self.board.time();
            }
        }
        panic!("it goes on at {:#x}", self.board.chip().hart(0).pc());
    }

    /// Run until the program is at `label`, and see that the board never says before that nothing can come.
    fn comes_to(&mut self, label: &str) -> &mut Self {
        for _ in 0..2_000_000 {
            if self.is_at(label) {
                return self;
            }
            self.step();
            assert!(!self.board.rests() || self.is_at(label));
        }
        panic!(
            "it never comes to `{label}`: {:#x}",
            self.board.chip().hart(0).pc()
        );
    }

    fn is_at(&self, label: &str) -> bool {
        let at = self.program.value(label).expect(label);
        self.board.chip().hart(0).pc() == u64::from(at)
    }
}

/// The program prints, answers what is typed with the next letter, and ends when an x comes.
const ECHO: &str = "
        la    a3, text
next:   lbu   a1, (a3)
        beqz  a1, answers
full:   lw    a2, 0x18(s0)
        andi  a2, a2, 0x20
        bnez  a2, full
        sw    a1, (s0)
        addi  a3, a3, 1
        j     next
answers: lw   a2, 0x18(s0)
        andi  a2, a2, 0x10
        bnez  a2, answers
        lw    a1, (s0)
        addi  a1, a1, 1
        sw    a1, (s0)
        li    a2, 0x79
        bne   a1, a2, answers
done:   j     done
text:   .asciz \"Pico 2\\n\"
";

#[test]
fn a_program_prints_and_answers() {
    let mut run = starts(ECHO, b"HAL");
    run.lasts(30 * MS);
    assert_eq!(run.board.terminal().heard(), b"Pico 2\nIBM");
    assert!(!run.board.rests(), "it waits in a loop for more");
    run.board.type_in(b"wx");
    run.ends();
    // The last character has left before the board rests.
    assert_eq!(run.board.terminal().heard(), b"Pico 2\nIBMxy");
    assert_eq!(run.board.terminal().broken().0, 0);
    assert!(run.is_at("done"));
    assert_eq!(run.board.chip().notes(), crate::rp2350::Notes::default());
    assert_eq!(run.board.flash().notes(), crate::flash::Notes::default());
}

/// What was typed while nobody listens stays with the terminal.
#[test]
fn nobody_listens() {
    let mut run = starts("li a1, 0x101\nsw a1, 0x30(s0)\nrest: j rest", b"abc");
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
        li    t0, 0x400280CC            # pin 25 is the processors'
        li    t1, 5
        sw    t1, (t0)
        li    t0, 0x40038068
        li    t1, 0x56
        sw    t1, (t0)
        li    t0, 0xD0000000
        li    t2, 0x2000000
        sw    t2, 0x18(t0)              # high, but it is not driven
        nop
undriven: sw  t2, 0x38(t0)
        nop
on:     sw    t2, 0x20(t0)
        nop
off:    sw    t2, 0x28(t0)
        nop
again:  j     again",
        b"",
    );
    let light = |run: &Run| (run.board.light().is_on, run.board.light().times);
    let seen = ["undriven", "on", "off", "again"].map(|label| {
        run.comes_to(label);
        light(&run)
    });
    assert_eq!(seen, [(false, 0), (true, 1), (false, 1), (true, 2)]);
}

/// Pin 23 is low, pin 24 high, and the terminal's own wire is high while the chip does not drive it.
#[test]
fn the_pins_of_the_supply() {
    let mut run = starts(
        "
        li    t0, 0x40028004
        li    t1, 0x1F
        sw    t1, (t0)                  # nobody has pin 0
        li    t0, 0x40038004
        li    t1, 30
        li    t2, 0x42                  # they are inputs, without a pull of the chip
each:   beqz  t1, look
        sw    t2, (t0)
        addi  t0, t0, 4
        addi  t1, t1, -1
        j     each
look:   li    t0, 0xD0000000
        nop
        nop
        lw    a0, 4(t0)
end:    j     end",
        b"",
    );
    run.ends();
    let levels = run.board.chip().hart(0).read_x(10);
    assert_eq!((levels & 1, levels >> 23 & 7), (1, 0b010));
}

/// A processor that sleeps until a key comes answers it, and one that has no such interrupt does not.
#[test]
fn a_key_that_would_be_answered() {
    let port = "
        li    t1, 0x50
        sw    t1, 0x38(s0)              # a character that has come, and one that waits too long, ask for an interrupt
        li    t1, 0x20000
        csrw  0xBE0, t1                 # window 2, interrupt 33
        li    t1, 0x20002
        csrw  0xBE0, t1
        li    t1, 0x800
        csrw  mie, t1
        wfi
awake:  lw    a0, (s0)
woken:  j     woken";
    let mut run = starts(port, b"");
    run.ends();
    assert!(run.is_at("awake") && run.board.answers_a_key());
    run.board.type_in(b"k");
    run.comes_to("woken");
    assert_eq!(run.board.chip().hart(0).read_x(10), u64::from(b'k'));
    // The pin itself can wake it too.
    let pin = "
        li    t0, 0x40028248
        li    t1, 0x40
        sw    t1, (t0)                  # when pin 1 falls
        li    t1, 0x200001
        csrw  0xBE0, t1                 # window 1, interrupt 21
        li    t1, 0x800
        csrw  mie, t1
        wfi
woken:  j     woken";
    let mut run = starts(pin, b"");
    run.ends();
    assert!(run.board.answers_a_key());
    run.board.type_in(b"k");
    run.comes_to("woken");
    let mut run = starts("li t1, 0x800\ncsrw mie, t1\nwfi\nwoken: j woken", b"");
    run.ends();
    assert!(!run.board.answers_a_key());
}

/// With the button down the chip does not begin its program, and a chip that is held at `RUN` does nothing.
#[test]
fn the_button_and_the_pin_run() {
    let mut run = starts("end: j end", b"");
    run.board.press_button(true);
    run.ends();
    assert_eq!(run.board.stays(), Some(Stays::ForUsb));
    run.board.press_button(false);
    run.board.hold(true);
    run.lasts(MS / 100);
    assert!(!run.board.chip().is_out(0));
    run.board.hold(false);
    run.ends();
    assert!(run.is_at("end") && run.board.stays().is_none());
}

/// With a program for the other processors the boot program stays at a place of its own.
#[test]
fn a_program_for_the_arm_processors() {
    let words = [0xFFFF_DED3, 0x1021_0142, 0x0000_01FF, 0, 0xAB12_3579_u32];
    let bytes: Vec<u8> = words.iter().flat_map(|word| word.to_le_bytes()).collect();
    let mut run = starts("", b"");
    run.board.load_image(FLASH, &bytes).expect("it fits");
    run.ends();
    assert_eq!(run.board.stays(), Some(Stays::ForArm));
}

#[test]
fn what_the_board_holds() {
    let mut board = Pico2::new(b"");
    let end = FLASH + FLASH_SIZE as u32;
    assert_eq!(FLASH_SIZE, 4 * 1024 * 1024);
    assert_eq!(board.load_image(end - 2, &[1, 2]), Ok(()));
    assert_eq!(board.load_image(end - 1, &[3, 4]), Err(NoMemory));
    assert_eq!(board.load_image(FLASH - 1, &[3, 4]), Err(NoMemory));
    assert_eq!(board.flash().bytes()[FLASH_SIZE - 2..], [1, 2]);
    // The ring oscillator is the first clock, and the crystal has 12 MHz.
    while board.chip().frequency(Clock::Sys).is_none() {
        board.step(&mut NoHartObserver).expect("the contract");
    }
    assert_eq!(board.chip().frequency(Clock::Sys), Some(11_000_000));
    let mut run = starts("end: j end", b"");
    run.ends();
    assert_eq!(run.board.chip().frequency(Clock::Sys), Some(12_000_000));
}
