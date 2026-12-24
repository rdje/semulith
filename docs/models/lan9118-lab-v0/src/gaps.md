# What the materials do not contain

A materials bill that lists only what things provide is how a project comes to believe
it has information it never acquired. This chapter is the bill's other half: the gaps,
each with its owner.

## The datasheet's own silences and deferrals

Nine records carry what DS00002266B does not determine. Three were found by writing the model:
whether a level interrupt returns while its condition holds, what a contradictory packet leaves on
the wire, and what a read returns with no data behind it. The board answers each
(`D-BOARD-NIC-SILENCES`). The other six are reserved read values (§5.1's
"random value"), non-32/16-bit access effects, the strap-determined resets (D32/nD16,
SPEED_SEL — the board's composition choice, decided by the `.4` verdict:
`D-BOARD-NIC-STRAPS`), the blank PHY ID2
model/revision nibbles, the ADDRH/ADDRL defaults-versus-undefined tension, and §3.11's
reset completion times — mis-rendered in the PDF's own text layer (the µ→s mis-mapping,
hexdump-verified), internally contradicted by §5.3.13's clean "100us", so only the
cleanly stated figures pin. These are the dossier being honest about the source, not
bugs in it.

## The composition tensions, pre-wired to `.4`

The sharpest findings are not silences but conflicts the composition must verdict:

- **Guest-readable time sources.** FREE_RUN (a 25 MHz free-running counter that runs in
  every power state), GPT_CNT (a 100 µs timer readout) and IRQ_CFG's 10 µs deassertion
  interval are MMIO-readable. `REQ-D-NIC-TIME-SOURCES` records what a board may make of them:
  frozen or guest-deterministic, never wall-clock, never the harness's
  retired-instruction count. The board that composes the device declares which.
- **The wire-domain link scene.** Note 3-11 makes the PHY's Link Status load-bearing
  (drivers wait for it after any PHY reset); on this board the wire is the
  recorded-trace replay backend, so the link scene is declared, never live
  (`REQ-D-NIC-PHY-LINK`), and a guest loses the link only by powering the PHY down
  or by advertising nothing. GPIO pin reads are the same class on a board that wires no
  pins (`REQ-D-NIC-GPIO-PINS`).

## The deferred and the absent, with their owners

- ~~**The 16-bit bus**~~ **landed** (`P5-BOARD.17` c5): two half-word accesses make one transfer, in either
  order. The board's straps select the 32-bit bus, so no program reaches it yet.
- ~~**Loopback**~~ **landed** in the MAC and the PHY (`P5-BOARD.17` c1): what the chip sends comes back
  to its receiver, and nothing reaches the wire.
- ~~**The PHY's power-down and collision test**~~ **landed** (`P5-BOARD.17` c2). Without the PHY there is
  no link and no clock, so packets wait and a soft reset times out, as §5.3.9 says.
- ~~**Flow control**~~ **landed** (`P5-BOARD.17` c3): PAUSE frames both ways in full duplex, and back
  pressure in half duplex. The time a PAUSE frame names is not modelled: it holds back one packet.
- ~~**The power states and wake-up**~~ **landed** (`P5-BOARD.17` c4): a sleeping chip wakes for a frame
  its filters describe, for a Magic Packet or for a carrier. The datasheet does not name the CRC-16 of the
  filters, so the board declares one (`D-BOARD-NIC-SLEEP`). A program whose filters never match on real
  hardware may need another.
- **The wire's timing** — not modelled, and declared: frames move when the guest asks about
  them (`D-BOARD-NIC-WIRE`). Deferral and a carrier lost on the way never happen, so no
  status word reports one, a packet sent without a link reports No Carrier, and a collision happens only in the PHY's collision test.
- ~~**Firmware probes**~~ **landed** (`P5-BOARD.5` d): `network` and `refusals`, in
  `profiles/netboard-lab-v0/probes/`.
- **An EEPROM** — absent *by board design* (board.sexp wires none): the auto-load's
  absent path (§3.9.1 — no `A5h` marker, initialization ends, the host programs
  ADDRL/ADDRH) is this board's defined path, not a gap.
- **A bus-master DMA contract** — not a gap but the device's nature: programmed I/O only
  (§1.10), which is exactly why every device effect reaches the guest through its own
  MMIO accesses.

## What the unit never owed

Instruction encodings, a guest corpus, an interaction matrix (derived not-applicable by
the `device-model` declaration until the probe corpus exists), and the Ethernet wire
itself — RX arrives from recorded-trace replay, TX leaves to a recording sink, and a
live host socket stays laboratory play at the `Environment` boundary
(`D-BOARD-NET-BACKEND`).
