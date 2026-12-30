//! What the tests of this crate share: a small machine, and instructions by their names.

use crate::definition::PATTERNS;
use crate::processor::{Bus, Options, Processor, Step};
use std::collections::VecDeque;

/// The ATmega328P's sizes.
pub const OPTIONS: Options = Options {
    program_words: 1 << 14,
    stack: 0x08FF,
    debugger: false,
};

/// Memory that remembers who asked for what.
#[derive(Clone, Debug, Default)]
pub struct Memory {
    pub program: Vec<u16>,
    pub data: Vec<u8>,
    /// Every access to the data, in its order: the address, and the value of a write.
    pub asked: Vec<(u16, Option<u8>)>,
    /// The bits that SBI and CBI changed.
    pub bits: Vec<(u16, u8, bool)>,
    /// What SPM gave.
    pub stored: Vec<(u16, u16)>,
    pub interrupts: VecDeque<u16>,
    pub watchdog: u32,
    pub stays_awake: bool,
}

impl Bus for Memory {
    fn fetch(&mut self, word: u16) -> u16 {
        self.program.get(usize::from(word)).copied().unwrap_or(0)
    }

    fn load(&mut self, address: u16) -> u8 {
        self.asked.push((address, None));
        self.data[usize::from(address)]
    }

    fn store(&mut self, address: u16, value: u8) {
        self.asked.push((address, Some(value)));
        self.data[usize::from(address)] = value;
    }

    fn set_bit(&mut self, address: u16, bit: u8, value: bool) {
        self.bits.push((address, bit, value));
    }

    fn store_program(&mut self, address: u16, value: u16) -> u32 {
        self.stored.push((address, value));
        3
    }

    fn interrupt(&mut self) -> Option<u16> {
        self.interrupts.pop_front()
    }

    fn sleep(&mut self) -> bool {
        !self.stays_awake
    }

    fn watchdog_reset(&mut self) {
        self.watchdog += 1;
    }
}

/// A processor and its memory.
pub struct Machine {
    pub cpu: Processor,
    pub memory: Memory,
}

impl Machine {
    /// With these instructions from word 0 on.
    pub fn new(program: &[&[u16]]) -> Self {
        Self {
            cpu: Processor::new(OPTIONS),
            memory: Memory {
                program: program.concat(),
                data: vec![0; 1 << 16],
                ..Memory::default()
            },
        }
    }

    pub fn step(&mut self) -> Step {
        self.cpu.step(&mut self.memory)
    }

    /// So many instructions.
    pub fn run(&mut self, count: usize) -> &mut Self {
        for n in 0..count {
            assert_eq!(self.step(), Step::Instruction, "step {n}");
        }
        self
    }

    /// A pair of registers gets this value.
    pub fn pair(&mut self, number: usize, value: u16) -> &mut Self {
        self.cpu.registers_mut()[number..number + 2].copy_from_slice(&value.to_le_bytes());
        self
    }

    /// What a pair of registers holds.
    pub fn read_pair(&self, number: usize) -> u16 {
        u16::from_le_bytes([
            self.cpu.registers()[number],
            self.cpu.registers()[number + 1],
        ])
    }
}

/// The instruction that the definition writes like `syntax`, with these numbers in the fields of its opcode.
pub fn op(syntax: &str, fields: &[(char, u32)]) -> Vec<u16> {
    let row = PATTERNS.iter().find(|p| p.syntax == syntax);
    let row = row.unwrap_or_else(|| panic!("no instruction is written {syntax}"));
    let mut left = fields.to_vec();
    let mut value = 0_u32;
    let bits = row.diagram.chars().filter(|c| !matches!(c, ' ' | '/'));
    // From the lowest bit up, so that each letter takes the lowest bit that its number still has.
    for (at, bit) in (0..).zip(bits.collect::<Vec<_>>().into_iter().rev()) {
        let one = match bit {
            '0' => 0,
            '1' => 1,
            name => {
                let field = left.iter_mut().find(|(f, _)| *f == name);
                let (_, number) = field.unwrap_or_else(|| panic!("{syntax}: {name} is missing"));
                let lowest = *number & 1;
                *number >>= 1;
                lowest
            }
        };
        value |= one << at;
    }
    assert!(left.iter().all(|&(_, n)| n == 0), "{syntax}: {fields:x?}");
    if row.wide {
        vec![(value >> 16) as u16, value as u16]
    } else {
        vec![value as u16]
    }
}
