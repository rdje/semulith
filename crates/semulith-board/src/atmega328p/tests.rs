//! The chip runs programs. Each is text for the assembler of [`semulith_avr`], and what it does is seen at the pins, in the memories and in time.
//!
//! The numbers of cycles were worked out by hand from the tables of the instructions and of the data sheet.
use super::*;
use semulith_avr::asm::assemble;

mod asleep;
mod devices;
mod interrupts;
mod memories;
mod outside;
mod owners;
mod power;
mod registers;
mod wires;

/// The clock of the tests: a signal of 16 MHz at the pin XTAL1, and the shortest start, 6 and 14 cycles after a reset (Table 9-16).
const HZ: u64 = 16_000_000;
const QUICK: Fuses = Fuses {
    low: 0xC0,
    high: 0xDF,
    extended: 0xFF,
};

/// All pins but RESET.
const ALL: u32 = 0x00FF_BFFF;

/// What stands around the chip in a test.
#[derive(Clone, Debug, Default)]
struct Outside {
    /// The cycles of the source so far.
    time: u64,
    /// What the outside drives from a time on. The last one stays.
    plan: Vec<(u64, Levels)>,
    /// Pins that are wired to others: from, to.
    wires: Vec<(u32, u32)>,
    /// Voltages: ADC0 to ADC7, AIN0, AIN1 and AREF.
    volts: [Option<u32>; 11],
    /// The levels of the pins, whenever they changed, and those that the chip drives.
    waves: Vec<(u64, Levels)>,
    ours: Levels,
    /// How often the chip has asked for the voltage of one of the pins ADC0 to ADC7.
    looks: u64,
}

impl Around for Outside {
    fn pins(&mut self, ours: Levels) -> Levels {
        self.ours = ours;
        if self.waves.last().is_none_or(|(_, last)| *last != ours) {
            self.waves.push((self.time, ours));
        }
        let due = self.plan.iter().rev().find(|(at, _)| *at <= self.time);
        let mut levels = due.map_or(Levels::default(), |(_, levels)| *levels);
        for (from, to) in &self.wires {
            if ours.driven >> from & 1 != 0 {
                levels.driven |= 1 << to;
                levels.high = levels.high & !(1 << to) | (ours.high >> from & 1) << to;
            }
        }
        levels
    }

    fn volts(&mut self, pin: Analog) -> Option<u32> {
        self.volts[match pin {
            Analog::Channel(channel) => {
                self.looks += 1;
                channel
            }
            Analog::Plus => 8,
            Analog::Minus => 9,
            Analog::Reference => 10,
        }]
    }

    fn passes(&mut self, cycles: u64, _hz: u64) {
        self.time += cycles;
    }
}

impl Outside {
    /// The times at which the level of a pin changes, and its level from then on. At first it is low.
    fn edges(&self, pin: u32) -> Vec<(u64, bool)> {
        let mut last = false;
        let mut edges = Vec::new();
        for (time, levels) in &self.waves {
            let is_high = levels.high & 1 << pin != 0;
            if is_high != last {
                edges.push((*time, is_high));
                last = is_high;
            }
        }
        edges
    }

    /// The characters at a pin, with so many cycles for each bit: a low one, eight of data with the lowest first, and a high one.
    fn heard(&self, pin: u32, bit: u64) -> Vec<u8> {
        let edges = self.edges(pin);
        let level = |time: u64| {
            edges
                .iter()
                .rev()
                .find(|(at, _)| *at <= time)
                .is_some_and(|(_, is_high)| *is_high)
        };
        let mut free = 0;
        let mut heard = Vec::new();
        for (time, is_high) in &edges {
            if *is_high || *time < free || !level(time - 1) {
                continue;
            }
            let at = |n: u64| level(time + n * bit + bit / 2);
            assert!(!at(0) && at(9), "a character needs its frame at {time}");
            heard.push((0..8).fold(0, |byte, n| byte | u8::from(at(n + 1)) << n));
            free = time + 9 * bit + bit / 2;
        }
        heard
    }
}

struct Bench {
    chip: Atmega328p,
    outside: Outside,
}

/// A program that begins at `start`. `body` has the handlers it wants, called `vector_1` to `vector_25`; every other interrupt goes to `stuck`.
fn program(body: &str) -> Vec<u8> {
    let vectors: String = (1..=25)
        .map(|n| {
            let name = format!("vector_{n}");
            let is_there = body.contains(&format!("{name}:"));
            format!("jmp {}\n", if is_there { &name } else { "stuck" })
        })
        .collect();
    let text = format!("jmp start\n{vectors}stuck: rjmp stuck\nstart:\n{body}\nend: rjmp end\n");
    assembled(0, &text)
}

fn assembled(at: u32, text: &str) -> Vec<u8> {
    match assemble(at, text) {
        Ok(program) => program.bytes,
        Err(refused) => panic!("{refused}\n{text}"),
    }
}

/// A chip whose reset leads to a boot loader at 0x7E00 (Table 27-13), with something before it.
fn with_loader(before: &[u8], loader: &str) -> Made {
    let mut program = before.to_vec();
    program.resize(0x7E00, 0xFF);
    program.extend(assembled(0x7E00, loader));
    made(
        program,
        Fuses {
            high: 0xDE,
            ..QUICK
        },
    )
}

fn made(program: Vec<u8>, fuses: Fuses) -> Made {
    Made {
        program,
        eeprom: Vec::new(),
        fuses,
        lock: 0xFF,
        calibration: 0x80,
        clock: Some(HZ),
        watch_crystal: Some(32_768),
    }
}

impl Bench {
    fn with(made: &Made) -> Self {
        let mut chip = Atmega328p::new(made);
        chip.set_supply(5000);
        Self {
            chip,
            outside: Outside::default(),
        }
    }

    fn new(body: &str) -> Self {
        Self::with(&made(program(body), QUICK))
    }

    /// So many cycles of the source, or a few more.
    fn cycles(&mut self, count: u64) -> &mut Self {
        let end = self.outside.time + count;
        while self.outside.time < end {
            self.chip.step(&mut self.outside);
        }
        self
    }

    /// Until the program is at its end, a jump to itself.
    fn ends(&mut self) -> &mut Self {
        for _ in 0..4_000_000 {
            let before = self.chip.processor().pc();
            let step = self.chip.step(&mut self.outside);
            if step == Some(Step::Instruction) && self.chip.processor().pc() == before {
                return self;
            }
        }
        panic!("the program is still at {:#x}", self.chip.processor().pc());
    }

    /// The bytes of the memory from 0x0100 on.
    fn bytes(&self, count: u16) -> Vec<u8> {
        (0..count)
            .map(|n| self.chip.sram(0x100 + n).unwrap())
            .collect()
    }

    /// The outside drives these pins from now on, those of `high` high.
    fn drive(&mut self, driven: u32, high: u32) -> &mut Self {
        self.outside
            .plan
            .push((self.outside.time, Levels { driven, high }));
        self
    }

    fn r(&self, number: usize) -> u8 {
        self.chip.processor().registers()[number]
    }
}

/// The first instruction comes 16,384 cycles, 14 cycles and 65 milliseconds after the supply, with the fuses of the Arduino UNO
/// (Tables 8-2 and 9-4), at the first word of the boot loader.
#[test]
fn the_way_to_the_first_instruction() {
    let uno = Fuses {
        low: 0xFF,
        high: 0xDE,
        extended: 0xFD,
    };
    let mut bench = Bench::with(&made(vec![0; 0x8000], uno));
    while bench.chip.step(&mut bench.outside).is_none() {
        assert_eq!(bench.chip.levels().driven, 0);
    }
    assert_eq!(bench.chip.processor().pc(), 0x3F01);
    // 8,192 cycles of 128 kHz are 1,024,000 of 16 MHz. One more shows that the supply is there, and the first NOP takes one.
    assert_eq!(bench.outside.time, 16_384 + 14 + 1_024_000 + 2);
}

/// SBI and CBI take two cycles each, and so does the jump: the pin is high for two cycles out of six.
#[test]
fn a_loop_at_a_pin() {
    let mut bench = Bench::new("sbi 4, 5\nagain: sbi 5, 5 $ cbi 5, 5 $ rjmp again");
    bench.cycles(200);
    let edges = bench.outside.edges(5);
    let gaps: Vec<_> = edges.windows(2).map(|two| two[1].0 - two[0].0).collect();
    assert!(gaps.len() > 40);
    assert!(gaps.chunks_exact(2).all(|two| two == [2, 4]), "{gaps:?}");
}

/// Every byte of the memory for the data holds what is written there, and an address behind it holds nothing.
#[test]
fn the_memory_for_the_data() {
    let mut bench = Bench::new(
        "
        ldi xl, 0 $ ldi xh, 1 $ ldi r16, 0 $ ldi r17, 3
fill:   st x+, r16 $ add r16, r17 $ cpi xh, 9 $ brne fill
        ldi r20, 0x55 $ sts 0x0900, r20 $ lds r21, 0x0900 $ lds r22, 0x08FF
",
    );
    let before = bench.chip.sram(0x0100);
    bench.ends();
    let bytes = bench.bytes(0x800);
    assert!(bytes
        .iter()
        .enumerate()
        .all(|(at, byte)| *byte == (at * 3) as u8));
    assert_eq!((bench.r(21), bench.r(22)), (0, (0x7FF * 3) as u8));
    assert_eq!(bench.chip.notes().unmapped, 2);
    assert!(
        before.is_some() && bench.chip.sram(0x0900).is_none() && bench.chip.sram(0xFF).is_none()
    );
}

/// Before a program has written it, the memory holds anything, but the same in each run.
#[test]
fn the_memory_is_not_empty() {
    let bench = Bench::new("");
    let bytes = bench.bytes(0x800);
    let count = |byte: u8| bytes.iter().filter(|other| **other == byte).count();
    assert!((0..=255).all(|byte| count(byte) < 30));
    assert_eq!(bytes, Bench::new("").bytes(0x800));
}

/// An address between the registers has none: it reads 0 and is counted, and so is the register of a module that is shut.
#[test]
fn where_nothing_is() {
    let mut bench = Bench::new(
        "
        ldi r16, 0xFF $ sts 0x2C, r16 $ lds r17, 0x2C $ lds r18, 0xFF
        ldi r16, 0x21 $ sts 0x64, r16                 ; PRR: no converter and no timer 0
        ldi r16, 0xE5 $ sts 0x7C, r16 $ lds r19, 0x7C $ sts 0x47, r16
        ldi r16, 0 $ sts 0x64, r16 $ lds r20, 0x7C $ lds r21, 0x47
",
    );
    bench.ends();
    assert_eq!([17, 18, 19, 20, 21].map(|n| bench.r(n)), [0; 5]);
    let notes = bench.chip.notes();
    assert_eq!((notes.unmapped, notes.shut), (3, 3));
}
