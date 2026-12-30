# DOSSIER — `rp2040-sio-lab-v0` (EXPERIMENTAL)

The **block for both processors** of Raspberry Pi's RP2040, which the data sheet calls SIO. Opened by `MCU-RP2040.2` (`2026-12-30`,
[`docs/tasks/MCU-RP2040.md`](../../docs/tasks/MCU-RP2040.md)): a program
sets and reads pins with it, divides with it, and the two processors talk to each other through it.

## The block

Offsets from the block's base, which the chip puts at `0xD000_0000`. Only the two processors reach it, and it is there once: the places at which a
write changes single bits of other blocks do not exist here.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `cpuid` | which processor asks |
| `0x004` | `gpio_in` | the levels at the pins |
| `0x008` | `gpio_hi_in` | those at the pins of the flash memory |
| `0x010` | `gpio_out` | the levels that are asked for |
| `0x014` | `gpio_out_set` | sets bits of it |
| `0x018` | `gpio_out_clr` | clears bits of it |
| `0x01c` | `gpio_out_xor` | toggles bits of it |
| `0x020` | `gpio_oe` | which pins are driven |
| `0x024` | `gpio_oe_set` | sets bits of it |
| `0x028` | `gpio_oe_clr` | clears bits of it |
| `0x02c` | `gpio_oe_xor` | toggles bits of it |
| `0x030` | `gpio_hi_out` | the levels for the flash memory |
| `0x034` | `gpio_hi_out_set` | sets bits of it |
| `0x038` | `gpio_hi_out_clr` | clears bits of it |
| `0x03c` | `gpio_hi_out_xor` | toggles bits of it |
| `0x040` | `gpio_hi_oe` | which of its pins are driven |
| `0x044` | `gpio_hi_oe_set` | sets bits of it |
| `0x048` | `gpio_hi_oe_clr` | clears bits of it |
| `0x04c` | `gpio_hi_oe_xor` | toggles bits of it |
| `0x050` | `fifo_st` | the state of the two mailboxes |
| `0x054` | `fifo_wr` | a word for the other processor |
| `0x058` | `fifo_rd` | a word from the other processor |
| `0x05c` | `spinlock_st` | which locks are taken |
| `0x060` | `div_udividend` | the dividend, without a sign |
| `0x064` | `div_udivisor` | the divisor, without a sign |
| `0x068` | `div_sdividend` | the dividend, with a sign |
| `0x06c` | `div_sdivisor` | the divisor, with a sign |
| `0x070` | `div_quotient` | the quotient |
| `0x074` | `div_remainder` | the remainder |
| `0x078` | `div_csr` | whether the results are there, and whether something was written |
| `0x080` | `interp0_accum0` | the first accumulator |
| `0x084` | `interp0_accum1` | the second accumulator |
| `0x088` | `interp0_base0` | the first base |
| `0x08c` | `interp0_base1` | the second base |
| `0x090` | `interp0_base2` | the third base |
| `0x094` | `interp0_pop_lane0` | the first result, which is put back |
| `0x098` | `interp0_pop_lane1` | the second result, which is put back |
| `0x09c` | `interp0_pop_full` | the full result; the two others are put back |
| `0x0a0` | `interp0_peek_lane0` | the first result |
| `0x0a4` | `interp0_peek_lane1` | the second result |
| `0x0a8` | `interp0_peek_full` | the full result |
| `0x0ac` | `interp0_ctrl_lane0` | what the first lane does |
| `0x0b0` | `interp0_ctrl_lane1` | what the second lane does |
| `0x0b4` | `interp0_accum0_add` | is added to the first accumulator; reads what the first lane gives |
| `0x0b8` | `interp0_accum1_add` | is added to the second one; reads what the second lane gives |
| `0x0bc` | `interp0_base_1and0` | both of the first two bases |
| `0x0c0` | `interp1_accum0` | the first accumulator |
| `0x0c4` | `interp1_accum1` | the second accumulator |
| `0x0c8` | `interp1_base0` | the first base |
| `0x0cc` | `interp1_base1` | the second base |
| `0x0d0` | `interp1_base2` | the third base |
| `0x0d4` | `interp1_pop_lane0` | the first result, which is put back |
| `0x0d8` | `interp1_pop_lane1` | the second result, which is put back |
| `0x0dc` | `interp1_pop_full` | the full result; the two others are put back |
| `0x0e0` | `interp1_peek_lane0` | the first result |
| `0x0e4` | `interp1_peek_lane1` | the second result |
| `0x0e8` | `interp1_peek_full` | the full result |
| `0x0ec` | `interp1_ctrl_lane0` | what the first lane does |
| `0x0f0` | `interp1_ctrl_lane1` | what the second lane does |
| `0x0f4` | `interp1_accum0_add` | is added to the first accumulator; reads what the first lane gives |
| `0x0f8` | `interp1_accum1_add` | is added to the second one; reads what the second lane gives |
| `0x0fc` | `interp1_base_1and0` | both of the first two bases |
| `0x100` | `spinlock0` | the lock 0: a read takes it, and a write releases it |
| `0x104` | `spinlock1` | the lock 1: a read takes it, and a write releases it |
| `0x108` | `spinlock2` | the lock 2: a read takes it, and a write releases it |
| `0x10c` | `spinlock3` | the lock 3: a read takes it, and a write releases it |
| `0x110` | `spinlock4` | the lock 4: a read takes it, and a write releases it |
| `0x114` | `spinlock5` | the lock 5: a read takes it, and a write releases it |
| `0x118` | `spinlock6` | the lock 6: a read takes it, and a write releases it |
| `0x11c` | `spinlock7` | the lock 7: a read takes it, and a write releases it |
| `0x120` | `spinlock8` | the lock 8: a read takes it, and a write releases it |
| `0x124` | `spinlock9` | the lock 9: a read takes it, and a write releases it |
| `0x128` | `spinlock10` | the lock 10: a read takes it, and a write releases it |
| `0x12c` | `spinlock11` | the lock 11: a read takes it, and a write releases it |
| `0x130` | `spinlock12` | the lock 12: a read takes it, and a write releases it |
| `0x134` | `spinlock13` | the lock 13: a read takes it, and a write releases it |
| `0x138` | `spinlock14` | the lock 14: a read takes it, and a write releases it |
| `0x13c` | `spinlock15` | the lock 15: a read takes it, and a write releases it |
| `0x140` | `spinlock16` | the lock 16: a read takes it, and a write releases it |
| `0x144` | `spinlock17` | the lock 17: a read takes it, and a write releases it |
| `0x148` | `spinlock18` | the lock 18: a read takes it, and a write releases it |
| `0x14c` | `spinlock19` | the lock 19: a read takes it, and a write releases it |
| `0x150` | `spinlock20` | the lock 20: a read takes it, and a write releases it |
| `0x154` | `spinlock21` | the lock 21: a read takes it, and a write releases it |
| `0x158` | `spinlock22` | the lock 22: a read takes it, and a write releases it |
| `0x15c` | `spinlock23` | the lock 23: a read takes it, and a write releases it |
| `0x160` | `spinlock24` | the lock 24: a read takes it, and a write releases it |
| `0x164` | `spinlock25` | the lock 25: a read takes it, and a write releases it |
| `0x168` | `spinlock26` | the lock 26: a read takes it, and a write releases it |
| `0x16c` | `spinlock27` | the lock 27: a read takes it, and a write releases it |
| `0x170` | `spinlock28` | the lock 28: a read takes it, and a write releases it |
| `0x174` | `spinlock29` | the lock 29: a read takes it, and a write releases it |
| `0x178` | `spinlock30` | the lock 30: a read takes it, and a write releases it |
| `0x17c` | `spinlock31` | the lock 31: a read takes it, and a write releases it |

The expected reads in `expectations/cores.expected.sexp` were derived from the data sheet by hand, before a program ran. Those in
`expectations/printed.expected.sexp` are what the data sheet prints below its programs. The model is `crates/semulith-board/src/rp2040_sio.rs`, and the rules that
all devices of the chip share are in `crates/semulith-board/src/rp2040_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `ACCESS-OTHER` | a misaligned access, or one of more than 32 bits | refused |
| `RESERVED` | an offset that the map does not name | reads 0, ignores the write, and counts it |
| `RESERVED-BITS` | the reserved bits | read 0 and ignore writes |
| `FIFO-DELAY` | how soon the other processor can read a word | at once |
| `FIFO-EMPTY-DATA` | a read of an empty mailbox | 0 |
| `FIFO-CLEAR-ZERO` | a write of 0 to the flags of the mailboxes | leaves them, as the table says |
| `DIVIDE-EARLY` | a result before the calculation is complete | reads what it did before |
| `DIVIDE-ZERO` | a division by 0 | gives the largest quotient, with the sign that it should have, and leaves the dividend |
| `DIVIDE-OVERFLOW` | the smallest number by -1 | gives the smallest number, and leaves 0 |
| `DIVIDE-CANCEL` | the other result after a write to one | reads what it did before the calculation |
| `LANE-ORDER` | a mask whose end lies before its beginning | nothing passes |
| `FORCE-FULL` | `FORCE_MSB` in the full result and in the value of a lane | does not show |
| `ADD-SIGN` | the 24 bits that are added to an accumulator | have no sign |
| `CLAMP-ORDER` | limits in the wrong order | the upper one counts first |
| `OVERFLOW-CROSS` | the flags for left out bits, of a lane that works on the other accumulator | look at the one that it works on |

## State and scope

The model holds what the processors have written, the locks and the words on their way ([`state.sexp`](state.sexp)). With each access it is
told which processor asks. It is told the levels at the pins and how many cycles have passed, and it says which pins are driven, how, and
whether a processor is interrupted.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 60 rules: 45 the data sheet states, 15 that a board has to answer |
| `contract-obligations.sexp` | the same 60 as promises, each with a positive and a negative check in `crates/semulith-board/src/rp2040_sio/checks.rs` |
| `expectations/` | 22 steps in 2 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
