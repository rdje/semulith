# What the materials do not contain

## The right data sheets

The HiFive1 Rev B carries an IS25LP032D with 32 Mbit. The project has the data sheet of a memory of the same kind by another maker, the W25Q128JV with
128 Mbit. The commands of the model are the ones that such memories share. Where makers may differ the dossier says so, and the request
`REQ-FLASH-IS25LP032D` asks for the missing data sheet. The Raspberry Pi Pico has a smaller sister of the W25Q128JV, the W25Q16JV, and `REQ-FLASH-W25Q16JV` asks for that one.

## What the data sheet leaves open

16 of the 44 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the memory answers
each with exactly one decision.

**A command in another form.** Each command has its lines, its pause and its length. On a real memory a pause that is one clock too short gives shifted
bits. In the model such a command gives nothing, and the model counts it.

**A read without its command.** A read over two or four lines can say with its mode bits that the next one begins with its address. The data sheet of the
W25Q128JV does not speak of it, and that of the RP2040 relies on it. In the model it is a property of the type: the memory of a HiFive1 Rev B does not do
it, since nothing at hand says that it does.

**Programming twice.** The data sheet asks for an erased place. In the model a second programming turns more ones into zeros, as is usual for
flash memories, and never a zero into a one.

**A reset during a write.** One section says that it ends the write, and another that every command is ignored. The model ignores it.

## What the model does not have

- **Its name.** A program that asks the memory for its maker and type (9Fh, 90h, ABh, 5Ah) gets no answer, because the answer is the part's own.
- **Settings.** The second and third status register, the protection of blocks and the bit that allows four lines are not there. The model
  protects nothing and allows four lines.
- **Suspending a write**, saving power, the security registers and reading in a circle.
- **Wear.** A real block bears about 100,000 erasures.
