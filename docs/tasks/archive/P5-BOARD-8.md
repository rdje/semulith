# P5-BOARD ordinary history — part 8

Ordinary, directly readable task history: the body of the closed leaf `.17`, retained verbatim from `docs/tasks/P5-BOARD.md`
as `SEMULITH-P5-0042` found it (one contiguous span, in source order). The live tree keeps the leaf's id, title and status, and one pointer.
Relative links inside the retained text are written from `docs/tasks/`, their original base. Moving closed records verbatim into an
ordinary archive part is the task family's standing mechanism (decision_containment-reset, 2026-10-21).

| Span | Bytes | SHA256 |
| --- | --- | --- |
| body of `.17` | 7061 | `705cd49ffca7e034642386c4a3eb14f58d13ad25451a9f0a7f5294cf6f81d767` |

<a id="leaf-17"></a>

  Goal: axis `B-DEVICES` closes. The two devices declare 148 checks (38 for the serial port, 110 for the network chip), a positive and a negative one for each
  obligation, and nothing says which test realizes which. The network chip also has 8 requirements at `partial`: power management, wake-up, flow control,
  loopback and the 16-bit bus are refused by name, not built.
  Slices: a, the serial port's registry; b, the network chip's; c, the 8 partial requirements, each built or recorded as outside this board's scope by a decision:
  c1, loopback (`-MAC-CR`); c2, the PHY's power-down and collision test (`-PHY-BASIC`); c3, pause frames and back pressure (`-AFC-CFG`, `-FLOW`); c4, the power
  states and wake-up (`-PMT-CTRL`, `-BYTE-TEST`, `-WAKE`); c5, the 16-bit bus (`-HBI`), which the board's straps rule out.
  Acceptance: each entry's test fails when the behaviour it names is damaged; the report reads the axis green from the registries, never from a statement.
  Slice a (evidence target/p5-board-17/a): `crates/semulith-board/src/uart/checks.rs` realizes the serial port's 38 checks. A positive check examines the
  model. Its negative check gives the same examination a port that breaks that one obligation and is the model in everything else, and the examination has
  to refuse it. The 19 wrong ports are all different, and each is refused for the reason it was made (`reasons.txt`). Six obligations record a silence of the
  manual; there the examination holds the model to the board's decision, `D-BOARD-UART-SILENCES`. A second test holds the registry to the contract: every
  declared pair, in order, and no other.
  Slice b (evidence target/p5-board-17/b): `crates/semulith-board/src/lan9118/checks.rs` realizes 94 of the network chip's 110 checks, two for each of the 47
  obligations whose requirement is `implemented`, by the same method. `checks/chip.rs` makes the 47 wrong chips, `checks/host.rs` examines the registers and
  FIFO ports, and `checks/network.rs` the MAC, the PHY and both frame paths. The places of the two hash-table addresses were computed apart from the model.
  The registry test reads the dossier: when c moves a requirement from `partial` to `implemented`, its two checks become due and the test fails without them.
  Slice c1 (evidence target/p5-board-17/c): loopback in the MAC (§5.4.1) and in the PHY (§5.5.1), first because a driver uses it: the Linux driver for this chip
  family tests the PHY's loopback when it starts. A looped packet reaches the receiver at the moment it leaves, nothing reaches the wire, and the recording waits
  (`D-BOARD-NIC-WIRE`). Setting the MAC's loopback with a direction on, or in half duplex, is noted, since §5.4.1 forbids it. A fourth probe, `loopback`, is a
  driver's self-test; its 69 accesses were derived from the datasheet, with zlib for the check sequence, before it ran. 8 defects planted in the loopback code: all caught.
  Rejected: a loopback that moves each direction on its own question, since a driver that asks only about the receive side would wait for ever.
  Slice c2 (evidence target/p5-board-17/c2): the PHY's power-down (§3.10.3.1) and collision test (§5.5.1), so a guest can now lose the link. The datasheet settles
  what the MAC does meanwhile: its clocks are the PHY's, and without them a soft reset "will not complete" and sets `SRST_TO` (§5.3.9). So packets and recorded
  frames wait. The PHY's link-down source, its mask and `PHY_INT` work, and powering up resets the whole PHY (`D-BOARD-NIC-LINK-SCENE`). The Linux driver for this
  chip family powers the PHY up before each soft reset, which agrees. The collision test ends a half-duplex packet with Excessive Collisions, and full duplex ignores
  it (§4.7.3). 14 defects planted: 12 caught at first; two passed (an interrupt that ignores its mask, a second event from powering down twice), the test was tightened, and all are caught.
  Rejected: losing the packets sent while the PHY is off, since no text says they are lost, and the stopped clocks say they are not sent.
  Slice c3 (evidence target/p5-board-17/c3): flow control. In full duplex the chip sends one PAUSE frame when its receive data reaches `AFC_HI`, and one with a time
  of zero below `AFC_LO` (§5.3.22); a PAUSE frame that arrives holds back a packet, and `FCPASS` hands it to the host (§5.4.8). In half duplex the frames `AFC_CFG`
  names are kept out while the level is reached. A pause lasts for one question about the transmitter, whatever its time, since the board has no time of its own between
  two accesses (`D-BOARD-NIC-WIRE`). The recorded partner does not advertise PAUSE, so the recording rightly takes no notice of the chip's own. 24 planted defects, all caught.
  Rejected: a pause that lasts until a frame ends it, since a program that waits for its packet would hang for ever on a time that never passes.
  Slice c4 (evidence target/p5-board-17/c4): the power states and wake-up. A sleeping chip answers `PMT_CTRL` and `HW_CFG` alone and takes one write, to `BYTE_TEST`,
  which wakes it (§3.10.2). In D1 it looks for the frames its four filters describe (§3.5) and for a Magic Packet (§3.5.1); in D2 for a carrier. The cause stays
  readable, and interrupts if its enable is set (`D-BOARD-NIC-SLEEP`). The datasheet names no polynomial for the filters' CRC-16. The board takes the one that Linux's
  driver computes for another chip of the same maker, and says that it is no fact about this part. The check values were computed apart from the model.
  With this the chip lacks no function, so `Refusal::NoModel`, `Stop::NoModel` and the run's `stopped` ending are gone. 49 planted defects, all caught; four passed
  at first (a source whose enable is off, a filter that borrows another's offset, two kinds of reserved bits), and the tests were tightened.
  Rejected: leaving wake-up unbuilt because of the missing polynomial, since a driver that sets a filter would then stop, and a named decision is honest about it.
  Slice c5 (evidence target/p5-board-17/c5): the 16-bit bus (§3.6), first meant to be ruled out by a decision. It is small, and it completes the chip for a later board, so it is
  built: `lan9118/narrow.rs` pairs two half-word accesses in either order, `WORD_SWAP` says which half is which, and a repeated half is disregarded or invalid as §3.6.1
  and §3.6.2 say. Nothing happens to the chip before a pair is complete, so a broken pair loses no data. For that, what a read shows was parted from what it does
  (`shown` and `read` in `lan9118.rs`). One test gives the same transfers to a chip on each bus and compares the two whole chips after each. The netboard keeps its
  32-bit strap, and no program reaches the narrow bus. 27 planted defects, all caught; one passed at first, a frame laid out anew in the middle, which no older test
  covered either (§5.3.7). Axis `B-DEVICES` is green: 74 requirements implemented, 148 of 148 declared checks realized.
  Rejected: `not-applicable` for this requirement, since the unit describes the part and not only this board.
