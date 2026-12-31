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

There is no operating system and no device here, only memory, so a program cannot print anything or end the run. The run ends after the steps that you
give it. A program for the Raspberry Pi Pico 2 needs the chip's memories and devices, which come with the chip.

A program that counts cycles has to write 0 to `mcountinhibit` first. After a reset the counters stand still.
