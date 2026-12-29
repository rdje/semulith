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
clang --target=riscv32-unknown-elf -march=rv32imac_zicsr -mabi=ilp32 -O2 -ffreestanding -c hello.c start.s
ld.lld --image-base=0x80000000 -o hello.elf start.o hello.o
semulith run hello.elf --profile e31-lab-v0 --steps 100
```

The command prints each step: the mode, the address, and the register that changed. With `--trace-stores` it prints each store as well.

There is no operating system and no device here, only memory, so a program cannot print anything or end the run. The run ends after the steps that you
give it. The chip's own memories and its serial port come with the chip.
