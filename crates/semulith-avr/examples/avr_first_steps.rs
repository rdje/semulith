// Three instructions on the AVR processor, step by step. The page "Running a program on it" of the unit's book shows this file.
use semulith_avr::{asm, Bus, Options, Processor};

/// What the processor has around it: a memory for the program and one for the data.
struct Memory {
    program: Vec<u16>,
    data: Vec<u8>,
}

impl Bus for Memory {
    fn fetch(&mut self, word: u16) -> u16 {
        self.program.get(usize::from(word)).copied().unwrap_or(0)
    }

    fn load(&mut self, address: u16) -> u8 {
        self.data[usize::from(address)]
    }

    fn store(&mut self, address: u16, value: u8) {
        self.data[usize::from(address)] = value;
    }
}

fn main() {
    let text = "
        ldi r24, 0xff
        ldi r25, 0x7f    ; together 0x7FFF, the largest signed number of 16 bits
        adiw r24, 1
    ";
    let program = asm::assemble(0, text).expect("a program").halfwords();
    let data = vec![0; 0x10000];
    let mut memory = Memory { program, data };
    let mut cpu = Processor::new(Options {
        program_words: 1 << 14,
        stack: 0x08FF,
        debugger: false,
    });
    for _ in 0..3 {
        cpu.step(&mut memory);
        let [low, high] = [24, 25].map(|n| cpu.registers()[n]);
        println!("{high:02x}{low:02x}, flags {:08b}", cpu.sreg());
    }
    assert_eq!(cpu.registers()[24..26], [0x00, 0x80]);
    assert_eq!(cpu.sreg(), 0b0000_1100, "V and N: it became negative");
    assert_eq!(cpu.cycles(), 4, "ADIW takes two cycles");
}
