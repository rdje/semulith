# Boards with a microcontroller

On these boards a program does not begin in RAM. It is written into the flash memory, the power comes on, and the chip finds its own way to the program, as on a table in front of you. So you run the very file that you would
write onto the real board. If the two do not do the same, that is a mistake of the model.

## The HiFive1 Rev B

`hifive1b-lab-v0` is SiFive's board with the chip FE310-G002: a RISC-V processor of 32 bits, 16 KiB of RAM, 4 MiB of flash memory, a light in three colours, and a serial port to your terminal at 115,200 bits
a second.

### A first program

`examples/hifive1/` has a C program that greets, repeats what you type, and rests after Enter:

```c
{{#include ../../../../examples/hifive1/hello.c}}
```

`start.s` beside it is what runs before `main`, and `link.ld` says what goes where: the program to `0x2001_0000` in the flash memory, the variables into RAM. Any compiler for RISC-V builds it. With `clang` and
`ld.lld`:

```sh
cd examples/hifive1
FOR="--target=riscv32-unknown-elf -march=rv32imac_zicsr -mabi=ilp32"
clang $FOR -c start.s -o start.o
clang $FOR -mcmodel=medany -O2 -ffreestanding -c hello.c -o hello.o
ld.lld -T link.ld start.o hello.o -o hello.elf
```

`typed.script` is a file with two lines. It waits for the program's question and types an answer:

```text
wait >
type hi
```

```sh
semulith board run hello.elf --board hifive1b-lab-v0 --serial-script typed.script
```

```text
Hello from the HiFive1 Rev B
> hi
bye
board run: ended after 79440 steps; pc = 0x20010054, x10 = 0x0
the board was on for 0.012 s; 79182 cycles of the core's clock, now at 16000000 Hz
the green light went on 1 times, and is off
```

The program chose the clock of 16 MHz itself. It was on for 12 milliseconds of the board's own time, and the green light went on once. To type yourself, use `--serial-live FILE` in place of the script.

### What the command tells you

At a real board some mistakes are hard to find, because nothing is to be seen. The command says when characters came at a rate that the terminal does not read, when the program used a block of the chip that has
no model, and when the flash memory ignored a command because it was busy or not enabled.

### What to know

- **The file has 32 bits and begins at `0x2001_0000`,** behind the boot program that the board is sold with, or at `0x2000_0000` in its place. Another one is refused, with the reason.
- **Nothing is in RAM when the power comes on.** A program copies its variables there itself, as `start.s` does. A file that wants to load something there is refused.
- **A program ends** when it stays where it is and nothing can come any more: no interrupt, no watchdog, no waking, no character. The exit status is 0 then. With a trap and no handler it has crashed, and the status is 1.
- **The board starts again by itself** when the watchdog bites or the program asks for it, so there is no `--restarts`.
- **Not there yet:** the radio module, the I²C block, `--save`, snapshots, `semulith board hardware` and `semulith board probe`.
