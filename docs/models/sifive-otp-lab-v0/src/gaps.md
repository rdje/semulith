# What the materials do not contain

## What the manual leaves open

17 of the 28 rules are open points, more than for any other device of the chip. The chapter gives the procedure for the programming
in nine steps and refers for the rest to the data sheet of the memory, which it does not name. The dossier's `DOSSIER.md` lists what
the model does for each, and a board that composes the block answers each with exactly one decision.

**A wrong pulse.** The manual says that the steps have to be followed exactly, and not what happens otherwise. On a chip a bit may be weak
or the memory damaged. In the model such a pulse programs nothing, so a program with a mistake finds its bits missing.

**How a word is read back.** The procedure checks each bit, and does not say with which signals. In the model `otp_q` always shows the word
that `otp_a` names.

**Seven registers with a name and nothing else.** `otp_oe`, `otp_sel`, `otp_we`, `otp_mr` and `otp_vrren` are kept and do nothing.
`otp_mpp` and `otp_vppen` have to be 0 for a pulse, although the second is called an enable.

## What the model does not have

- **Weak bits.** The procedure repeats the programming of bits that fail with a margin. Here no bit fails.
- **What the factory writes.** The manual says that the calibration of the fast clock is stored in this memory, and not where.
- **Damage.** The manual warns of it.
