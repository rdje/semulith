# Introduction

`hazard3-lab-v0` is a model of the **Hazard3**, the RISC-V processor in Raspberry Pi's RP2350 microcontroller. The Raspberry Pi Pico 2 has this chip. It carries
two Arm processors and two of these, and a program is built for one kind or the other.

It is a RISC-V processor of 32 bits like the [E31](../../e31-lab-v0/src/introduction.md), and it knows 52 instructions more. Some work on single bits or count
them. Some are short forms of common instructions. And some store or load several registers at once, which makes the beginning and the end of a function
two bytes long.

It also has an interrupt controller of its own, with 52 lines and 16 priorities. [Running a program](running-a-program.md) shows how to use it.

This unit is one processor alone. The chip around it, with its memories, timer, interrupt controller and devices, is work of its own (`MCU-RP2350`).

`DOSSIER.md` beside the definition has the processor on one page.

> **Status: experimental.** A second reading of the documents and two simulators that others wrote agree with the model on 44 test programs. Parts of the
> core are missing, and [the gaps](gaps.md) name them. No gate has judged the unit, and no decision releases it.
