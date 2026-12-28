;; board.sexp — the canonical board definition of computer-lab-v0 (P7-COMPUTER.2 slice c, 2026-12-24).
;; Validate: python3 scripts/check_sexp_schema.py profiles/computer-lab-v0/board.sexp schema/board.sexp
;;
;; The third board, and the first that keeps something and talks to others: the second one (virtboard-lab-v0) with an
;; interrupt controller, a disk and a network card (P7-COMPUTER.4). Its devices can interrupt the hart, and the disk and the
;; card read and write memory by themselves. The addresses and the numbers of the interrupts are those of QEMU's RISC-V virt
;; machine.
;; The narrative is DOSSIER.md; the verdict is COMPOSITION-VERDICT.md; the maps are generated.

(board
  (id "computer-lab-v0")
  (version "0")
  (status experimental)

  (processor
    (unit "rv64gc-lab-v0")
    (version "3")
    ;; the dossier content digest recorded in profiles/rv64gc-lab-v0/GS-REPORT.md: unit, version and digest are the pin
    (dossier-sha256 "27bde41d7ae2365a005710c515b6e00fea0480d09af826777ddb05f27c3232d6")
    (contract "rv64gc-lab-env-v7")
    (contract-version "7"))

  (device
    (id "uart0")
    (unit "tl16c550c-lab-v0")
    (kind tl16c550c)
    (material "TI-TL16C550C")
    (revision "SLLS177I 2021-03")
    (sha256 "3ef2d68733a8599cc2d0d7300b69c3530bc714de3ebb0fcfda03df60a4c7694e")
    (access-widths 8)
    (interrupt controller-source)
    (interrupt-source 10)
    (input-hz 3686400)
    (backend
      (rx recorded-input)
      (tx host-console)))

  (device
    (id "clint0")
    (unit "sifive-clint-lab-v0")
    (kind sifive-clint)
    (material "SIFIVE-FU540-C000")
    (revision "v1p5")
    (sha256 "5fa68a677ca4bc9fc81456840834eb4fa72874a2bd72a76c33f6709f3ecab79c")
    (access-widths 32)
    (access-widths 64)
    (interrupt machine-levels)
    (comment "its two levels are MSIP and MTIP of the hart, set between two steps")
    (backend
      (rx none)
      (tx none)))

  (device
    (id "test0")
    (unit "sifive-test-lab-v0")
    (kind sifive-test)
    (material "QEMU-SIFIVE-TEST-C")
    (revision "11.1.50, commit 9c88811b81a935a172c5c873b2ada2d9b38a5f74")
    (sha256 "ca5692906ceea8015018b1e770f488b4af4bbab7d3df2295b88d8c67ae2ec449")
    (access-widths 16)
    (access-widths 32)
    (interrupt none)
    (backend
      (rx none)
      (tx run-outcome)))

  (device
    (id "plic0")
    (unit "riscv-plic-lab-v0")
    (kind riscv-plic)
    (material "RVI-PLIC")
    (revision "1.0.0")
    (sha256 "82644c7701601baad8abe8b8c194a6aa89d0c1c26029f590f20818e319ccb21a")
    (access-widths 32)
    (interrupt external-levels)
    (comment "its notifications are MEIP of the hart and the controller's signal into SEIP, set between two steps")
    (backend
      (rx none)
      (tx none)))

  (device
    (id "disk0")
    (unit "virtio-blk-lab-v0")
    (kind virtio-blk)
    (material "VIRTIO-1.2")
    (revision "1.2, Committee Specification 01")
    (sha256 "42c7d2b9da95b4763e5416e18eab08d9a5d715dd98390cb5fb727205c15f5e45")
    (access-widths 8)
    (access-widths 16)
    (access-widths 32)
    (interrupt controller-source)
    (interrupt-source 1)
    (steps-between-looks 1000)
    (comment "8 and 16 bits in the configuration space only")
    (backend
      (rx disk-image)
      (tx disk-image)))

  (device
    (id "net0")
    (unit "virtio-net-lab-v0")
    (kind virtio-net)
    (material "VIRTIO-1.2")
    (revision "1.2, Committee Specification 01")
    (sha256 "42c7d2b9da95b4763e5416e18eab08d9a5d715dd98390cb5fb727205c15f5e45")
    (access-widths 8)
    (access-widths 16)
    (access-widths 32)
    (interrupt controller-source)
    (interrupt-source 2)
    (steps-between-looks 1000)
    (ethernet-address "02:53:45:4d:4c:01")
    (comment "8 and 16 bits in the configuration space only")
    (backend
      (rx recorded-trace-replay)
      (tx recording-sink)))

  (memory-map
    (region
      (name "ram0")
      (base "0x8000_0000")
      (size "0x800_0000")
      (kind ram)
      (executable true))
    (region
      (name "test0")
      (base "0x10_0000")
      (size "0x1000")
      (kind mmio)
      (executable false)
      (device "test0"))
    (region
      (name "clint0")
      (base "0x200_0000")
      (size "0x1_0000")
      (kind mmio)
      (executable false)
      (device "clint0"))
    (region
      (name "uart0")
      (base "0x1000_0000")
      (size "0x8")
      (kind mmio)
      (executable false)
      (device "uart0"))
    (region
      (name "plic0")
      (base "0xc00_0000")
      (size "0x60_0000")
      (kind mmio)
      (executable false)
      (device "plic0"))
    (region
      (name "disk0")
      (base "0x1000_1000")
      (size "0x1000")
      (kind mmio)
      (executable false)
      (device "disk0"))
    (region
      (name "net0")
      (base "0x1000_2000")
      (size "0x1000")
      (kind mmio)
      (executable false)
      (device "net0")))

  (reset
    (kinds cold)
    (entry "the loaded image's entry address, in M mode — rv64gc-lab-env-v7, OB-GC-ENV-RESET-V7")
    (comment "the cold state of the hart is the processor's own, cited and not restated; the disk keeps what is on it")
    (retained-state disk)
    (satisfies "OB-GC-ENV-RESET-V7"))

  (timers
    (present true)
    (device "clint0")
    (frequency-hz 10000000)
    (ticks-per-step 1)
    (reason "clint0 holds the machine's one clock, mtime. Each step of the hart is one tick, and time reads mtime (OB-GC-ENV-VIRTUAL-TIME-V6). No host time reaches the guest. Between two steps the board hands the hart the two levels of clint0, MSIP and MTIP, and the two notifications of plic0, MEIP and the controller's signal into SEIP (OB-GC-ENV-INTERRUPT-SOURCES-V6).")
    (satisfies "OB-GC-ENV-VIRTUAL-TIME-V6")
    (satisfies "OB-GC-ENV-INTERRUPT-SOURCES-V6"))

  (interrupt-controller
    (present true)
    (device "plic0")
    (sources 95)
    (priority-bits 3)
    (context "hart 0 in machine mode")
    (context "hart 0 in supervisor mode")
    (reason "plic0 brings the requests of the serial port, of the disk and of the network card to the hart. The lines of the devices, the timer block's levels and the controller's notifications change between two steps only, never while the hart waits for the answer to a request, and so does the work of the disk and of the network card (OB-GC-ENV-EVENT-DELIVERY-V7).")
    (satisfies "OB-GC-ENV-EVENT-DELIVERY-V7"))

  (serial-console
    (device "uart0"))

  (boot
    (image-format elf64)
    (load-region "ram0")
    (entry image-entry)
    (register-state cold-reset-state)
    (comment "OB-GC-ENV-RESET-V7. QEMU's machine starts in its own ROM and passes the hart's number and a device tree in a0"
             "and a1; here both read 0, which is also the hart's number")
    (argument-convention none)
    (firmware-services none)
    (abi freestanding)
    (hardware-description hardware-sexp-internal))

  (test-control
    (console-capture host-console)
    (completion test-device-or-idle-or-step-budget)
    (comment "a program says that it has finished through test0; one that does not ends as on the first board")
    (reset cold-reload)
    (input-injection recorded-backends)
    (execution-budget step-budget)
    (trace-selection absent)
    (snapshots snapshot-resume))

  (decision
    (id "D-COMP-SCOPE")
    (authority laboratory)
    (statement "The board composes rv64gc-lab-v0 with six devices: a 16550 serial port, a core-local interruptor, a test device, an interrupt controller, a disk and a network card. It has one hart, and no display or clock of the day.")
    (source "P7-COMPUTER.2 and .4 (docs/tasks/P7-COMPUTER.md); systems/headless-suite-v0.sexp"))

  (decision
    (id "D-COMP-STATUS")
    (authority laboratory)
    (statement "The board is experimental. It can never outrank its processor, and no release decision has been taken for it.")
    (source "P7-COMPUTER tree; D-VIRT-STATUS of virtboard-lab-v0"))

  (decision
    (id "D-COMP-LIKE-VIRTBOARD")
    (authority laboratory)
    (statement "What the board shares with virtboard-lab-v0 is the same there and here: the processor, RAM, the serial port with its line, the timer block, the test device, and their addresses. The model builds this board on that one. Every difference is a decision below: the interrupts, the disk, the network card, and what a reset leaves.")
    (source "profiles/virtboard-lab-v0/board.sexp; P7-COMPUTER.2"))

  (decision
    (id "D-COMP-MEMORY-MAP")
    (authority laboratory)
    (statement "The bases are those of QEMU's RISC-V virt machine: the test device at 0x10_0000, the timer block at 0x200_0000, the interrupt controller at 0xc00_0000, the serial port at 0x1000_0000, the disk at 0x1000_1000, the network card at 0x1000_2000 and RAM at 0x8000_0000. RAM is 128 MiB, as archogen's target states. The serial region is the part's 8 registers and no more, one byte apart; QEMU reserves 0x100 bytes there. The controller's region is as long as QEMU's, and the block uses its first 0x20_2000 bytes. The disk and the card are at the first two of the eight places that QEMU has for such devices; nothing answers at the other six. Regions are ranges of one 64-bit physical space of bytes, the generator refuses two that overlap, and an access outside every region is an access fault.")
    (source "QEMU 9c88811b hw/riscv/virt.c, virt_memmap, create_fdt_virtio and serial_mm_init; AG-OS.1; profiles/rv64gc-lab-v0/contract-obligations.sexp (OB-GC-ENV-ADDRESS-UNITS)")
    (satisfies "OB-GC-ENV-ADDRESS-UNITS"))

  (decision
    (id "D-COMP-RESET")
    (authority laboratory)
    (statement "The board has one reset, cold, and it is complete before the guest's first access. Whatever a device's source leaves open after power-on holds 0: mtimecmp, the scratch register, divisor and receive buffer of the serial port, every register of the interrupt controller, and the queues and the selectors of the disk and of the network card. So nothing interrupts before a program has set it up. A reset leaves what is on the disk, stable or not: only a loss of power takes what is not. A program that asks test0 for a reset ends its run with that request; whoever runs it may start the board again from its cold state, with the image loaded again and the same disk.")
    (source "QEMU 9c88811b hw/misc/sifive_test.c; FU540-C000 v1p5 §9.3; SLLS177I Table 7-2; RISC-V PLIC 1.0.0; VIRTIO 1.2 §2.4, §4.2.2.1; P7-COMPUTER.2")
    (answers "OB-16550-RESET-KEEPS")
    (answers "OB-CLINT-MTIMECMP-RESET")
    (answers "OB-FINISH-RESET-REACH")
    (answers "OB-PLIC-RESET")
    (answers "OB-VBLK-RESET-REST")
    (answers "OB-VNET-RESET-REST"))

  (decision
    (id "D-COMP-TIME")
    (authority laboratory)
    (statement "The machine has one clock, mtime, at 10 MHz, and one step of the hart is one tick, a waiting hart's too. So time passes as the program runs and is the same in every run. It says nothing about how long the program takes on hardware. The levels of clint0 follow mtime, mtimecmp and msip at once, and the hart sees them before its next step.")
    (source "FU540-C000 v1p5 §9.3; RISC-V Machine-Level ISA 1.13 §2.1.2.1; QEMU 9c88811b include/hw/intc/riscv_aclint.h, RISCV_ACLINT_DEFAULT_TIMEBASE_FREQ; AG-OS.1")
    (answers "OB-CLINT-MTIME-TICK")
    (answers "OB-CLINT-MTIP-DELAY"))

  (decision
    (id "D-COMP-HARTS")
    (authority laboratory)
    (statement "One hart, number 0. The registers that clint0 would have for others are reserved offsets.")
    (source "AG-OS.1; FU540-C000 v1p5 §9.1, Table 37")
    (answers "OB-CLINT-HARTS"))

  (decision
    (id "D-COMP-ACCESS-POLICY")
    (authority laboratory)
    (statement "Each device answers a load or a store of the widths declared for it, naturally aligned and wholly inside its region: one byte at uart0, whose registers are one byte apart; 2 or 4 bytes at test0; 4 or 8 bytes at clint0, where msip takes 4 only and 4 bytes at mtime or mtimecmp reach one half; 4 bytes at plic0 and at the registers of disk0 and net0; and 1, 2 or 4 bytes at the configuration space of these two, from offset 0x100. A reserved offset of clint0 or plic0 reads 0 and ignores writes, and so does an offset of disk0 or net0 that names no register, a register used the wrong way round, a field of the configuration space whose feature is not offered, and the registers of a source or a context that plic0 does not have. The models count those accesses. Every other request that touches a region is refused with an access fault and no side effect: another width, an access that leaves the region, an atomic read, SC's permission check, an instruction fetch and a page-table walk. A misaligned load or store never reaches a device: the CPU raises its address-misaligned exception first (OB-GC-FAULT-PRIORITY-V2). RAM is little-endian main memory and answers them all. For clint0 this departs from its manual, which marks the region for atomic operations: AMOSWAP.W at msip works on the FU540 and traps here, because the processor's contract gives an AtomicLoad to main memory alone.")
    (source "SLLS177I §7; FU540-C000 v1p5 §4.5, Table 6 and §9.1, Table 37; QEMU 9c88811b hw/misc/sifive_test.c; RISC-V PLIC 1.0.0 §3; VIRTIO 1.2 §4.2.2; profiles/rv64gc-lab-v0/contract-obligations.sexp (OB-GC-ENV-DATA-ACCESS-V4)")
    (answers "OB-16550-BUS")
    (answers "OB-CLINT-ACCESS-OTHER")
    (answers "OB-CLINT-RESERVED")
    (answers "OB-FINISH-WIDTH-OTHER")
    (answers "OB-PLIC-ACCESS-OTHER")
    (answers "OB-PLIC-RESERVED")
    (answers "OB-VBLK-ACCESS-OTHER")
    (answers "OB-VBLK-DIRECTION")
    (answers "OB-VBLK-CONFIG-ABSENT")
    (answers "OB-VNET-ACCESS-OTHER")
    (answers "OB-VNET-DIRECTION")
    (answers "OB-VNET-CONFIG-ABSENT")
    (satisfies "OB-GC-ENV-DATA-ACCESS-V4"))

  (decision
    (id "D-COMP-FETCH")
    (authority laboratory)
    (statement "Instruction fetch is served from RAM only, sixteen bits for each parcel the CPU asks for: every device region is declared non-executable, so no fetch reaches a device and no fetch has a side effect.")
    (source "profiles/rv64gc-lab-v0/contract-obligations.sexp (OB-GC-ENV-FETCH-SUPPLY)")
    (satisfies "OB-GC-ENV-FETCH-SUPPLY"))

  (decision
    (id "D-COMP-PAGE-TABLES")
    (authority laboratory)
    (statement "Page tables live in RAM only. The hart walks the bytes that are there, whether a program wrote them, the disk or the network card. A walk that reaches a device region is refused, and the CPU reports the access fault of the original access.")
    (source "profiles/rv64gc-lab-v0/contract-obligations.sexp (OB-GC-ENV-TRANSLATION-INPUTS-V7)")
    (satisfies "OB-GC-ENV-TRANSLATION-INPUTS-V7"))

  (decision
    (id "D-COMP-DEVICE-MEMORY")
    (authority laboratory)
    (statement "disk0 and net0 read and write RAM by themselves, by physical address, and they are the only devices that do. They work between two steps of the hart, never within one, and the disk before the card, so everything the program did before is complete by then and the next step sees all that they wrote. The board reports each of their writes to the hart, address and length, before the next step, and the hart drops a reservation that one of them touches. RAM is all that they reach: a part of a request or of a packet that lies outside, or in a device's region, breaks the queue, whether or not the request would touch it.")
    (source "RISC-V Unprivileged ISA, A extension §12.1.2; VIRTIO 1.2 §2.7; profiles/rv64gc-lab-v0/contract-obligations.sexp (OB-GC-ENV-ORDERING-V7, OB-GC-ENV-RESERVATION-EVENTS-V7)")
    (satisfies "OB-GC-ENV-ORDERING-V7")
    (satisfies "OB-GC-ENV-RESERVATION-EVENTS-V7"))

  (decision
    (id "D-COMP-PLIC-SHAPE")
    (authority laboratory)
    (statement "plic0 has 95 sources and two contexts: 0 is hart 0 in machine mode, whose notification is MEIP, and 1 is hart 0 in supervisor mode, whose notification is the controller's signal into SEIP. Source 1 is the disk, source 2 the network card and source 10 the serial port, whose pin INTRPT reaches the controller whatever OUT2 says; nothing is connected to the others. Priorities and thresholds have 3 bits, from 0 to 7, for every source and context. No enable bit is hardwired, and every source is level-sensitive, so there is no gateway that counts edges.")
    (source "QEMU 9c88811b hw/riscv/virt.c, create_fdt_socket_plic and virt_create_plic; the held README of QEMU's machine (VIRTIO_IRQ, UART0_IRQ, 96 sources, 3 priority bits); RISC-V PLIC 1.0.0; SLLS177I §4")
    (answers "OB-PLIC-SOURCES")
    (answers "OB-PLIC-CONTEXTS")
    (answers "OB-PLIC-PRIORITY-BITS")
    (answers "OB-PLIC-THRESHOLD-BITS")
    (answers "OB-PLIC-ENABLE-FIXED")
    (answers "OB-PLIC-REQUEST-EDGE"))

  (decision
    (id "D-COMP-PLIC-SILENCES")
    (authority laboratory)
    (statement "Where the PLIC specification says nothing, plic0 behaves as follows. A notification follows its cause at once, and the hart sees it before its next step. A claim does not return a source of priority 0, for such a source never interrupts. A completion for a source of which no claim is open does nothing, and neither does a store to the pending bits.")
    (source "RISC-V PLIC 1.0.0 §4 to §9; profiles/riscv-plic-lab-v0/requirements.sexp; P7-COMPUTER.2")
    (answers "OB-PLIC-NOTIFY-DELAY")
    (answers "OB-PLIC-CLAIM-PRIORITY-0")
    (answers "OB-PLIC-COMPLETE-UNCLAIMED")
    (answers "OB-PLIC-PENDING-WRITE"))

  (decision
    (id "D-COMP-DISK-TIME")
    (authority laboratory)
    (statement "From a notification on, disk0 looks at its queue each 1,000 ticks of the board's time, which is 100 microseconds and which no store to mtime moves, and carries out one request each time, whatever its size, until it finds none. So a program sees a disk that is busy for a while, as on hardware, and the same one in every run. Requests are carried out and given back in the order in which the driver offered them. The number is a choice of the board and says nothing about a real disk's speed.")
    (source "VIRTIO 1.2 §2.7.13, §2.7.14; P7-COMPUTER.2")
    (answers "OB-VBLK-TIME")
    (answers "OB-VBLK-ORDER"))

  (decision
    (id "D-COMP-DISK-OFFER")
    (authority laboratory)
    (statement "disk0 offers three features: VIRTIO_F_VERSION_1, VIRTIO_BLK_F_FLUSH, and VIRTIO_BLK_F_SEG_MAX with 126 parts for a request's data; a disk that can only be read offers VIRTIO_BLK_F_RO too. Its queue has up to 128 descriptors, and it asks for every notification. VendorID reads SEML, and the identification is semulith-lab-disk. A driver that does not accept VIRTIO_F_VERSION_1 gets no FEATURES_OK.")
    (source "VIRTIO 1.2 §4.2.2, §5.2.3, §5.2.6, §6; profiles/virtio-blk-lab-v0/requirements.sexp")
    (answers "OB-VBLK-VENDOR")
    (answers "OB-VBLK-FEATURES-CHOICE")
    (answers "OB-VBLK-FEATURES-VERSION")
    (answers "OB-VBLK-QUEUE-SIZE")
    (answers "OB-VBLK-NOTIFY-LESS")
    (answers "OB-VBLK-ID-STRING"))

  (decision
    (id "D-COMP-DISK-SILENCES")
    (authority laboratory)
    (statement "Where VIRTIO says nothing because a driver must not do it, disk0 behaves as follows. A feature written once FEATURES_OK is set, a store to a queue that is ready, and a notification before DRIVER_OK or for no ready queue do nothing. A store to Status leaves each flag set that it leaves out, and sets those it names. A queue that is made ready again starts at its beginning. A queue that breaks its rules, or a request with no room for its header or its status, stops the device, which sets DEVICE_NEEDS_RESET and works again after a reset. A request that does not fit the disk fails with VIRTIO_BLK_S_IOERR, and no part of it is carried out.")
    (source "VIRTIO 1.2 §2.1, §2.7, §3.1.1, §5.2.6; profiles/virtio-blk-lab-v0/requirements.sexp")
    (answers "OB-VBLK-FEATURES-LATE")
    (answers "OB-VBLK-STATUS-CLEAR")
    (answers "OB-VBLK-QUEUE-LOCKED")
    (answers "OB-VBLK-EARLY-NOTIFY")
    (answers "OB-VBLK-QUEUE-RESTART")
    (answers "OB-VBLK-QUEUE-BROKEN")
    (answers "OB-VBLK-REQUEST-SHORT")
    (answers "OB-VBLK-BEYOND"))

  (decision
    (id "D-COMP-DISK-POWER")
    (authority laboratory)
    (statement "What a program wrote and no flush made stable is lost when the power goes, and the sector holds what it held before. The power goes when whoever runs the board says so: at the end of a run that asked for no reset. So a program that forgets to flush finds that out here.")
    (source "VIRTIO 1.2 §5.2.6.2; systems/headless-suite-v0.sexp (W-DISK-KEEPS); P7-COMPUTER.2")
    (answers "OB-VBLK-POWER-LOSS"))

  (decision
    (id "D-COMP-NET-TIME")
    (authority laboratory)
    (statement "From a notification of its sending queue on, net0 looks at that queue each 1,000 ticks of the board's time, which is 100 microseconds, and sends one packet each time, whatever its length, until it finds none. A packet that arrives is given to the driver in the tick of its arrival. So the card moves up to 15 megabytes a second in each direction. The number is a choice of the board, near a network of 100 megabits a second.")
    (source "VIRTIO 1.2 §2.6, §2.7.13; P7-COMPUTER.4")
    (answers "OB-VNET-TIME"))

  (decision
    (id "D-COMP-NET-OFFER")
    (authority laboratory)
    (statement "net0 offers two features: VIRTIO_F_VERSION_1 and VIRTIO_NET_F_MAC. Its address is 02:53:45:4d:4c:01, whose second bit marks an address that no manufacturer has given out. Each of its two queues has up to 128 descriptors, it asks for every notification, and VendorID reads SEML. It completes no check sum and cuts no segments, and it does not say whether the link is up, so a driver takes it as up. A driver that does not accept VIRTIO_F_VERSION_1 gets no FEATURES_OK.")
    (source "VIRTIO 1.2 §4.2.2, §5.1.3, §5.1.4, §6; profiles/virtio-net-lab-v0/requirements.sexp")
    (answers "OB-VNET-VENDOR")
    (answers "OB-VNET-ADDRESS-VALUE")
    (answers "OB-VNET-FEATURES-CHOICE")
    (answers "OB-VNET-FEATURES-VERSION")
    (answers "OB-VNET-QUEUE-SIZE")
    (answers "OB-VNET-NOTIFY-LESS"))

  (decision
    (id "D-COMP-NET-SILENCES")
    (authority laboratory)
    (statement "Where VIRTIO says nothing because a driver must not do it, net0 behaves as disk0 does: a feature written too late, a store to a queue that is ready and a notification that comes too early do nothing, a store to Status leaves each flag set that it leaves out and sets those it names, a queue that is made ready again starts at its beginning, and a queue that breaks its rules stops the device, which sets DEVICE_NEEDS_RESET and works again after a reset. So does a chain that has no room for the header, or that has parts of the wrong direction. A packet whose header asks for a check sum or for segments is sent as it is. One of fewer than 14 or more than 1514 bytes is not sent, and its chain is given back. The model counts both. In the header of a packet that has arrived the fields that nothing prescribes are 0.")
    (source "VIRTIO 1.2 §2.1, §2.7, §3.1.1, §5.1.6; profiles/virtio-net-lab-v0/requirements.sexp")
    (answers "OB-VNET-FEATURES-LATE")
    (answers "OB-VNET-STATUS-CLEAR")
    (answers "OB-VNET-QUEUE-LOCKED")
    (answers "OB-VNET-EARLY-NOTIFY")
    (answers "OB-VNET-QUEUE-RESTART")
    (answers "OB-VNET-QUEUE-BROKEN")
    (answers "OB-VNET-SEND-OFFLOAD")
    (answers "OB-VNET-SEND-SIZE")
    (answers "OB-VNET-SEND-BROKEN")
    (answers "OB-VNET-RECEIVE-REST")
    (answers "OB-VNET-RECEIVE-BROKEN"))

  (decision
    (id "D-COMP-NET-WIRE")
    (authority laboratory)
    (statement "The other end of the network is outside the board, and what comes from there is an input of the run: a list of packets, each with the tick of its arrival, counted from the reset. The same list gives the same run. A packet needs at least 1,000 ticks from one end to the other, so nobody outside has to be asked more often than that. The wire loses nothing, doubles nothing and keeps the order. A packet is lost where the driver has no buffer for it, or one that is too small, and the model counts it; the buffer waits for the next. Every packet that arrives is given to the driver, whatever address it names. A reset takes what is on the wire.")
    (source "VIRTIO 1.2 §5.1.6.3, §5.1.6.5; docs/tasks/P7-COMPUTER.md (ENV-03); systems/headless-suite-v0.sexp (W-NET-FETCH); P7-COMPUTER.4")
    (answers "OB-VNET-RECEIVE-EMPTY")
    (answers "OB-VNET-RECEIVE-ROOM")
    (answers "OB-VNET-RECEIVE-FILTER"))

  (decision
    (id "D-COMP-UART-WIRE")
    (authority laboratory)
    (statement "The serial line runs on the machine's one clock. The part's input clock is 3,686,400 Hz, the value QEMU's device tree gives: its cycles are counted from the ticks of mtime, and none is lost. The part's RCLK is its own BAUDOUT, and a divisor of 0 counts as 1. The other end is a terminal at the same speed, in the format that the part has when a character begins. It sends the recording, one character directly after another, from the moment the program has set a format, which is a write to LCR with bit 7 clear. It waits while the receiver has no free place, and in loop-back, so a character that arrives is never overrun, and none has an error. A program that enters loop-back while a character is on the line loses or spoils it, one that clears the receiver's FIFO loses what it holds, and a character written with no place free is lost. The terminal shows what arrives whole, so it shows nothing of a break. The modem inputs CTS, DSR and DCD are active, as from a terminal that is always ready, and RI is not. When a run ends, the terminal stops sending and the characters still in the transmitter leave; no access of the guest can observe that. A character has arrived in the middle of its first stop bit. What has not arrived by then is still the terminal's, and it sends that to the machine's next start.")
    (source "QEMU 9c88811b hw/riscv/fdt-common.c, UART_STD_CLOCK_FREQ; SLLS177I §7, Table 7-1; P5-BOARD.15")
    (answers "OB-16550-INPUTS")
    (answers "OB-16550-DIVISOR-ZERO"))

  (decision
    (id "D-COMP-UART-SILENCES")
    (authority laboratory)
    (statement "Where SLLS177I says nothing, the board's serial port behaves as follows, and none of it is a fact about the part. A write to LSR or MSR, or of the reserved FCR bits, does nothing. Clearing the receiver FIFO leaves the errors that LSR already shows. A read of RBR with no character waiting returns the last one again, and the bits above a short character read 0. A character written to THR with no place free is lost. IER bit 0 enables the time-out, and IIR names the received data interrupt before it. Auto-CTS works without the FIFOs, and auto-RTS does not. The model counts what a guest cannot see.")
    (source "SLLS177I §7; profiles/tl16c550c-lab-v0/requirements.sexp; P5-BOARD.15")
    (answers "OB-16550-FCR-RESERVED")
    (answers "OB-16550-FCR-ERRORS")
    (answers "OB-16550-RBR-EMPTY")
    (answers "OB-16550-RBR-UPPER")
    (answers "OB-16550-THR-FULL")
    (answers "OB-16550-LSR-WRITE")
    (answers "OB-16550-MSR-WRITE")
    (answers "OB-16550-TIMEOUT-ENABLE")
    (answers "OB-16550-TIMEOUT-TIE")
    (answers "OB-16550-AUTOFLOW-NO-FIFO"))

  (decision
    (id "D-COMP-END")
    (authority laboratory)
    (statement "The board stops when the instruction that asked test0 has finished: the program executes nothing after it. So the first request counts, and no second one can be made. The run's outcome is the request, with its code.")
    (source "QEMU 9c88811b hw/misc/sifive_test.c, sifive_test_write; P5-BOARD.15")
    (answers "OB-FINISH-STOP")))
