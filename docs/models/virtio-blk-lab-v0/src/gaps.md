# What the materials do not contain

## What the specification leaves open

Twenty-one rules are open points. Some are choices that every machine makes: how large the queue is, which optional features there are, when a
request is carried out. The others are mistakes of a driver. The specification forbids them and does not say what the device does then. The
dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the device answers each with exactly one decision.

Two of them deserve a second look. A write that no flush has followed may be lost when the power goes, and here it always is. And a read that
fails returns the length 0. The status byte was written, but the data before it were not, and the specification lets the length count
only what was written from the beginning.

## What the model does not have

- **A write to memory that the processor hears of.** The device writes to the machine's memory by itself. RISC-V says that a
  store-conditional must not succeed if a device has written to the same place since the load-reserved. The board has to report every write of the disk to the processor, between two of its
  steps (`ArchitecturalState::memory_written`, contract version 7 of `rv64gc-lab-v0`). No board does so yet, since none has the disk.
- **Time.** The device does not know how long a real disk takes. The board decides when it works.
- **The optional features**: several queues, discarding, a cache that the driver can switch, tables of descriptors behind a descriptor, the packed queue format.
- **The legacy interface**, which has another layout. A driver from before 2016 may know nothing else.
