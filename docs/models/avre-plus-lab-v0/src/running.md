# Running a program on it

The easiest way is the board. `semulith board run --board uno-r3-lab-v0 PROGRAM` runs a program for the Arduino UNO, from an ELF file or from the `.hex`
file that the Arduino software writes. The chapter on microcontrollers in the project's book shows it from the first line of C to the answer on the
serial port.

To see what single instructions do, write them as text and let the crate `semulith-avr` run them step by step. This program is in the repository:

```sh
cargo run -p semulith-avr --example avr_first_steps
```

It prints the pair of registers R25 and R24 and the flags after each of three steps:

```text
00ff, flags 00000000
7fff, flags 00000000
8000, flags 00001100
```

The last sum is too large for a signed number of 16 bits, so it became negative: the flags N and V say so. The whole program:

```rust,ignore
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
```

The three functions of `Bus` are what a processor asks of the chip around it. There are more, for interrupts, the sleep and single bits, and each of them has an answer of its own if
you say nothing. The documentation of the crate has them all.

**What the text can have:** the instructions as the manual writes them, labels, `;` for a comment, `$` between two statements of a line, `.word`, `.byte`,
`.ascii`, `.org`, `.equ`, and `lo8(x)`, `hi8(x)` and `pm(x)` for the bytes and the word address of a label. Every address in a text counts bytes. The
documentation of the module `asm` has the whole list.
