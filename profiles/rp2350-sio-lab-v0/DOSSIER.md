# DOSSIER — `rp2350-sio-lab-v0` (EXPERIMENTAL)

The **block for both processors** of Raspberry Pi's RP2350, which the data sheet calls SIO, in the revisions A3 and A4 of the chip. Opened by `MCU-RP2350.2` (`2026-12-31`,
[`docs/tasks/MCU-RP2350.md`](../../docs/tasks/MCU-RP2350.md)): a program
sets and reads pins with it, the two processors talk to each other through it, and it has the timer that the RISC-V standard asks for.

## The block

Offsets from the block's base, which the chip puts at `0xD000_0000`. Only the two processors reach it, and it is there once: the places at which a
write changes single bits of other blocks do not exist here. The secure side reaches the view of the other one `0x2_0000` further.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `cpuid` | which processor asks |
| `0x004` | `gpio_in` | the levels at the first 32 pins |
| `0x008` | `gpio_hi_in` | those at the other pins |
| `0x010` | `gpio_out` | the levels that are asked for |
| `0x014` | `gpio_hi_out` | the levels that are asked for, for the other pins |
| `0x018` | `gpio_out_set` | sets bits of it |
| `0x01c` | `gpio_hi_out_set` | sets bits of it, for the other pins |
| `0x020` | `gpio_out_clr` | clears bits of it |
| `0x024` | `gpio_hi_out_clr` | clears bits of it, for the other pins |
| `0x028` | `gpio_out_xor` | toggles bits of it |
| `0x02c` | `gpio_hi_out_xor` | toggles bits of it, for the other pins |
| `0x030` | `gpio_oe` | which pins are driven |
| `0x034` | `gpio_hi_oe` | which pins are driven, for the other pins |
| `0x038` | `gpio_oe_set` | sets bits of it |
| `0x03c` | `gpio_hi_oe_set` | sets bits of it, for the other pins |
| `0x040` | `gpio_oe_clr` | clears bits of it |
| `0x044` | `gpio_hi_oe_clr` | clears bits of it, for the other pins |
| `0x048` | `gpio_oe_xor` | toggles bits of it |
| `0x04c` | `gpio_hi_oe_xor` | toggles bits of it, for the other pins |
| `0x050` | `fifo_st` | the state of the two mailboxes |
| `0x054` | `fifo_wr` | a word for the other processor |
| `0x058` | `fifo_rd` | a word from the other processor |
| `0x05c` | `spinlock_st` | which locks are taken |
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
| `0x180` | `doorbell_out_set` | rings bells of the other processor |
| `0x184` | `doorbell_out_clr` | stops them |
| `0x188` | `doorbell_in_set` | rings its own bells |
| `0x18c` | `doorbell_in_clr` | stops them |
| `0x190` | `peri_nonsec` | what the other side has |
| `0x1a0` | `riscv_softirq` | raises and ends the software interrupts |
| `0x1a4` | `mtime_ctrl` | what the timer counts |
| `0x1b0` | `mtime` | the lower half of the time |
| `0x1b4` | `mtimeh` | the upper half |
| `0x1b8` | `mtimecmp` | the lower half of the time of the interrupt |
| `0x1bc` | `mtimecmph` | the upper half |

The expected reads in `expectations/cores.expected.sexp` and `expectations/timer.expected.sexp` were derived from the data sheet by hand, before a program ran.
Those in `expectations/printed.expected.sexp` are what the data sheet prints below its programs. The model is `crates/semulith-board/src/rp2350_sio.rs`, and the rules that
all devices of the RP2040 and the RP2350 share are in `crates/semulith-board/src/rp2040_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `ACCESS-OTHER` | a misaligned access, or one of more than 32 bits | refused |
| `RESERVED` | an offset that the map does not name | reads 0, ignores the write, and counts it |
| `RESERVED-BITS` | the reserved bits | read 0 and ignore writes |
| `NONSECURE-ABSENT` | a register that only the secure side has, for the other one | is not there: it reads 0, ignores the write, and the access is counted |
| `FIFO-DELAY` | how soon the other processor can read a word | at once |
| `FIFO-EMPTY-DATA` | a read of an empty mailbox | 0 |
| `FIFO-CLEAR-ZERO` | a write of 0 to the flags of the mailboxes | leaves them, as the table says |
| `BELL-RACE` | a bell that is rung and stopped in one cycle | what processor 0 does comes first |
| `ENCODER` | the encoder for a video signal | is not there: its registers read 0, ignore writes, and are counted |
| `ROTATE` | the bits that leave a lane below | come back above, as the tables say |
| `OVERFLOW-ROTATE` | the flags for left out bits, of a lane that turns | do not look at the bits that came back above |
| `LANE-ORDER` | a mask whose end lies before its beginning | nothing passes |
| `FORCE-FULL` | `FORCE_MSB` in the full result and in the value of a lane | does not show |
| `ADD-SIGN` | the 24 bits that are added to an accumulator | have no sign |
| `CLAMP-ORDER` | limits in the wrong order | the upper one counts first |
| `OVERFLOW-CROSS` | the flags for left out bits, of a lane that works on the other accumulator | look at the one that it works on |

## State and scope

The model holds what the processors have written, the locks, the bells and the words on their way, and the time ([`state.sexp`](state.sexp)). With each
access it is told which processor asks, and from which side. It is told the levels at the pins and how many cycles and ticks have passed, and it says which
pins are driven, how, and which interrupt lines of a processor are raised.

## Beside the RP2040

| What | RP2040 | RP2350 |
| --- | --- | --- |
| the registers of the pins | `GPIO_OE` at `0x20`, those of the flash memory from `0x30` | in pairs for 32 pins each: `GPIO_OE` at `0x30`, `GPIO_OUT_SET` at `0x18` |
| a divider | from `0x60` | none: the processors divide themselves |
| a mailbox | eight words | four words |
| bells | none | eight for each processor |
| the timer of the RISC-V standard | none | from `0x1A4` |
| a lane of an interpolator | shifts | turns, as the tables say |
| a secure side and another | one block for all | locks, mailboxes and bells are there twice |
| the locks | hold | a write to `0x180` or behind releases one of them (RP2350-E2) |

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 72 rules: 56 the data sheet states, 16 that a board has to answer |
| `contract-obligations.sexp` | the same 72 as promises, each with a positive and a negative check in `crates/semulith-board/src/rp2350_sio/checks.rs` |
| `expectations/` | 31 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
