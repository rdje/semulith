# Introduction

`spi-nor-lab-v0` is a **serial flash memory**, the part beside a microcontroller that holds its programs. The chip has a few lines to it and speaks to it in
commands: read from here on, erase this block, program this page. SiFive's FE310-G002 can show the whole memory in its own address map and run a
program right from there. The RP2040 of a Raspberry Pi Pico does the same, with a cache between.

The dossier, `profiles/spi-nor-lab-v0/`, is the memory's **contract**: eighteen commands and 44 rules, 16 of which record something that the data sheet
leaves open or to the type of the memory. The model is `crates/semulith-board/src/flash.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** It follows the data sheet of the W25Q128JV, and that of the RP2040 for reads without a command. The data sheets of the
> memories on the HiFive1 Rev B and on the Raspberry Pi Pico are not here yet.
