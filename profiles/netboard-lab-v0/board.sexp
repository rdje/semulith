;; board.sexp — the canonical board definition of netboard-lab-v0 (P5-BOARD.1, 2026-10-02).
;; Validate: python3 scripts/check_sexp_schema.py profiles/netboard-lab-v0/board.sexp schema/board.sexp
;;
;; The first board: rv64gc-lab-v0 version 3 (its window is open, P4-SYSTEM.26) under contract version 5. It was
;; accepted 2026-12-24 (P5-BOARD.18) on version 2 of that processor; it composed
;; rv64i-lab-v0 v0 until P5-BOARD.13 (2026-12-23). Plus exactly two devices, both
;; digest-pinned in materials/catalog.sexp: the SiFive UART
;; (serial console; FU540-C000 v1p5 §13) and the LAN9118 wired NIC (PIO host bus — no
;; bus-master DMA, so every device effect reaches the guest through its own MMIO accesses,
;; the declared device regions the CPU contract admits since its version 4). Timer devices and
;; interrupt controllers are ABSENT BY CONTRACT — declared below, with the obligations they satisfy.
;; The narrative is DOSSIER.md; the composition verdict is .4's; generated maps are .3's.

(board
  (id "netboard-lab-v0")
  (version "0")
  (status experimental)

  (processor
    (unit "rv64gc-lab-v0")
    (version "3")
    ;; the dossier content digest recorded in profiles/rv64gc-lab-v0/GS-REPORT.md
    ;; (GATE-REPORT-gated): unit id + version + digest is the pin, not the name.
    (dossier-sha256 "5a3ff95517b3e77f1f1c4954dad595459b2eff46ec0c0e565504daaaa8ecc9ec")
    (contract "rv64gc-lab-env-v5")
    (contract-version "5"))

  (device
    (id "uart0")
    (unit "sifive-uart-lab-v0")
    (comment "the device UNIT id is declared here; P5-BOARD.2 owns its dossier")
    (kind sifive-uart)
    (material "SIFIVE-FU540-C000")
    (revision "v1p5")
    (sha256 "5fa68a677ca4bc9fc81456840834eb4fa72874a2bd72a76c33f6709f3ecab79c")
    (access-widths 32)
    (comment "FU540-C000 v1p5 §13.3: the UART memory map is designed to require only"
             "naturally aligned 32-bit memory accesses")
    (interrupt unconnected)
    (backend
      (rx recorded-input)
      (tx host-console)
      (live-host-socket laboratory-only)))

  (device
    (id "eth0")
    (unit "lan9118-lab-v0")
    (comment "the device UNIT id is declared here; P5-BOARD.2 owns its dossier")
    (kind lan9118)
    (material "MICROCHIP-LAN9118")
    (revision "DS00002266B 2018-11-30")
    (sha256 "72fe68f241b5bc91a861cff98a877ae907339d396e64394b0f5daa2c391bf6ee")
    (access-widths 32)
    (comment "DS00002266B §1.10/§3.6: the host bus width is strap-selected and the modes"
             "are exclusive — the board straps D32 (32-bit, the native mode; no special"
             "requirements), so a 16-bit access has no datasheet-defined behaviour here"
             "(REQ-D-NIC-WIDTH) and the .1 declaration of 16 narrows to 32 at the .4"
             "verdict (D-BOARD-NIC-STRAPS). Programmed I/O only — no bus-master DMA")
    (interrupt unconnected)
    (backend
      (rx recorded-trace-replay)
      (tx recording-sink)
      (live-host-socket laboratory-only)))

  (memory-map
    (region
      (name "ram0")
      (base "0x8000_0000")
      (size "0x8000_0000")
      (kind ram)
      (executable true))
    (region
      (name "uart0")
      (base "0x1001_0000")
      (size "0x1000")
      (kind mmio)
      (executable false)
      (device "uart0"))
    (region
      (name "eth0")
      (base "0x1002_0000")
      (size "0x100")
      (kind mmio)
      (executable false)
      (device "eth0")))

  (reset
    (kinds cold)
    (entry "the loaded image's entry address, in M mode — rv64gc-lab-env-v5, OB-GC-ENV-RESET-V5")
    (comment "the whole cold state is the processor's own, cited and not restated: registers,"
             "CSRs, TLB, reservation, and RAM reading zero outside the loaded image")
    (retained-state none)
    (satisfies "OB-GC-ENV-RESET-V5"))

  (timers
    (present false)
    (reason "The contract gives the guest one clock, the hart's own: time and mcycle advance by one at every step boundary, and no host time reaches the guest (OB-GC-ENV-VIRTUAL-TIME). This board adds no timer device, so no second clock exists beside it. A CLINT would raise MTIP, which the contract pins to zero (OB-GC-ENV-INTERRUPT-SOURCES-V2): it waits for a contract version that admits it (P5-BOARD.15).")
    (comment "the hart's own timer interrupt (Sstc) needs no device and works here; no device"
             "follows the hart's clock, so NIC receive delivery stays pinned to the guest's own"
             "polling: the device holds the next recorded packet and offers it when polled")
    (satisfies "OB-GC-ENV-VIRTUAL-TIME"))

  (interrupt-controller
    (present false)
    (reason "The contract supplies no external interrupt source: MSIP, MTIP and MEIP read zero (OB-GC-ENV-INTERRUPT-SOURCES-V2), and nothing arrives from outside the hart, between steps or during a request (OB-GC-ENV-EVENT-DELIVERY-V4). Both devices' interrupt lines are therefore unconnected AND DECLARED so; drivers poll. The hart's own timer and software interrupts are the processor's and stay.")
    (satisfies "OB-GC-ENV-INTERRUPT-SOURCES-V2")
    (satisfies "OB-GC-ENV-EVENT-DELIVERY-V4"))

  (serial-console
    (device "uart0"))

  ;; ── the boot contract (P5-BOARD.6): owned by the platform package
  ;; (docs/ARCHOGEN_INTEGRATION.md §2), consumed as data by the generated platform
  ;; capability manifest (platform.sexp — PLATFORM-GEN). The entry state itself stays
  ;; with the CPU contract (OB-GC-ENV-RESET-V5) — cited, never restated.
  (boot
    (image-format elf64)
    (comment "the runner loads the ELF's PT_LOAD segments into the load region"
             "(crates/semulith-cli); an ELF the loader refuses is a usage rejection")
    (load-region "ram0")
    (entry image-entry)
    (comment "pc = the loaded image's entry address, in M mode — OB-GC-ENV-RESET-V5")
    (register-state cold-reset-state)
    (comment "OB-GC-ENV-RESET-V5: x1..x31 and f0..f31 zero, every CSR at its declared reset"
             "value — a harness declaration; a guest may not assume that any other"
             "environment provides it")
    (argument-convention none)
    (firmware-services none)
    (comment "no SBI, no firmware ABI: ECALL and EBREAK trap to the guest's own handler;"
             "nothing below the guest answers them")
    (abi freestanding)
    (comment "no environment ABI; the toolchain ABI is an explicit integration"
             "constraint (ARCHOGEN_INTEGRATION §3), and this platform offers none")
    (hardware-description hardware-sexp-internal)
    (comment "hardware.sexp — the board's own generated data, NOT a device tree;"
             "P6-LINUX pins its own boot hardware-description format"))

  ;; ── the test-control surface (P5-BOARD.6): what the platform package's runner offers
  ;; a test harness (ARCHOGEN_INTEGRATION §3, fifth bullet). Declared capabilities,
  ;; evidenced by the runner's own suites (the semulith CLI commands and their tests),
  ;; never by the manifest itself.
  (test-control
    (console-capture host-console)
    (comment "uart0's TX backend: the guest's serial output reaches the host console")
    (completion idle-or-step-budget)
    (comment "every trap goes to the guest's own handler, so a guest cannot report that it"
             "finished. `semulith board run` ends a run when nothing more can happen (a jump to"
             "itself or a wait that no interrupt can end), when no handler runs, or at the step"
             "budget; a typed ModelError or UndefinedCase, Semulith's own, ends it too. The"
             "harness reads the console and the frames sent. A test device is P5-BOARD.15's")
    (reset cold-reload)
    (comment "the reset block owns the kinds (cold only); test control resets by a"
             "fresh cold boot and image reload")
    (input-injection recorded-backends)
    (comment "uart0 RX recorded-input, eth0 RX recorded-trace-replay — deterministic,"
             "evidence-grade; a live host socket stays laboratory play"
             "(D-BOARD-NET-BACKEND)")
    (execution-budget step-budget)
    (comment "semulith board run --steps N: the run stops at the budget as a target"
             "observation, not an error")
    (trace-selection absent)
    (comment "semulith run traces the processor alone, with RAM and no device; a run on the"
             "board gives no trace")
    (snapshots absent)
    (comment "semulith snapshot and resume are the processor's too: neither holds the state"
             "of a device"))

  (decision
    (id "D-BOARD-SCOPE")
    (authority laboratory)
    (statement "The board composes rv64gc-lab-v0 version 2 with exactly two devices — the SiFive UART (serial console) and the LAN9118 wired NIC — and nothing else: memory, reset, serial console present; timer devices and interrupt controllers absent by contract.")
    (source "P5-BOARD design brief, 2026-10-02 (docs/tasks/P5-BOARD.md, Decisions); the processor since P5-BOARD.13, 2026-12-23 (decision_a-board-needs-a-contract-that-admits-devices.md)"))

  (decision
    (id "D-BOARD-STATUS")
    (authority laboratory)
    (statement "The board was accepted on 2026-12-24, by a release decision over that day's dossier (P5-BOARD.18). It is experimental again while its processor, rv64gc-lab-v0, is between versions 2 and 3, because the composition can never outrank its processor. A change to this dossier needs a new decision, or the status experimental again, in the same commit: the gate's report refuses a board that reads accepted while its gate does not.")
    (source "P5-BOARD tree, Blockers (2026-10-02); ROADMAP.md §P5; P5-BOARD.18"))

  (decision
    (id "D-BOARD-RESET")
    (authority laboratory)
    (statement "The board has one reset, cold, and it is complete before the guest's first access: the processor and both devices start from their declared reset values, and nothing is retained. So a guest never observes a device while it is still resetting.")
    (source "P5-BOARD.1 (docs/tasks/P5-BOARD.md); the reset block above; cited by the device units since P5-BOARD.2, declared at P5-BOARD.13"))

  (decision
    (id "D-BOARD-NO-TIMER-IRQ")
    (authority execution-environment)
    (statement "No timer device and no interrupt controller is modelled. OB-GC-ENV-INTERRUPT-SOURCES-V2 pins MSIP, MTIP and MEIP to zero, so a CLINT or PLIC would break the contract this board composes, not add a feature to it. The hart's own clock and its Sstc timer interrupt are the processor's and need neither. Both devices' interrupt lines are unconnected and declared so; drivers poll.")
    (source "profiles/rv64gc-lab-v0/contract-obligations.sexp (OB-GC-ENV-INTERRUPT-SOURCES-V2, OB-GC-ENV-EVENT-DELIVERY-V4); docs/CPU_ENVIRONMENT.md §5 (ENV-02)"))

  (decision
    (id "D-BOARD-ACCESS-POLICY")
    (authority laboratory)
    (statement "The board declares two device regions, uart0 and eth0, and each answers a load or store of exactly the widths its datasheet defines (declared per device in access-widths), naturally aligned and wholly inside the region. Every other request that touches a region is refused with an access fault and no side effect: another width, an access that leaves the region, an atomic read, SC's permission check, an instruction fetch and a page-table walk. So the amoor.w that FU540-C000 §13.4 offers for txdata does not work here: a driver reads the full flag, then writes. RAM is little-endian main memory and answers them all. A misaligned load or store never reaches a device: the CPU raises its address-misaligned exception first (OB-GC-FAULT-PRIORITY-V2).")
    (source "FU540-C000 v1p5 §13.3, §13.4; DS00002266B §1.10; profiles/rv64gc-lab-v0/contract-obligations.sexp (OB-GC-ENV-DATA-ACCESS-V4)")
    (answers "OB-UART-WIDTH")
    (answers "OB-NIC-WIDTH")
    (satisfies "OB-GC-ENV-DATA-ACCESS-V4"))

  (decision
    (id "D-BOARD-FETCH")
    (authority laboratory)
    (statement "Instruction fetch is served from RAM only, sixteen bits for each parcel the CPU asks for and no other: every MMIO region is declared non-executable, so no fetch reaches a device and no fetch has a side effect.")
    (source "profiles/rv64gc-lab-v0/contract-obligations.sexp (OB-GC-ENV-FETCH-SUPPLY)")
    (satisfies "OB-GC-ENV-FETCH-SUPPLY"))

  (decision
    (id "D-BOARD-PAGE-TABLES")
    (authority laboratory)
    (statement "Page tables live in RAM only. A walk reads the bytes the guest's own stores left there, neither device writes memory, and nothing on the board writes a page-table entry. A walk that reaches a device region is refused, and the CPU reports the access fault of the original access.")
    (source "profiles/rv64gc-lab-v0/contract-obligations.sexp (OB-GC-ENV-TRANSLATION-INPUTS)")
    (satisfies "OB-GC-ENV-TRANSLATION-INPUTS"))

  (decision
    (id "D-BOARD-DEVICE-EFFECTS")
    (authority laboratory)
    (statement "Both devices are programmed-I/O targets and neither is a bus master, so the board adds no second agent to memory: every device effect happens inside the guest's own load or store and is complete when that access returns. Nothing but the hart can end a reservation.")
    (source "FU540-C000 v1p5 §13; DS00002266B §1.10, §3.6; profiles/rv64gc-lab-v0/contract-obligations.sexp (OB-GC-ENV-ORDERING, OB-GC-ENV-RESERVATION-EVENTS)")
    (satisfies "OB-GC-ENV-ORDERING")
    (satisfies "OB-GC-ENV-RESERVATION-EVENTS"))

  (decision
    (id "D-BOARD-NET-BACKEND")
    (authority laboratory)
    (statement "The network backend is recorded-trace replay on receive (deterministic, evidence-grade, re-runnable in a fresh clone) and a recording sink on transmit. A live host-socket backend stays laboratory play at the Environment boundary and may never enter an evidence claim.")
    (source "P5-BOARD design brief, 2026-10-02; the 2026-10-01 design discussion (docs/tasks/P5-BOARD.md)"))

  (decision
    (id "D-BOARD-UART-KIND")
    (authority laboratory)
    (statement "The serial device is the SiFive UART documented in FU540-C000 v1p5 §13 — txdata/rxdata/txctrl/rxctrl/ie/ip/div, 8-entry FIFOs, naturally aligned 32-bit accesses — not a 16550. The design brief's '16550-compatible' label was measured false against the pinned source (zero occurrences of '16550' in FU540-C000 v1p5); the source pin, not the label, was the intent, and the label is corrected wherever it was recorded.")
    (source "FU540-C000 v1p5 §13 (measured 2026-10-02: pdftotext census of the pinned artifact)"))

  (decision
    (id "D-BOARD-MEMORY-MAP")
    (authority laboratory)
    (statement "RAM is 2 GiB at 0x8000_0000 — the laboratory harness's existing load base and size (crates/semulith-cli DEFAULT_BASE/DEFAULT_SIZE), so a guest built for the laboratory runs unchanged on the board. uart0 sits at 0x1001_0000, the FU540-C000 UART0 instance address (Table 58). eth0 sits at 0x1002_0000 with a 256-byte window, the LAN9118 direct register map span (DS00002266B Table 5-1: offsets 0x00–0xFC). Regions are byte-addressed ranges of the one 64-bit physical space, and the generator refuses two that overlap; an access outside every region is an access fault.")
    (source "crates/semulith-cli/src/main.rs; FU540-C000 v1p5 Table 58; DS00002266B Table 5-1; profiles/rv64gc-lab-v0/contract-obligations.sexp (OB-GC-ENV-ADDRESS-UNITS)")
    (satisfies "OB-GC-ENV-ADDRESS-UNITS"))

  ;; ── the composition dispositions (P5-BOARD.4): the device dossier defers these values
  ;; to the composing board (the obligations are marked composition_disposition "required"),
  ;; and the BOARD-VERDICT doctrine checks the binding both ways. Mirrored into
  ;; hardware.sexp by gen_board.py — the model route consumes them as data.
  (decision
    (id "D-BOARD-UART-SILENCES")
    (authority laboratory)
    (statement "Where FU540-C000 §13 says nothing, the board's UART behaves as follows, and none of it is a fact about the part. Both FIFOs are empty after the cold reset, so full reads 0, empty reads 1 and both watermark bits read 0. A watermark bit is the level of its FIFO's occupancy against its threshold, with no memory: the dossier's state census holds no bit that could remember one. rxdata's data field reads zero when the FIFO was empty. Reserved bits read zero and ignore writes. An aligned 32-bit access at an offset that holds no register reads zero and ignores writes, because the processor's contract has a device region answer every access of its declared width. No serial clock is modelled, so a divide ratio under 16, which §13.9 rules out for the receiver, changes nothing here. The guest cannot see that it relied on one of the last three, so the model counts them for the harness.")
    (source "FU540-C000 v1p5 §13.3–§13.9, Tables 59–67; profiles/sifive-uart-lab-v0/state.sexp (the hidden-state census); rv64gc-lab-env-v5 OB-GC-ENV-DATA-ACCESS-V4; P5-BOARD.5")
    (answers "OB-UART-RESERVED")
    (answers "OB-UART-RESET-X")
    (answers "OB-UART-FIFO-RESET")
    (answers "OB-UART-OFFMAP")
    (answers "OB-UART-WM-MODE"))

  (decision
    (id "D-BOARD-UART-WIRE")
    (authority laboratory)
    (statement "Characters move when the guest polls. Nothing in the contract relates the serial clock to the hart's steps, so the board declares when the wire advances: a read of txdata, rxdata or ip answers from the state it finds, and then one character time passes, in which at most one queued character leaves (txen set) and at most one recorded character arrives (rxen set, receive FIFO not full). No other access moves the wire, so a driver that ignores full loses characters, as it can on the hardware. The recording waits while the receiver is off or full, so no received character is lost. When a run ends, the queued characters leave if txen is set; no guest access can observe that.")
    (source "FU540-C000 v1p5 §13.4–§13.9; D-BOARD-NET-BACKEND (the same discipline for the NIC's receive side); P5-BOARD.5"))

  (decision
    (id "D-BOARD-NIC-SILENCES")
    (authority laboratory)
    (statement "Where DS00002266B says nothing, the board's NIC behaves as follows, and none of it is a fact about the part. A FIFO level interrupt is set again for as long as its condition holds, so clearing the bit is not enough. A packet whose commands contradict each other or its data, or that breaks the fragmentation rules, is dropped when its turn comes: nothing leaves on the wire and no status word is queued. A read with no data behind it returns zero, with one exception: an EEPROM read returns ones, because D-BOARD-NIC-STRAPS holds that data line high. A reserved location or bit reads zero and ignores writes, and a reserved value of the FIFO allocation is ignored. PHY register 6 says that the partner of D-BOARD-NIC-LINK-SCENE negotiates (bit 0). A PHY read at an address where none answers leaves zero in MII_DATA. SW_INT is raised when INT_EN turns SW_INT_EN from zero to one, and not by a write that leaves it set. The guest cannot see that it relied on most of these, so the model counts them for the harness.")
    (source "DS00002266B §3.12.3.1, §3.12.4, §3.12.7, §3.13, §5.1, §5.3.3, §5.3.4, §5.3.6, §5.3.23, §5.4.7, §5.5.7; P5-BOARD.5, P5-BOARD.19")
    (answers "OB-NIC-RESERVED")
    (answers "OB-NIC-LEVELS")
    (answers "OB-NIC-BAD-PACKET")
    (answers "OB-NIC-EMPTY-READS"))

  (decision
    (id "D-BOARD-NIC-WIRE")
    (authority laboratory)
    (statement "Each direction of the wire moves when the guest asks about it. A read of RX_FIFO_INF, or of a receive status location whose FIFO is empty, answers from the state it finds, and then at most one recorded frame arrives (RXEN set). A read of TX_FIFO_INF, or of a transmit status location whose FIFO is empty, does the same for one whole packet leaving (TX_ON and TXEN set, room for its status word or TXSAO set). A read of INT_STS asks about both. No other access moves the wire: a read that takes a status word asks nothing. So a driver that takes one frame each time it looks loses none, and one that looks without taking does lose them, since a recorded frame does not wait for room: with none it is dropped and counted in RX_DROP, as the datasheet has it. It does wait while the receiver is off. A packet's space in the TX data FIFO is free once the packet has left; the MIL's own FIFO is not visible, and is not modelled. While a loopback is on, in the MAC (MAC_CR, LOOPBK) or in the PHY (register 0, bit 14), the wire is cut off: a packet that leaves reaches the receiver at the same moment and no other place, the recording waits, and a read that asks about either direction moves that one packet. With the PHY's collision test on (register 0, bit 7), every attempt of a half-duplex MAC meets a collision: the packet does not leave, and its status says so (ES and Excessive Collisions), with a collision count of zero, which §3.12.4 calls not valid then. A PAUSE frame of the chip's own (AFC_CFG, FLOW) leaves at the access that finds its level crossed, so FCBSY always reads zero, and a write to AFC_CFG counts the level anew. It needs both transmitter enables, TX_ON and TXEN, as a packet does, and is sent each time the level is reached anew. The recording does not react to one, since the partner of D-BOARD-NIC-LINK-SCENE does not advertise PAUSE. A PAUSE frame that arrives holds back the packet of one question about the transmitter, whatever time it names, because no time passes between two questions; a time of zero ends the hold. Under back pressure in half duplex the next recorded frame waits, as a station that saw the collision would send it again. A soft reset, a stop, a dump, a fast-forward and a synchronizer operation are complete when the write returns (D-BOARD-DEVICE-EFFECTS). When a run ends, the whole packets leave if the transmitter may send; no guest access can observe that.")
    (source "DS00002266B §3.2.1, §3.2.2, §3.12, §3.12.4, §3.13, §4.7.3, §5.3.9.1, §5.3.19, §5.3.22, §5.4.1, §5.4.8, §5.5.1; D-BOARD-NET-BACKEND; D-BOARD-DEVICE-EFFECTS; P5-BOARD.5, P5-BOARD.17"))

  (decision
    (id "D-BOARD-NIC-SLEEP")
    (authority laboratory)
    (statement "A sleeping NIC meets the recording through the one register its driver may poll. Asleep in D1 (PMT_CTRL, PM_MODE), it looks at one recorded frame for each read of PMT_CTRL, for a wake-up frame and for a Magic Packet whatever WUCSR enables (Note 3-2). Awake with WUEN or MPEN set, it looks at a frame where a read would have received one (D-BOARD-NIC-WIRE), for what is enabled. With RXEN clear it looks at none, asleep or awake. A frame can wake it when it is sent to this station or to everyone, or to a group that a filter for groups or a Magic Packet names; the modes of MAC_CR that choose what is received, PRMS and INVFILT among them, have no part in that, and GUE is for frames to this station. Either way it keeps nothing of the frame but the cause it found. Asleep in D2 it looks at none, and finds the carrier of D-BOARD-NIC-LINK-SCENE at once if the PHY's energy detection is on (Note 3-9). A sleeping chip sends nothing, and waking keeps what it had queued. DS00002266B forbids every other access while READY is clear and does not say what one does: a read answers zero, a write does nothing, and the harness counts both. It does not say how WUFR and MPR are cleared: here, by writing a one. It does not name the polynomial of the filters' CRC-16: here it is x^16 + x^15 + x^2 + 1 from all ones, low bit of each byte first, the result read from its first bit out as bit 15, which is how Linux's smsc95xx driver computes it for another chip of the same maker. None of the three is a fact about the part. The PME pin is unwired, so PME_EN, PME_IND, PME_POL and PME_TYPE hold what is written and do nothing else.")
    (source "DS00002266B §3.5, §3.5.1, §3.10.2, Notes 3-2 to 3-5 and 3-9, §5.3.5, §5.3.13, §5.4.11, §5.4.12, Table 3-4; Linux drivers/net/usb/smsc95xx.c (smsc_crc); P5-BOARD.17, P5-BOARD.19"))

  (decision
    (id "D-BOARD-NIC-READINGS")
    (authority laboratory)
    (statement "Where a sentence of DS00002266B can be read in more than one way, the board's NIC follows this reading. FCPASS does not affect which frames the host gets (§5.4.8 says so); it only clears Filtering Fail in the status of a valid PAUSE frame that RXALL lets through. Length Error is judged on a runt too, by the data the frame holds, and pads are stripped from a runt too, since §5.4.1 says all incoming frames. VLAN1 and VLAN2 match only a value above 1500, a type, so a register at its reset value matches no frame. With both Add CRC Disable and Disable Automatic Padding set, a short packet leaves as it is, without a check sequence: the sentence that adds one all the same is about a packet that is filled up. In half duplex the chip does not receive its own packets outside a loopback, whatever RCVOWN says, because this PHY does not give them back. BCAST refuses broadcast frames under MCPAS and not under PRMS, which takes every frame. A broadcast frame has Broadcast Frame in its status and not Multicast Frame. After a receive underrun the chip goes on with the right data, although the host is told to reset it.")
    (source "DS00002266B §3.12.2, §3.13.3, §3.13.4, §5.3.4, §5.4.1, §5.4.8, §5.4.9; P5-BOARD.19"))

  (decision
    (id "D-BOARD-NIC-STRAPS")
    (authority laboratory)
    (statement "The LAN9118's configuration straps: D32/nD16 is tied HIGH — 32-bit host bus mode, the datasheet's native mode with no special requirements (DS00002266B §3.6) and the 64-bit host's natural width; EEDIO has no internal pull (Table 2-4), so the tie is an explicit board choice — and SPEED_SEL is left unwired, so its internal pull-up (Table 2-3: I (PU)) latches 1 (Table 2-2: 100 Mbps with auto-negotiation enabled). Consequences: HW_CFG reads 0x00050004 at reset; PHY register 0 bits 13/12 (Speed Select, Auto-Negotiation Enable) read 1/1; PHY register 4 (the technology advertisement) reads 0x01E1; PHY register 31's HCDSPEED default is 100BASE-TX half-duplex (010b) before negotiation completes.")
    (source "DS00002266B §3.6, Table 2-2, Table 2-3, Table 2-4, Notes 5-1/5-3/5-4; the P5-BOARD.4 composition verdict")
    (answers "OB-NIC-STRAP-RESETS"))

  (decision
    (id "D-BOARD-NIC-TIME-FROZEN")
    (authority laboratory)
    (statement "The LAN9118's guest-readable time sources are frozen: FREE_RUN reads its reset value 0 forever, GPT_CNT never advances (a TIMER_EN write still loads GPT_LOAD into GPT_CNT — a guest-visible, datasheet-defined, deterministic state change — but the count never decrements, so GPT_INT never sets and the wrap never occurs), and IRQ_CFG's INT_DEAS never runs (the interrupt line is unconnected and INT_EN resets 0, so no deassertion interval ever starts; its status bits stay at reset). Constant or guest-written-static values carry no host time, so OB-GC-ENV-VIRTUAL-TIME holds with the NIC present. This is a declared limit of the board, not a rule of the processor: the guest can read time from its own hart, but the part counts FREE_RUN at 25 MHz and nothing here says how many of those cycles one step of the hart is, so the counters do not follow the hart's clock. A polled driver never needs them; a guest busy-waiting on one would hang, and should wait on the hart's clock instead — which is why the disposition is data, not prose.")
    (source "DS00002266B §5.3.18, §5.3.15/§5.3.16, §5.3.2; rv64gc-lab-env-v5 OB-GC-ENV-VIRTUAL-TIME; the P5-BOARD.4 composition verdict")
    (answers "OB-NIC-TIME-SOURCES"))

  (decision
    (id "D-BOARD-NIC-LINK-SCENE")
    (authority laboratory)
    (statement "The recorded-trace replay's declared link scene is static and complete as long as the guest leaves the PHY alone: the wire is up at 100BASE-TX full-duplex with auto-negotiation complete, from before the guest's first access — the board's cold reset completes before any guest access exists (D-BOARD-RESET), the same discipline that already pins READY and EPC_BSY post-transient, so every guest-observable read sees the completed scene. Concretely: PHY register 1 (Basic Status) reads 0x782D — the 0x7809 reset composition with Link Status and Auto-Negotiate Complete set; the latch-low Link bit never trips on its own, because the scene never fails; PHY register 17's ENERGYON reads 1 (already its reset); PHY register 31 reads Autodone 1 with HCDSPEED 110b (100BASE-TX full-duplex, §5.5.13); PHY register 5 (link-partner ability) reads 0x01E1, the declared partner scene. Note 3-11's wait-for-link succeeds at the first read — never a live host link. The partner negotiates, can do all four technologies, and follows a speed forced on it; the scene behind it is the same at every speed. So a guest that turns negotiation off gets a link at the speed and duplex it forces (register 0, bits 13 and 8), with Autodone and Auto-Negotiate Complete at 0, and one that restarts the negotiation, or turns it on, gets the best of what register 4 advertises at that moment. It is over when the write returns. Only the guest can lose the link, in two ways. The first is to negotiate while it advertises nothing: then Link Status, Auto-Negotiate Complete and Autodone read 0, HCDSPEED reads its default 010b, the recording waits, and a packet leaves, is lost, and has No Carrier and ES in its status. The second is to power the PHY down (register 0, bit 11). For as long as it does, the management interface alone works (§3.10.3.1): register 1 reads 0x7809, ENERGYON and Autodone read 0, and register 29 has gained its link-down source. The clocks the MAC sends and receives by are the PHY's (§5.3.9), so they stand still: packets wait on both sides, and a soft reset times out, changes nothing and sets SRST_TO. Clearing the bit resets the PHY, every register of it, whatever else the write says, and the scene is complete again at once. A reset through register 0, bit 15, keeps register 18, whose MODE chooses the values registers 0 and 4 restart from (Table 5-9; the reserved mode 110 is taken as 111); a power-up or a hardware reset reads the straps again. PHYAD is the address the PHY answers at, from the write on. A loss of the link sets the link-down source of register 29; a reset, a power-up and a negotiation that ends in a link set none.")
    (source "DS00002266B §3.10.3.1, §5.3.9, §5.5, §5.5.1, §5.5.2, §5.5.8, §5.5.9, §5.5.11, §5.5.13, §4.6, §4.7.2, §3.12.4, Table 5-9, Note 3-11; D-BOARD-NET-BACKEND; the P5-BOARD.4 composition verdict; P5-BOARD.17, P5-BOARD.19")
    (answers "OB-NIC-PHY-LINK"))

  (decision
    (id "D-BOARD-NIC-PIN-TIEOFFS")
    (authority laboratory)
    (statement "No GPIO, LED or EEPROM pins are wired on this board, so every pin-readable value is the declared tie-off 0: GPIO_CFG's GPIODn reads 0 regardless of direction (an input sees a tied-low pin; an output drives an unwired pin and reads back the tie-off), and the EEPR_EN-muxed internal MII monitor signals (TX_EN, RX_DV, TX_CLK, RX_CLK) read 0 — never a live host signal.")
    (source "DS00002266B §5.3.14, Table 5-4; the P5-BOARD.4 composition verdict")
    (answers "OB-NIC-GPIO-PINS")))
