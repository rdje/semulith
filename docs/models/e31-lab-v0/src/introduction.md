# Introduction

`e31-lab-v0` is a model of SiFive's **E31**, the processor in the FE310-G002 microcontroller. It is a RISC-V processor of 32 bits: the base instructions,
multiplication and division, atomics, and the compressed forms that make small programs small. It has two modes, machine and user. In place of address
translation it has eight protected regions, with which machine mode keeps a program in user mode inside its own memory.

The FE310 sits on SiFive's HiFive1 board. This unit is the processor alone. The chip around it, with its memories, timer, interrupt controller and devices,
is work of its own (`MCU-FE310`).

It is the project's first 32-bit processor. The [64-bit one](../../rv64gc-lab-v0/src/introduction.md) runs Linux; this one is for the other end, programs of
some kilobytes that own the machine they run on.

`DOSSIER.md` beside the definition has the processor on one page.

> **Status: experimental.** A second reading of the specification and two simulators that others wrote agree with the model on 30 test programs. No gate
> has judged the unit, and no decision releases it.
