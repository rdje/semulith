# Introduction

`spi-nor-lab-v0` is a **serial flash memory**, the part beside a microcontroller that holds its programs. The chip has a few lines to it and speaks to it in
commands: read from here on, erase this block, program this page. SiFive's FE310-G002 can show the whole memory in its own address map and run a
program right from there.

The dossier, `profiles/spi-nor-lab-v0/`, is the memory's **contract**: seventeen commands and 39 rules, 13 of which record something that the data sheet
leaves open or to the type of the memory. The model is `crates/semulith-board/src/flash.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** It follows the data sheet of the W25Q128JV. The memory on the HiFive1 Rev B comes from another maker, and its data sheet is
> not here yet.
