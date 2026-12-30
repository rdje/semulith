//! What the processor tells its surroundings before an access to the data, and how its owner wakes it.

use super::{Options, Processor, Step, OPTIONS};
use crate::{asm, Bus};

/// A question and its number: how many cycles, or which address.
type Asked = (&'static str, u32);

/// Surroundings that write down each question.
struct Listener {
    program: Vec<u16>,
    asked: Vec<Asked>,
    interrupt: Option<u16>,
}

impl Bus for Listener {
    fn fetch(&mut self, word: u16) -> u16 {
        self.program.get(usize::from(word)).copied().unwrap_or(0)
    }

    fn pass(&mut self, cycles: u32) {
        self.asked.push(("pass", cycles));
    }

    fn load(&mut self, address: u16) -> u8 {
        self.asked.push(("load", address.into()));
        1 // RET goes to 0x0101 with it, where there is no second RET
    }

    fn store(&mut self, address: u16, _value: u8) {
        self.asked.push(("store", address.into()));
    }

    fn set_bit(&mut self, address: u16, _bit: u8, _value: bool) {
        self.asked.push(("bit", address.into()));
    }

    fn interrupt(&mut self) -> Option<u16> {
        self.interrupt.take()
    }
}

/// A processor before this program.
fn before(text: &str) -> (Processor, Listener) {
    let program = asm::assemble(0, text).expect("a program").halfwords();
    let listener = Listener {
        program,
        asked: Vec::new(),
        interrupt: None,
    };
    (Processor::new(OPTIONS), listener)
}

#[test]
fn an_access_comes_in_the_last_cycle() {
    // An instruction, its cycles, and what it asks.
    let table: [(&str, u32, &[Asked]); 14] = [
        ("ldi r16, 1", 1, &[]),
        ("in r16, 1", 1, &[("pass", 0), ("load", 0x21)]),
        ("out 1, r16", 1, &[("pass", 0), ("store", 0x21)]),
        ("lds r16, 0x100", 2, &[("pass", 1), ("load", 0x100)]),
        ("sts 0x100, r16", 2, &[("pass", 1), ("store", 0x100)]),
        ("sbi 1, 7", 2, &[("pass", 1), ("bit", 0x21)]),
        ("sbic 1, 7", 2, &[("pass", 0), ("load", 0x21)]),
        ("push r16", 2, &[("pass", 1), ("store", 0x8FF)]),
        ("pop r16", 2, &[("pass", 1), ("load", 0x900)]),
        (
            "rcall 2",
            3,
            &[("pass", 2), ("store", 0x8FF), ("pass", 0), ("store", 0x8FE)],
        ),
        (
            "call 8",
            4,
            &[("pass", 3), ("store", 0x8FF), ("pass", 0), ("store", 0x8FE)],
        ),
        (
            "ret",
            4,
            &[("pass", 3), ("load", 0x900), ("pass", 0), ("load", 0x901)],
        ),
        // The processor answers these addresses itself, and no time is told.
        ("sts 5, r16", 2, &[]),
        ("in r16, 0x3d", 1, &[]),
    ];
    for (text, cycles, asked) in table {
        let (mut cpu, mut around) = before(text);
        assert_eq!(cpu.step(&mut around), Step::Instruction, "{text}");
        assert_eq!((cpu.cost(), &around.asked[..]), (cycles, asked), "{text}");
        let told: u32 = asked.iter().filter(|a| a.0 == "pass").map(|a| a.1).sum();
        assert_eq!(cpu.passed(), told, "{text}");
        // The next step begins to count again.
        cpu.step(&mut around);
        assert_eq!(cpu.passed(), 0, "after {text}");
    }
}

#[test]
fn an_interrupt_reaches_the_stack_in_its_last_cycle() {
    for (text, steps, cycles) in [("sei $ nop", 2, 4), ("sei $ sleep", 2, 8)] {
        let (mut cpu, mut around) = before(text);
        for _ in 0..steps {
            cpu.step(&mut around);
        }
        around.interrupt = Some(6);
        assert_eq!(cpu.step(&mut around), Step::Interrupt(6), "{text}");
        let asked = [
            ("pass", cycles - 1),
            ("store", 0x8FF),
            ("pass", 0),
            ("store", 0x8FE),
        ];
        assert_eq!(
            (cpu.cost(), &around.asked[..]),
            (cycles, &asked[..]),
            "{text}"
        );
    }
}

#[test]
fn its_owner_wakes_it() {
    let (mut cpu, mut around) = before("sleep $ inc r16");
    let all = [cpu.step(&mut around), cpu.step(&mut around)];
    assert_eq!(all, [Step::Instruction, Step::Asleep]);
    assert_eq!((cpu.is_asleep(), cpu.registers()[16]), (true, 0));
    cpu.wake();
    assert!(!cpu.is_asleep());
    // It goes on behind SLEEP, and no address went to the stack.
    assert_eq!(cpu.step(&mut around), Step::Instruction);
    assert_eq!((cpu.registers()[16], cpu.cost(), cpu.sp()), (1, 1, 0x8FF));
    assert_eq!(around.asked, []);
}

#[test]
fn a_sleeping_processor_is_not_stopped() {
    // A debugger and the sleep are two things: `wake` ends one, and `go_on` the other.
    let with = Options {
        debugger: true,
        ..OPTIONS
    };
    let (_, mut around) = before("break $ inc r16");
    let mut cpu = Processor::new(with);
    cpu.step(&mut around);
    cpu.wake();
    assert_eq!(cpu.step(&mut around), Step::Stopped);
    cpu.go_on();
    assert_eq!(cpu.step(&mut around), Step::Instruction);
}
