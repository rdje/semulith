# What the materials do not contain

## What the manual leaves open

7 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Two of them matter most.

**What a device controls at its pin.** "Fixed in the hardware on a per-IOF basis", says the manual, without a list. The chip that composes
the block has to say it for each device. In the model every function carries that answer with it.

**What a pin has that nothing drives.** A real one floats. In the model it is 0, always, so a program that forgets a pull-up works by
accident at one level only.

## What surprises a program

- `low_ip` is set at every pin soon after a reset, because no input is enabled and a pin that is not let in counts as 0. A driver that
  enables low levels has to clear the bits first.
- Enabling the input of a pin that is high is a rise.
- "At reset, all pins are set as inputs" (§17.5) does not mean that they can be read: `input_en` is 0.

## What the model does not have

- **Time.** A level is seen at once. The figure has three stages of flip-flops, and the text says only that a pulse can be too short.
- **Currents.** `ds` keeps what is written and does nothing. A pin that is driven from both sides has the chip's level, and the board can ask
  which pins these are.
