# What the materials do not contain

## What the specification leaves open

Thirteen rules are open points. Some are sizes that every machine chooses: how many sources, contexts and priority bits there are. Others are
cases that the text does not name: an access of another width, a store to the pending bits, a completion of something that was not claimed.
The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each with exactly one decision.

Two of them deserve a second look. The text never says what a reset does, so a driver has to write every register before it uses the block. The
model starts with all of them at 0, and a driver that forgets one gets no interrupt. And the text does not say outright that a source of
priority 0 cannot be claimed. It says that such a source never interrupts, and the model follows that.

## What the model does not have

- **Edge-triggered sources.** Every source follows a level. A board with a device that sends pulses would need a gateway that remembers them.
- **Message-signalled interrupts.** The specification names them and leaves their form to the platform.
- **A delay.** A notification follows its cause at once. On hardware a hart may see it a little later.
- **The successors.** RISC-V's newer interrupt architecture (APLIC and IMSIC) is another specification. This unit makes no claim about it.
