//! A small machine for the tests: 64 KiB at 0, 64 KiB at 0x2000_0000, nothing elsewhere, and a word that fails on purpose.

use crate::{Options, Processor, Step};
use semulith_core::env::{BoundaryError, Environment, Failure, Request, Response};

/// A Cortex-M4 as a chip may order it: 40 interrupts of 16 priorities.
pub const M4: Options = Options {
    interrupts: 40,
    priority_bits: 4,
    ..Options::CORTEX_M4
};

/// Where the memory that can be written begins.
pub const RAM: u32 = 0x2000_0000;
/// The stack pointer after a reset.
pub const TOP: u32 = RAM + 0x8000;
/// Where the program begins.
pub const START: u32 = 0x400;
/// Exception n begins at HANDLERS + 0x20 n.
pub const HANDLERS: u32 = 0x800;

pub struct Machine {
    pub cpu: Processor,
    pub memory: Memory,
}

pub struct Memory {
    low: Vec<u8>,
    high: Vec<u8>,
    /// A word whose access fails.
    pub broken: Option<u32>,
    /// A word that can be read, but not written.
    pub read_only: Option<u32>,
    /// Every load and store: whether it wrote, its size and its address.
    pub accesses: Vec<(bool, u64, u32)>,
}

impl Memory {
    fn place(&mut self, addr: u64, bytes: u64) -> Result<&mut [u8], BoundaryError> {
        let fails = self.broken.is_some_and(|b| u64::from(b) & !3 == addr & !3);
        let (memory, base) = if addr < 0x2000_0000 {
            (&mut self.low, 0)
        } else {
            (&mut self.high, 0x2000_0000)
        };
        let at = usize::try_from(addr - base).expect("an address");
        let place = memory.get_mut(at..at + bytes as usize);
        place
            .filter(|_| !fails)
            .ok_or(BoundaryError::Target(Failure::AccessFault))
    }

    pub fn word(&mut self, addr: u32) -> u32 {
        let p = self.place(u64::from(addr), 4).expect("memory");
        u32::from_le_bytes([p[0], p[1], p[2], p[3]])
    }

    /// The halfword at `addr`, and 0 where nothing is.
    pub fn half(&mut self, addr: u32) -> u32 {
        let place = self.place(u64::from(addr), 2);
        place.map_or(0, |p| u32::from(u16::from_le_bytes([p[0], p[1]])))
    }

    pub fn set_word(&mut self, addr: u32, value: u32) {
        self.place(u64::from(addr), 4)
            .expect("memory")
            .copy_from_slice(&value.to_le_bytes());
    }

    /// Halfwords from `addr` on.
    pub fn put(&mut self, addr: u32, code: &[u16]) {
        for (i, h) in (0u32..).zip(code) {
            self.place(u64::from(addr + 2 * i), 2)
                .expect("memory")
                .copy_from_slice(&h.to_le_bytes());
        }
    }
}

impl Environment for Memory {
    fn request(&mut self, request: Request) -> Result<Response, BoundaryError> {
        Ok(match request {
            Request::FetchParcel { addr } => {
                let p = self.place(addr, 2)?;
                Response::FetchParcel(u16::from_le_bytes([p[0], p[1]]))
            }
            Request::Load { width, addr } => {
                self.accesses.push((false, width.bytes(), addr as u32));
                let p = self.place(addr, width.bytes())?;
                Response::Load(p.iter().rev().fold(0, |v, b| v << 8 | u64::from(*b)))
            }
            Request::Store { width, addr, data } => {
                self.accesses.push((true, width.bytes(), addr as u32));
                if self.read_only == Some(addr as u32) {
                    return Err(BoundaryError::Target(Failure::AccessFault));
                }
                let bytes = width.bytes() as usize;
                self.place(addr, width.bytes())?
                    .copy_from_slice(&data.to_le_bytes()[..bytes]);
                Response::StoreDone
            }
            _ => unreachable!("an Armv7-M processor does not ask {request:?}"),
        })
    }
}

impl Machine {
    /// A processor after its reset, with `code` at START and a table whose exception n begins at HANDLERS + 0x20 n with NOPs.
    pub fn new(options: Options, code: &[u16]) -> Self {
        let mut memory = Memory {
            low: vec![0; 1 << 16],
            high: vec![0; 1 << 16],
            broken: None,
            read_only: None,
            accesses: Vec::new(),
        };
        memory.set_word(0, TOP);
        memory.set_word(4, START | 1);
        for n in 2..56 {
            memory.set_word(4 * n, handler(n) | 1);
            memory.put(handler(n), &[0xBF00; 16]);
        }
        memory.put(START, code);
        let mut cpu = Processor::new(options);
        cpu.reset(&mut memory).expect("the contract");
        memory.accesses.clear();
        Self { cpu, memory }
    }

    /// A processor after its reset, with a whole program from address 0 on and nothing else in memory.
    pub fn with_image(options: Options, image: &[u16]) -> Self {
        let mut machine = Self::new(options, &[]);
        machine.memory.low.fill(0);
        machine.memory.put(0, image);
        machine
            .cpu
            .reset(&mut machine.memory)
            .expect("the contract");
        machine.memory.accesses.clear();
        machine
    }

    pub fn step(&mut self) -> Step {
        self.cpu.step(&mut self.memory).expect("the contract")
    }

    /// `n` steps that are all instructions.
    pub fn run(&mut self, n: usize) {
        for i in 0..n {
            let step = self.step();
            assert_eq!(step, Step::Instruction, "{i}, pc {:#x}", self.cpu.pc());
        }
    }

    /// A write as a program with privilege would do it.
    pub fn write(&mut self, addr: u32, value: u32) {
        let done = self.cpu.write_as(&mut self.memory, 4, addr, value, true);
        assert!(done.is_ok(), "{addr:#x}");
    }

    pub fn read(&mut self, addr: u32) -> u32 {
        let value = self.cpu.read_as(&mut self.memory, 4, addr, true);
        value.unwrap_or_else(|_| panic!("{addr:#x}"))
    }

    /// The registers R0 to R14, the address and the status word.
    pub fn state(&self) -> [u32; 17] {
        std::array::from_fn(|n| match n {
            15 => self.cpu.pc(),
            16 => self.cpu.xpsr(),
            _ => self.cpu.r(n as u32),
        })
    }

    /// The eight words of a frame.
    pub fn frame(&mut self, sp: u32) -> [u32; 8] {
        std::array::from_fn(|i| self.memory.word(sp + 4 * i as u32))
    }
}

/// Where exception `n` begins.
pub fn handler(n: u32) -> u32 {
    HANDLERS + 0x20 * n
}
