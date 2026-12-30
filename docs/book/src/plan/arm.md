# Every Arm processor

Semulith shall run programs for every Arm processor, of all families. This page says what that means, how far it is, and what is missing. The work is the task
tree `ARM-ALL`.

Arm has sold hundreds of processors, and they share few architectures. An architecture says what a program sees: the instructions, the registers, how an
exception begins. A processor adds the choices that its architecture leaves open, a few registers of its own, and its timing. So Semulith has one engine for each
architecture, and a processor is that engine with options.

| Architecture | Processors | State | Manuals that are missing | Judge |
| --- | --- | --- | --- | --- |
| Armv6-M | Cortex-M0, M0+, M1 | in work: the M0+ first, for the Raspberry Pi Pico | none | QEMU: M0 |
| Armv7-M | Cortex-M3, M4, M7 | in work: the M4 first, for the micro:bit V2; the M4 is a unit, `cortex-m4-lab-v0` | none | QEMU: M3, M4, M7 |
| Armv8-M | Cortex-M23, M33, M35P, M52, M55, M85 | planned | the M35P's | QEMU: M33, M55 |
| Armv8-A and Armv9-A, 64-bit | Cortex-A34 to A78, A510 and later, Cortex-X, Neoverse | planned: the A76 first | those of the A34, the A65, the Neoverse V2 and the newest ones | QEMU: twelve of them, the A76 among them |
| Armv7-A, and 32-bit Armv8-A | Cortex-A5, A7, A8, A9, A12, A15, A17, A32 | planned: the A8 first | the A12's | QEMU: A7, A8, A9, A15 |
| Armv7-R | Cortex-R4, R5, R7, R8 | planned | none | QEMU: R5 |
| Armv4 to Armv6 | ARM7, ARM9, ARM10, ARM11, StrongARM | planned: the ARM926 first | those of the ARM10 and of StrongARM | QEMU: ARM926, ARM946, ARM1026, ARM1136, ARM1176, SA-1100, SA-1110 |
| Armv8-R | Cortex-R52, R82 | planned | none | QEMU: R52 |
| before Armv4 | ARM1 to ARM6, ARM7DI, ARM710a | planned | all but those of the ARM7DI and the ARM710a | none yet |

"Planned" means that nothing runs yet. A processor counts as supported when it has its row in [the collection of models](../models.md), and not before.

## The Cortex-M4 so far

The engine runs all 385 encodings of the Cortex-M4, for whole numbers, signals and floating point, with exceptions, faults, both stacks, privilege, the protection of memory and the addresses of single bits.
3,600 random programs gave the same registers as QEMU's Cortex-M4 at each of 17,401,498 states.

You cannot run a program of your own on it yet, because no board has it. The board to come is the micro:bit V2. Before that come the devices
of the chip.

You can write a program for it as text, and see its bytes. Put this into a file `add.s`:

```text
        movs  r0, #40
        ldr   r1, =two          @ the address comes from a pool behind the program
        ldr   r1, [r1]
        cmp   r1, #10
        it    lt
        addlt r0, r0, r1
        bkpt  #0
        .ltorg
two:    .word 2
```

```sh
cargo run --release -p semulith-armv7m --example thumb2_text add.s
```

The text is that of the usual assemblers, and LLVM's makes the same bytes. Without a file the program lists the instructions of the processor.

The floating-point unit gives the same results and flags as a real Arm processor in 25 million cases. If your computer has such a processor, as an Apple Mac does,
you can repeat this with other cases; the two numbers are a seed and how many thousand cases each operation gets:

```sh
cargo run --release -p semulith-armv7m --example judge_float 7 100
```

The processor has a book of its own, in `docs/models/cortex-m4-lab-v0/`. 82 rules say what it does and where the manual says so, and 27 small programs hold it to them. What each
of their 1,272 steps changes was worked out by hand from Arm's manuals before the program ran. The programs are in `profiles/cortex-m4-lab-v0/guests/`, as text that you can read,
change and assemble. To see all of them run:

```sh
cargo test -p semulith-armv7m guests
```

What the engine does where Arm's manual leaves a choice is written in the decision record `docs/decisions/decision_v7m-what-the-architecture-leaves-open.md`. These
things a program can notice are not modelled: an interrupt that breaks off an `LDM`, `STM` or division, an interrupt that overtakes the beginning of another,
floating-point instructions that go on beside the next ones, and the registers for tracing with their cycle counter.

## What a model of a processor is, and what it is not

- **What a program computes is exact.** Registers, memory, flags, exceptions and the order of events are what the manual says. Where the manual leaves a choice,
  the model's page says which one it takes.
- **Time is counted as the manual states it.** The small processors have a table of cycles, and the model follows it. For the large ones Arm publishes no such
  table, because their time depends on caches and on many instructions at once. There a model says what a program does, and not how long it takes.
- **A processor's own registers need its own manual.** The table names those that are missing; the others are held, and so is the manual of every architecture
  from Armv4 on. Without its manual a processor can follow its architecture, and its page then says so.

## Which size of work this is

The three architectures of the Cortex-M family are small and close to each other. The 64-bit architecture is the largest piece by far: its manual has 17,145 pages,
where that of the Cortex-M4 has 858. It comes in slices, and the first goal is Linux with a shell on a Cortex-A76.
