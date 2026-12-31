# Running a program

A program for this processor is an ELF file of 32 bits, linked for memory at `0x8000_0000`. It starts in machine mode with every register at zero, so the
first thing it needs is a stack:

```text
.globl _start
_start:
    lui sp, 0x80010
    call main
1:  wfi
    j 1b
```

With LLVM's compiler and linker, and a C file with a `main`:

```text
clang --target=riscv32-unknown-elf -march=rv32ima_zicsr_zifencei_zba_zbb_zbs_zbkb_zca_zcb_zcmp -mabi=ilp32 -O2 -ffreestanding -c hello.c start.s
ld.lld --image-base=0x80000000 -o hello.elf start.o hello.o
semulith run hello.elf --profile hazard3-lab-v0 --steps 100
```

The `-march` is the one that the data sheet gives. The command prints each step: the mode, the address, and the registers that changed. With `--trace-stores`
it prints each store as well.

## Without a compiler

A short program needs no compiler. Put this into a file `add.s`:

```text
        la    a0, two           # the address, with two instructions
        lw    a0, (a0)
        addi  a0, a0, 40
        ebreak
two:    .word 2
```

```sh
cargo run --release -p semulith-core --example riscv_text add.s
```

It prints the bytes of the program at address 0. In Rust, `semulith_core::asm::assemble(&hart, address, text)` gives them for any address, and the same call works
for the E31. The text is that of the usual assemblers, with the short names of the manual such as `mv`, `ret`, `bnez` and `csrw`. It knows the instructions of the
processor and no others, `h3.bextm` and its neighbours too. The instructions of two bytes have no text; `.half` writes one. LLVM's assembler makes the same bytes.

## Interrupts

The core has an interrupt controller with 52 lines. To let line 46 in, a program enables it, gives it a priority, and opens the external interrupt:

```text
    li   a0, (1 << (46 % 16 + 16)) | (46 / 16)
    csrs 0xbe0, a0          # meiea: enable line 46
    li   a0, (3 << (4 * (46 % 4) + 16)) | (46 / 4)
    csrs 0xbe3, a0          # meipra: priority 3 of 15
    li   a0, 1 << 11
    csrs mie, a0            # the external interrupt
    csrsi mstatus, 8        # and interrupts at all
```

The upper half of the operand has the bits, and its five low bits say which part of the array they belong to. The handler asks `meinext` which line it is, and
gets four times the number:

```text
    csrr a0, 0xbe4          # 46 * 4, or a negative number if there is none
```

A program can force a line by itself with `meifa`, at `0xbe2`, in the same way as it enables one. The lines 46 to 51 of the chip have no device and exist for
that. A program in Rust that holds the processor drives the lines from outside: `hart.drive(Inputs { external_lines: 1 << 46, ..Inputs::default() })`.

A handler that lets other interrupts in has to save `meicontext`, at `0xbe5`, and write it back before its `mret`. The test program `irq-nested.s` shows a
complete one.

## What is around it

There is no operating system and no device here, only memory, so a program cannot print anything or end the run. The run ends after the steps that you
give it. A program for the Raspberry Pi Pico 2 needs the chip's memories and devices, which come with the chip.

A program that counts cycles has to write 0 to `mcountinhibit` first. After a reset the counters stand still.
