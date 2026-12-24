# The evidence shape: expectations, then a model

A device's evidence cannot be a per-step instruction trace — there are no instructions.
This unit's evidence shape is the one its `vehicle` block declares: `(comparison
register-expectations)`.

**What exists today** is the corpus under `profiles/lan9118-lab-v0/expectations/`: three
documents, each step carrying its derivation and its datasheet locator, recorded in October
2026, before any implementation existed. The TX free-space document is the strongest of the three:
§3.12.5's usage rules are closed arithmetic, so the expected TDFREE values are
*computed* from the datasheet (4608 → 4540 → 4528 → 4416 across three queued packets,
back to 4608 after TXD_DUMP) with no wire and no implementation involved. The RX
document derives a declared 64-byte broadcast frame's status word (`0x00402000`) from
§3.13.3's field definitions, and pins the underrun → RXE → soft-reset discipline
(§3.13/§3.13.5) as the path's hardest rule. The reset document pins the stated resets
and — just as load-bearing — refuses to pin the strap-dependent bits, the blank PHY ID2
nibbles, and the EEPROM-less MAC address.

**What consumes them** is the model's own test suite (`crates/semulith-board/src/lan9118/tests.rs`,
`cargo test -p semulith-board`). It reads the values out of the three documents, so no value is
copied. The datasheet's two worked transmit examples (§3.12.6) are run as well, and the check
sequence is compared with values computed elsewhere. Other tests hold the model to the board's
decisions: `D-BOARD-NIC-WIRE` (a direction moves by one frame when the guest asks about it, and a
frame with no room is dropped) and `D-BOARD-NIC-SILENCES` (what the model does where the datasheet is silent).
The suite was itself tried: each of 308 defects planted in the model, one at a time, fails at
least one test.

Then the model was read against the datasheet, chapter by chapter, by a reader who had not written it. That
reading found seven differences that every test had missed, because the tests shared the author's reading:
for instance, forcing a speed changed nothing the PHY reported, and `FCPASS` chose which frames the host got.
All are repaired (`P5-BOARD.19`), each with a test that failed before. Where the datasheet can be read in more
than one way, `D-BOARD-NIC-READINGS` says which reading the board takes.

Writing that suite found an error in the reset document. Its step 11 told the reader to fetch a MAC
register with a command that writes one. The expected values were right, and the command is corrected.

The board's firmware probes (`network` and `refusals`, `P5-BOARD.5` d) then exercise it through the processor. The recorded-trace replay
backend (`D-BOARD-NET-BACKEND`) makes the RX expectations reproducible in a fresh clone,
because the stimulus is a declared trace, never a live network.

**What this unit's evidence never is:** a live host link's behaviour, or another
emulator's register choices adopted as truth. The datasheet is the architecture
authority; the straps and the wire scene are the composition's declared choices; nothing
else is evidence.
