# What the materials do not contain

## What the product specification leaves open

6 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. One may matter to a program.

**A channel that is disabled just after its event.** Between an event and its task there is one period of the clock. The product specification
does not say whether the task still starts when the channel is disabled in this time. In the model it does.

## What the model does not have

- **The devices.** The model knows addresses only. Which events and tasks they belong to, the chip decides.
- **Events without a clock.** Some events come while the clock of 16 MHz does not run. How the clock is woken belongs to the clock device.
