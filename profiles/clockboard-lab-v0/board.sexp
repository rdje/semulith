;; board.sexp — the canonical board definition of clockboard-lab-v0 (BOARD-COMPOSE.7, 2026-12-25).
;; Validate: python3 scripts/check_sexp_schema.py profiles/clockboard-lab-v0/board.sexp schema/board.sexp
;;
;; The second board (virtboard-lab-v0) with the interrupt controller of the third and QEMU's clock of the day. The addresses and the
;; numbers of the interrupts are those of QEMU's RISC-V virt machine. The date at which it is switched on is a fact of this file, so a
;; program sees the same times in every run, and it lies 4 milliseconds before the low half of the time runs over.
;; Nobody wrote a model for it: the machine is put together from this file (crates/semulith-board/src/assembled.rs).
;; The narrative is DOSSIER.md; the verdict is COMPOSITION-VERDICT.md; the maps are generated.

(board
  (id "clockboard-lab-v0")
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
    (id "rtc0")
    (unit "goldfish-rtc-lab-v0")
    (kind goldfish-rtc)
    (material "QEMU-GOLDFISH-RTC-C")
    (revision "11.1.50, commit 9c88811b81a935a172c5c873b2ada2d9b38a5f74")
    (sha256 "8fc161a83f55f87fd212b2ef550cc81a4dbed99f2ec7232375ad3a73a08a2aad")
    (access-widths 32)
    (interrupt controller-source)
    (interrupt-source 11)
    (starts-at-ns 1798203155000000000)
    (comment "2026-12-25 12:52:35 UTC, in nanoseconds since the beginning of 1970")
    (backend
      (rx none)
      (tx none)))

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
      (name "rtc0")
      (base "0x10_1000")
      (size "0x1000")
      (kind mmio)
      (executable false)
      (device "rtc0")))

  (reset
    (kinds cold)
    (entry "the loaded image's entry address, in M mode — rv64gc-lab-env-v7, OB-GC-ENV-RESET-V7")
    (comment "the cold state of the hart is the processor's own, cited and not restated; the clock goes on")
    (retained-state clock)
    (satisfies "OB-GC-ENV-RESET-V7"))

  (timers
    (present true)
    (device "clint0")
    (frequency-hz 10000000)
    (ticks-per-step 1)
    (reason "clint0 holds mtime. Each step of the hart is one tick, and time reads mtime (OB-GC-ENV-VIRTUAL-TIME-V6). rtc0 goes with the same steps, 100 ns with each. No host time reaches the guest. Between two steps the board hands the hart the two levels of clint0, MSIP and MTIP, and the two notifications of plic0, MEIP and the controller's signal into SEIP (OB-GC-ENV-INTERRUPT-SOURCES-V6).")
    (satisfies "OB-GC-ENV-VIRTUAL-TIME-V6")
    (satisfies "OB-GC-ENV-INTERRUPT-SOURCES-V6"))

  (interrupt-controller
    (present true)
    (device "plic0")
    (sources 95)
    (priority-bits 3)
    (context "hart 0 in machine mode")
    (context "hart 0 in supervisor mode")
    (reason "plic0 brings the requests of the serial port and of the clock to the hart. The lines of the devices, the timer block's levels and the controller's notifications change between two steps only, never while the hart waits for the answer to a request (OB-GC-ENV-EVENT-DELIVERY-V7).")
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
    (comment "a program says that it has finished through test0; one that does not ends as on the other boards")
    (reset cold-reload)
    (input-injection recorded-backends)
    (execution-budget step-budget)
    (trace-selection absent)
    (snapshots snapshot-resume))

  (decision
    (id "D-CLOCK-SCOPE")
    (authority laboratory)
    (statement "The board composes rv64gc-lab-v0 with five devices: a 16550 serial port, a core-local interruptor, a test device, an interrupt controller and the goldfish real-time clock of QEMU's machine. It has one hart, and no disk, network card or watchdog. It is there for software that reads the date or sets an alarm, and archogen asked for it.")
    (source "BOARD-COMPOSE.7 (docs/tasks/BOARD-COMPOSE.md); AG-OS (docs/tasks/AG-OS.md)"))

  (decision
    (id "D-CLOCK-STATUS")
    (authority laboratory)
    (statement "The board is experimental. It can never outrank its processor, and no release decision has been taken for it.")
    (source "BOARD-COMPOSE tree; D-VIRT-STATUS of virtboard-lab-v0"))

  (decision
    (id "D-CLOCK-MEMORY-MAP")
    (authority laboratory)
    (statement "The bases are those of QEMU's RISC-V virt machine: the test device at 0x10_0000, the clock at 0x10_1000, the timer block at 0x200_0000, the interrupt controller at 0xc00_0000, the serial port at 0x1000_0000 and RAM at 0x8000_0000. RAM is 128 MiB, as archogen's target states. The serial region is the part's 8 registers and no more, one byte apart; QEMU reserves 0x100 bytes there. The clock's region has 4 KiB, as in QEMU, and the part answers in its first 0x24 bytes. The controller's region is as long as QEMU's, and the block uses its first 0x20_2000 bytes. Regions are ranges of one 64-bit physical space of bytes, the generator refuses two that overlap, and an access outside every region is an access fault.")
    (source "QEMU 9c88811b hw/riscv/virt.c, virt_memmap and serial_mm_init; AG-OS.1; profiles/rv64gc-lab-v0/contract-obligations.sexp (OB-GC-ENV-ADDRESS-UNITS)")
    (satisfies "OB-GC-ENV-ADDRESS-UNITS"))

  (decision
    (id "D-CLOCK-RESET")
    (authority laboratory)
    (statement "The board has one reset, cold, and it is complete before the guest's first access. Whatever a device's source leaves open after power-on holds 0: mtimecmp, the scratch register, divisor and receive buffer of the serial port, every register of the interrupt controller, and what rtc0 has kept of the time before the first read of TIME_LOW. So nothing interrupts before a program has set it up. A program that asks test0 for a reset ends its run with that request; whoever runs it may start the board again from its cold state, with the image loaded again. rtc0 then goes on: its time stands where it stood, a date that a program wrote included, and so does the half that TIME_HIGH reads, while its alarm, its request and its enable bit are gone. mtime begins with 0 again.")
    (source "QEMU 9c88811b hw/misc/sifive_test.c and hw/rtc/goldfish_rtc.c, goldfish_rtc_reset; FU540-C000 v1p5 §9.3; SLLS177I Table 7-2; RISC-V PLIC 1.0.0; BOARD-COMPOSE.7")
    (answers "OB-16550-RESET-KEEPS")
    (answers "OB-CLINT-MTIMECMP-RESET")
    (answers "OB-FINISH-RESET-REACH")
    (answers "OB-PLIC-RESET")
    (answers "OB-RTC-READ-HIGH-FIRST"))

  (decision
    (id "D-CLOCK-TIME")
    (authority laboratory)
    (statement "The machine's time is counted in steps of the hart, a waiting hart's too. mtime goes at 10 MHz, one tick with each step. So time passes as the program runs and is the same in every run. It says nothing about how long the program takes on hardware. The levels of clint0 follow mtime, mtimecmp and msip at once, and the hart sees them before its next step.")
    (source "FU540-C000 v1p5 §9.3; RISC-V Machine-Level ISA 1.13 §2.1.2.1; QEMU 9c88811b include/hw/intc/riscv_aclint.h, RISCV_ACLINT_DEFAULT_TIMEBASE_FREQ; AG-OS.1")
    (answers "OB-CLINT-MTIME-TICK")
    (answers "OB-CLINT-MTIP-DELAY"))

  (decision
    (id "D-CLOCK-DATE")
    (authority laboratory)
    (statement "rtc0 is switched on at 2026-12-25 12:52:35 UTC and moves on by 100 ns with each step of the hart, between two steps. The first step sees the date itself, so until a program writes one of the two clocks the time is the date and 100 ns for each tick of mtime. No host clock is asked. The date is in whole seconds, as QEMU's is, and was chosen: 3,998,208 ns later the low half of the time runs over, so the 39,984th step is the first that reads the next high half. A program that reads the two halves in the wrong order can be caught there within its first 4 milliseconds. An alarm rings between two steps, with the step that brings the time to it or past it, and one that is set centuries ahead waits like any other.")
    (source "QEMU 9c88811b hw/rtc/goldfish_rtc.c, goldfish_rtc_realize and goldfish_rtc_get_count; profiles/goldfish-rtc-lab-v0/requirements.sexp; BOARD-COMPOSE.7")
    (answers "OB-RTC-START")
    (answers "OB-RTC-GRAIN")
    (answers "OB-RTC-RING-DELAY")
    (answers "OB-RTC-ALARM-FAR"))

  (decision
    (id "D-CLOCK-HARTS")
    (authority laboratory)
    (statement "One hart, number 0. The registers that clint0 would have for others are reserved offsets.")
    (source "AG-OS.1; FU540-C000 v1p5 §9.1, Table 37")
    (answers "OB-CLINT-HARTS"))

  (decision
    (id "D-CLOCK-ACCESS-POLICY")
    (authority laboratory)
    (statement "Each device answers a load or a store of the widths declared for it, naturally aligned and wholly inside its region: one byte at uart0, whose registers are one byte apart; 2 or 4 bytes at test0; 4 or 8 bytes at clint0, where msip takes 4 only and 4 bytes at mtime or mtimecmp reach one half; and 4 bytes at plic0 and rtc0. A reserved offset of clint0 or plic0 reads 0 and ignores writes, and so do the registers of a source or a context that plic0 does not have, offset 0x20 of rtc0, and a register of rtc0 used the wrong way round. The models count those accesses. Every other request that touches a region is refused with an access fault and no side effect: another width, an access that leaves the region, one at rtc0 from offset 0x24 on, an atomic read, SC's permission check, an instruction fetch and a page-table walk. A misaligned load or store never reaches a device: the CPU raises its address-misaligned exception first (OB-GC-FAULT-PRIORITY-V2). RAM is little-endian main memory and answers them all. For clint0 this departs from its manual, which marks the region for atomic operations: AMOSWAP.W at msip works on the FU540 and traps here, because the processor's contract gives an AtomicLoad to main memory alone.")
    (source "SLLS177I §7; FU540-C000 v1p5 §4.5, Table 6 and §9.1, Table 37; QEMU 9c88811b hw/misc/sifive_test.c and hw/rtc/goldfish_rtc.c, goldfish_rtc_ops; RISC-V PLIC 1.0.0 §3; profiles/rv64gc-lab-v0/contract-obligations.sexp (OB-GC-ENV-DATA-ACCESS-V4)")
    (answers "OB-16550-BUS")
    (answers "OB-CLINT-ACCESS-OTHER")
    (answers "OB-CLINT-RESERVED")
    (answers "OB-FINISH-WIDTH-OTHER")
    (answers "OB-PLIC-ACCESS-OTHER")
    (answers "OB-PLIC-RESERVED")
    (answers "OB-RTC-WIDTH-OTHER")
    (satisfies "OB-GC-ENV-DATA-ACCESS-V4"))

  (decision
    (id "D-CLOCK-FETCH")
    (authority laboratory)
    (statement "Instruction fetch is served from RAM only, sixteen bits for each parcel the CPU asks for: every device region is declared non-executable, so no fetch reaches a device and no fetch has a side effect.")
    (source "profiles/rv64gc-lab-v0/contract-obligations.sexp (OB-GC-ENV-FETCH-SUPPLY)")
    (satisfies "OB-GC-ENV-FETCH-SUPPLY"))

  (decision
    (id "D-CLOCK-PAGE-TABLES")
    (authority laboratory)
    (statement "Page tables live in RAM only. A walk that reaches a device region is refused, and the CPU reports the access fault of the original access.")
    (source "profiles/rv64gc-lab-v0/contract-obligations.sexp (OB-GC-ENV-TRANSLATION-INPUTS-V7)")
    (satisfies "OB-GC-ENV-TRANSLATION-INPUTS-V7"))

  (decision
    (id "D-CLOCK-DEVICE-EFFECTS")
    (authority laboratory)
    (statement "No device is a bus master, so the board adds no second agent to memory, and nothing but the hart can end a reservation. What a load or a store does to a device is complete when it returns. What time does to one, a tick of mtime, an alarm or a character on the line, happens between two steps.")
    (source "FU540-C000 v1p5 §9; SLLS177I §7; profiles/rv64gc-lab-v0/contract-obligations.sexp (OB-GC-ENV-ORDERING-V7, OB-GC-ENV-RESERVATION-EVENTS-V7)")
    (satisfies "OB-GC-ENV-ORDERING-V7")
    (satisfies "OB-GC-ENV-RESERVATION-EVENTS-V7"))

  (decision
    (id "D-CLOCK-PLIC-SHAPE")
    (authority laboratory)
    (statement "plic0 has 95 sources and two contexts: 0 is hart 0 in machine mode, whose notification is MEIP, and 1 is hart 0 in supervisor mode, whose notification is the controller's signal into SEIP. Source 10 is the serial port, whose pin INTRPT reaches the controller whatever OUT2 says, and source 11 the clock; nothing is connected to the others. Priorities and thresholds have 3 bits, from 0 to 7, for every source and context. No enable bit is hardwired, and every source is level-sensitive, so there is no gateway that counts edges.")
    (source "QEMU 9c88811b hw/riscv/virt.c, create_fdt_socket_plic and virt_create_plic; the held README of QEMU's machine (UART0_IRQ, RTC_IRQ, 96 sources, 3 priority bits); RISC-V PLIC 1.0.0; SLLS177I §4")
    (answers "OB-PLIC-SOURCES")
    (answers "OB-PLIC-CONTEXTS")
    (answers "OB-PLIC-PRIORITY-BITS")
    (answers "OB-PLIC-THRESHOLD-BITS")
    (answers "OB-PLIC-ENABLE-FIXED")
    (answers "OB-PLIC-REQUEST-EDGE"))

  (decision
    (id "D-CLOCK-PLIC-SILENCES")
    (authority laboratory)
    (statement "Where the PLIC specification says nothing, plic0 behaves as follows. A notification follows its cause at once, and the hart sees it before its next step: a claim that takes the last request, a completion, a new priority, threshold or enable bit. After a completion the gateway forwards the next request at once if the line is still high. A device's line reaches the controller between two steps: the step after a store to CLEAR_INTERRUPT finds it low. A claim does not return a source of priority 0, for such a source never interrupts. A completion for a source of which no claim is open does nothing, and neither does a store to the pending bits.")
    (source "RISC-V PLIC 1.0.0 §4 to §9; profiles/riscv-plic-lab-v0/requirements.sexp; BOARD-COMPOSE.7")
    (answers "OB-PLIC-NOTIFY-DELAY")
    (answers "OB-PLIC-CLAIM-PRIORITY-0")
    (answers "OB-PLIC-COMPLETE-UNCLAIMED")
    (answers "OB-PLIC-PENDING-WRITE"))

  (decision
    (id "D-CLOCK-UART-WIRE")
    (authority laboratory)
    (statement "The serial line runs on the machine's one clock. The part's input clock is 3,686,400 Hz, the value QEMU's device tree gives: its cycles are counted from the ticks of mtime, and none is lost. The part's RCLK is its own BAUDOUT, and a divisor of 0 counts as 1. The other end is a terminal at the same speed, in the format that the part has when a character begins. It sends the recording, one character directly after another, from the moment the program has set a format, which is a write to LCR with bit 7 clear. It waits while the receiver has no free place, and in loop-back, so a character that arrives is never overrun, and none has an error. A program that enters loop-back while a character is on the line loses or spoils it, one that clears the receiver's FIFO loses what it holds, and a character written with no place free is lost. The terminal shows what arrives whole, so it shows nothing of a break. The modem inputs CTS, DSR and DCD are active, as from a terminal that is always ready, and RI is not. When a run ends, the terminal stops sending and the characters still in the transmitter leave; no access of the guest can observe that. A character has arrived in the middle of its first stop bit. What has not arrived by then is still the terminal's, and it sends that to the machine's next start.")
    (source "QEMU 9c88811b hw/riscv/fdt-common.c, UART_STD_CLOCK_FREQ; SLLS177I §7, Table 7-1; P5-BOARD.15")
    (answers "OB-16550-INPUTS")
    (answers "OB-16550-DIVISOR-ZERO"))

  (decision
    (id "D-CLOCK-UART-SILENCES")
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
    (id "D-CLOCK-END")
    (authority laboratory)
    (statement "The board stops when the instruction that asked test0 has finished: the program executes nothing after it. So the first request counts, and no second one can be made. The run's outcome is the request, with its code.")
    (source "QEMU 9c88811b hw/misc/sifive_test.c, sifive_test_write; P5-BOARD.15")
    (answers "OB-FINISH-STOP")))
