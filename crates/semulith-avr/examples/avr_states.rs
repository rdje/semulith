//! The registers before each step of a program image, one line each: `avr_states IMAGE STEPS`. For comparisons with other simulators.
//!
//! The machine is the ATmega328P without its devices, as QEMU has it: the ports read as 0, and so does everything behind the memory.
use semulith_avr::{Bus, Options, Processor, Step};
use std::io::Write;

struct Machine {
    program: Vec<u16>,
    memory: Vec<u8>,
    /// The program asked for a device that the other simulator may have.
    device: bool,
}

const MEMORY: std::ops::Range<u16> = 0x0100..0x0900;
const PORTS: std::ops::Range<u16> = 0x0023..0x002C;

impl Machine {
    fn asks(&mut self, address: u16) {
        self.device |= address < MEMORY.start && !PORTS.contains(&address);
    }
}

impl Bus for Machine {
    fn fetch(&mut self, word: u16) -> u16 {
        self.program.get(usize::from(word)).copied().unwrap_or(0)
    }

    fn load(&mut self, address: u16) -> u8 {
        self.asks(address);
        let at = usize::from(address.wrapping_sub(MEMORY.start));
        self.memory.get(at).copied().unwrap_or(0)
    }

    fn store(&mut self, address: u16, value: u8) {
        self.asks(address);
        let at = usize::from(address.wrapping_sub(MEMORY.start));
        if let Some(place) = self.memory.get_mut(at) {
            *place = value;
        }
    }
}

fn main() {
    let mut words = std::env::args().skip(1);
    let image = words.next().expect("states IMAGE STEPS");
    let steps: u64 = words
        .next()
        .and_then(|n| n.parse().ok())
        .expect("a number of steps");
    let image = std::fs::read(image).expect("the image can be read");
    let mut machine = Machine {
        program: image
            .chunks(2)
            .map(|two| u16::from_le_bytes([two[0], *two.get(1).unwrap_or(&0)]))
            .collect(),
        memory: vec![0; MEMORY.len()],
        device: false,
    };
    let mut cpu = Processor::new(Options {
        program_words: 1 << 14,
        stack: MEMORY.end - 1,
        debugger: false,
    });
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for _ in 0..steps {
        write!(out, "{:04x} {:04x} {:02x}", cpu.pc(), cpu.sp(), cpu.sreg()).expect("written");
        for register in cpu.registers() {
            write!(out, " {register:02x}").expect("written");
        }
        writeln!(out).expect("written");
        let step = cpu.step(&mut machine);
        if step != Step::Instruction || machine.device {
            let why = if machine.device {
                "a device"
            } else {
                "no instruction"
            };
            writeln!(out, "stopped: {why}").expect("written");
            return;
        }
    }
}
