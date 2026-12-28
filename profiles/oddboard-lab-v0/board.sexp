;; board.sexp — the canonical board definition of oddboard-lab-v0 (BOARD-COMPOSE.3, 2026-12-25).
;; Validate: python3 scripts/check_sexp_schema.py profiles/oddboard-lab-v0/board.sexp schema/board.sexp
;;
;; The first board that nobody wrote a model for: the machine is put together from this file (crates/semulith-board/src/assembled.rs).
;; It is unlike QEMU's RISC-V virt machine on purpose, so that a program shows what it has taken from there without noticing.
;; The narrative is DOSSIER.md; the verdict is COMPOSITION-VERDICT.md; the maps are generated.

(board
  (id "oddboard-lab-v0")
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
    (access-widths 16)
    (access-widths 32)
    (interrupt controller-source)
    (interrupt-source 5)
    (register-spacing 4)
    (input-hz 24000000)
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

  (memory-map
    (region
      (name "rom0")
      (base "0x1_0000")
      (size "0x1000")
      (kind rom)
      (executable true)
      (program "rom/boot.s"))
    (region
      (name "ram0")
      (base "0x4000_0000")
      (size "0x100_0000")
      (kind ram)
      (executable true)
      (after-reset complemented-addresses))
    (region
      (name "ram1")
      (base "0x4110_0000")
      (size "0x6f0_0000")
      (kind ram)
      (executable true)
      (after-reset complemented-addresses))
    (region
      (name "test0")
      (base "0x900_0000")
      (size "0x1000")
      (kind mmio)
      (executable false)
      (device "test0"))
    (region
      (name "clint0")
      (base "0xa00_0000")
      (size "0x1_0000")
      (kind mmio)
      (executable false)
      (device "clint0"))
    (region
      (name "uart0")
      (base "0xb00_0000")
      (size "0x20")
      (kind mmio)
      (executable false)
      (device "uart0"))
    (region
      (name "plic0")
      (base "0x1c00_0000")
      (size "0x40_0000")
      (kind mmio)
      (executable false)
      (device "plic0")))

  (reset
    (kinds cold)
    (entry "the first byte of rom0, in M mode — rv64gc-lab-env-v7, OB-GC-ENV-RESET-V7; rom/boot.s goes on to the loaded image's entry address")
    (retained-state none)
    (satisfies "OB-GC-ENV-RESET-V7"))

  (timers
    (present true)
    (device "clint0")
    (frequency-hz 32768)
    (steps-per-tick 1024)
    (level-delay-steps 20)
    (reason "clint0 holds the machine's one clock, mtime, and time reads it (OB-GC-ENV-VIRTUAL-TIME-V6). No host time reaches the guest. Between two steps the board hands the hart the two levels of clint0, MSIP and MTIP, as they were 20 steps before, and the two notifications of plic0, MEIP and the controller's signal into SEIP (OB-GC-ENV-INTERRUPT-SOURCES-V6).")
    (satisfies "OB-GC-ENV-VIRTUAL-TIME-V6")
    (satisfies "OB-GC-ENV-INTERRUPT-SOURCES-V6"))

  (interrupt-controller
    (present true)
    (device "plic0")
    (sources 20)
    (priority-bits 2)
    (context "hart 0 in supervisor mode")
    (context "hart 0 in machine mode")
    (request-delay-steps 40)
    (reason "plic0 brings the request of the serial port to the hart. The line of the port, the timer block's levels and the controller's notifications change between two steps only, never while the hart waits for the answer to a request (OB-GC-ENV-EVENT-DELIVERY-V7).")
    (satisfies "OB-GC-ENV-EVENT-DELIVERY-V7"))

  (serial-console
    (device "uart0"))

  (boot
    (image-format elf64)
    (load-region "ram0")
    (entry image-entry)
    (register-state as-the-boot-program-leaves)
    (comment "D-ODD-BOOT says what each register holds")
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
    (id "D-ODD-SCOPE")
    (authority laboratory)
    (statement "The board composes rv64gc-lab-v0 with a serial port, a timer block, an interrupt controller and a test device. Nobody builds it. It exists to be unlike QEMU's RISC-V virt machine wherever a program may take that machine for the rule: a program that runs on both has taken less for granted. It has no watchdog, no disk, no network card and no clock of the day.")
    (source "BOARD-COMPOSE.3 (docs/tasks/BOARD-COMPOSE.md); AG-OS (docs/tasks/AG-OS.md)"))

  (decision
    (id "D-ODD-STATUS")
    (authority laboratory)
    (statement "The board is experimental. It can never outrank its processor, and no release decision has been taken for it.")
    (source "BOARD-COMPOSE tree; D-VIRT-STATUS of virtboard-lab-v0"))

  (decision
    (id "D-ODD-MEMORY-MAP")
    (authority laboratory)
    (statement "No region begins where QEMU's virt machine has the like: the boot memory is at 0x1_0000, the test device at 0x900_0000, the timer block at 0xa00_0000, the serial port at 0xb00_0000, the interrupt controller at 0x1c00_0000 and RAM at 0x4000_0000. RAM ends at 0x4800_0000 and has a gap: the 1 MiB from 0x4100_0000 on is reserved, and nothing answers there. A program is loaded into the 16 MiB below the gap. Regions are ranges of one 64-bit physical space of bytes, and no two overlap.")
    (source "BOARD-COMPOSE.3; QEMU 9c88811b hw/riscv/virt.c, virt_memmap, for what it is unlike; profiles/rv64gc-lab-v0/contract-obligations.sexp (OB-GC-ENV-ADDRESS-UNITS)")
    (satisfies "OB-GC-ENV-ADDRESS-UNITS"))

  (decision
    (id "D-ODD-RAM-AT-RESET")
    (authority laboratory)
    (statement "After a reset each aligned word of 4 bytes in RAM holds the complement of its own address, its low 32 bits. So no memory reads zero before a program has written it, and a word that is read from the wrong place can be told from every other within the RAM. The loader writes what a program's file holds, and zeros where the file only counts them, as ELF demands. All other memory is as the reset left it.")
    (source "RISC-V Machine-Level ISA 1.13 §2.4, which gives memory no value at a reset; BOARD-COMPOSE.3"))

  (decision
    (id "D-ODD-BOOT")
    (authority laboratory)
    (statement "The hart leaves its reset at the first byte of the boot memory, in machine mode. The program there is rom/boot.s, and no other program can write that memory. Its last 8 bytes hold the address of the loaded program's first instruction, put there with the program, and the boot program jumps to it. The loaded program begins in machine mode with mideleg 0x222 and medeleg 0xb109, both as firmware for a supervisor leaves them; with mtvec at a jump to itself in the boot memory; with every interrupt disabled; with a0 and a1 zero, the hart's number and no device tree; with t0 at its own first instruction; and with all ones in every other integer register and in mscratch and sscratch.")
    (source "RISC-V Machine-Level ISA 1.13 §2.1.1.8 and §2.4; SiFive FE310-G002 manual v1p7 §5.1, for a boot memory that jumps on; BOARD-COMPOSE.3"))

  (decision
    (id "D-ODD-RESET")
    (authority laboratory)
    (statement "The board has one reset, cold, and it is complete before the first access of the boot program. Whatever a device's source leaves open after power-on holds 0: mtimecmp, the scratch register, divisor and receive buffer of the serial port, and every register of the interrupt controller. As mtimecmp is 0, the timer interrupt is pending from the start. A program that asks test0 for a reset ends its run with that request; whoever runs it may start the board again from its cold state, with the image loaded again.")
    (source "QEMU 9c88811b hw/misc/sifive_test.c; FU540-C000 v1p5 §9.3; SLLS177I Table 7-2; RISC-V PLIC 1.0.0; BOARD-COMPOSE.3")
    (answers "OB-16550-RESET-KEEPS")
    (answers "OB-CLINT-MTIMECMP-RESET")
    (answers "OB-FINISH-RESET-REACH")
    (answers "OB-PLIC-RESET"))

  (decision
    (id "D-ODD-TIME")
    (authority laboratory)
    (statement "mtime ticks 32,768 times in a second, as from a watch crystal, and once for every 1,024 steps of the hart, a waiting hart's too. So the machine makes 33,554,432 steps in a second, a millisecond is no whole number of ticks, and two reads of the time close to each other mostly give the same value. The levels of clint0 follow mtime, mtimecmp and msip, and reach the hart 20 steps late, both ways: a program that writes mtimecmp in its handler and returns at once is interrupted again by the old level, which the specification allows. Time passes as the program runs and is the same in every run. It says nothing about how long the program takes on hardware.")
    (source "RISC-V Machine-Level ISA 1.13 §2.1.2.1; FU540-C000 v1p5 §9.3; BOARD-COMPOSE.3")
    (answers "OB-CLINT-MTIME-TICK")
    (answers "OB-CLINT-MTIP-DELAY"))

  (decision
    (id "D-ODD-HARTS")
    (authority laboratory)
    (statement "One hart, number 0, with machine, supervisor and user mode. The registers that clint0 would have for others are reserved offsets.")
    (source "AG-OS.1; FU540-C000 v1p5 §9.1, Table 37")
    (answers "OB-CLINT-HARTS"))

  (decision
    (id "D-ODD-ACCESS-POLICY")
    (authority laboratory)
    (statement "Each device answers a load or a store of the widths declared for it, naturally aligned and wholly inside its region: 1, 2 or 4 bytes at uart0, whose registers are 4 bytes apart; 2 or 4 bytes at test0; 4 or 8 bytes at clint0, where msip takes 4 only and 4 bytes at mtime or mtimecmp reach one half; 4 bytes at plic0. The serial port has 8 data lines: a wider load reads 0 above them, a wider store loses the rest, and an access that does not begin at a register is refused. A reserved offset of clint0 or plic0 reads 0 and ignores writes, and the model counts the access. Every other request that touches a region is refused with an access fault and no side effect: another width, an access that leaves the region, an atomic read, SC's permission check, an instruction fetch and a page-table walk. The boot memory answers loads and instruction fetches, and refuses the rest. A misaligned load or store never reaches a device: the CPU raises its address-misaligned exception first (OB-GC-FAULT-PRIORITY-V2). RAM is little-endian main memory and answers them all.")
    (source "SLLS177I §7; FU540-C000 v1p5 §4.5, Table 6 and §9.1, Table 37; QEMU 9c88811b hw/misc/sifive_test.c; RISC-V PLIC 1.0.0 §3; profiles/rv64gc-lab-v0/contract-obligations.sexp (OB-GC-ENV-DATA-ACCESS-V4)")
    (answers "OB-16550-BUS")
    (answers "OB-CLINT-ACCESS-OTHER")
    (answers "OB-CLINT-RESERVED")
    (answers "OB-FINISH-WIDTH-OTHER")
    (answers "OB-PLIC-ACCESS-OTHER")
    (answers "OB-PLIC-RESERVED")
    (satisfies "OB-GC-ENV-DATA-ACCESS-V4"))

  (decision
    (id "D-ODD-FETCH")
    (authority laboratory)
    (statement "Instruction fetch is served from RAM and from the boot memory, sixteen bits for each parcel the CPU asks for: every device region is declared non-executable, so no fetch reaches a device and no fetch has a side effect.")
    (source "profiles/rv64gc-lab-v0/contract-obligations.sexp (OB-GC-ENV-FETCH-SUPPLY)")
    (satisfies "OB-GC-ENV-FETCH-SUPPLY"))

  (decision
    (id "D-ODD-PAGE-TABLES")
    (authority laboratory)
    (statement "Page tables live in RAM only. A walk that reaches a device region, the boot memory or the gap is refused, and the CPU reports the access fault of the original access.")
    (source "profiles/rv64gc-lab-v0/contract-obligations.sexp (OB-GC-ENV-TRANSLATION-INPUTS-V7)")
    (satisfies "OB-GC-ENV-TRANSLATION-INPUTS-V7"))

  (decision
    (id "D-ODD-DEVICE-EFFECTS")
    (authority laboratory)
    (statement "No device is a bus master, so the board adds no second agent to memory, and nothing but the hart can end a reservation. What a load or a store does to a device is complete when it returns. What time does to one, a tick of mtime or a character on the line, happens between two steps.")
    (source "FU540-C000 v1p5 §9; SLLS177I §7; profiles/rv64gc-lab-v0/contract-obligations.sexp (OB-GC-ENV-ORDERING-V7, OB-GC-ENV-RESERVATION-EVENTS-V7)")
    (satisfies "OB-GC-ENV-ORDERING-V7")
    (satisfies "OB-GC-ENV-RESERVATION-EVENTS-V7"))

  (decision
    (id "D-ODD-PLIC-SHAPE")
    (authority laboratory)
    (statement "plic0 has 20 sources and two contexts, the other way round than on QEMU's machine: 0 is hart 0 in supervisor mode, whose notification is the controller's signal into SEIP, and 1 is hart 0 in machine mode, whose notification is MEIP. Source 5 is the serial port, whose pin INTRPT reaches the controller whatever OUT2 says; nothing is connected to the others. Priorities and thresholds have 2 bits, from 0 to 3, for every source and context, and the bits above them read 0: a priority of 4 is a priority of 0. No enable bit is hardwired, and every source is level-sensitive, so there is no gateway that counts edges.")
    (source "RISC-V PLIC 1.0.0; SLLS177I §4; BOARD-COMPOSE.3")
    (answers "OB-PLIC-SOURCES")
    (answers "OB-PLIC-CONTEXTS")
    (answers "OB-PLIC-PRIORITY-BITS")
    (answers "OB-PLIC-THRESHOLD-BITS")
    (answers "OB-PLIC-ENABLE-FIXED")
    (answers "OB-PLIC-REQUEST-EDGE"))

  (decision
    (id "D-ODD-PLIC-SILENCES")
    (authority laboratory)
    (statement "Where the PLIC specification says nothing, plic0 behaves as follows. After the completion of a source its gateway forwards the next request 40 steps later, if the line is then high. A notification follows its cause at once, and the hart sees it before its next step. A claim does not return a source of priority 0, for such a source never interrupts. A completion for a source of which no claim is open does nothing, and neither does a store to the pending bits.")
    (source "RISC-V PLIC 1.0.0 §4 to §9; profiles/riscv-plic-lab-v0/requirements.sexp; BOARD-COMPOSE.3")
    (answers "OB-PLIC-NOTIFY-DELAY")
    (answers "OB-PLIC-CLAIM-PRIORITY-0")
    (answers "OB-PLIC-COMPLETE-UNCLAIMED")
    (answers "OB-PLIC-PENDING-WRITE"))

  (decision
    (id "D-ODD-UART-WIRE")
    (authority laboratory)
    (statement "The part's input clock is 24,000,000 Hz, so a divisor of 13 gives 115,385 baud, and none gives 115,200 exactly. Its cycles are counted from the steps of the hart, and none is lost. All else is as on virtboard-lab-v0 (D-VIRT-UART-WIRE): the part's RCLK is its own BAUDOUT, a divisor of 0 counts as 1, and the other end is a terminal at the same speed and in the same format, which begins to send when the program has set a format, waits while the receiver has no free place, and is always ready.")
    (source "SLLS177I §7, Table 7-1; profiles/virtboard-lab-v0/board.sexp (D-VIRT-UART-WIRE)")
    (answers "OB-16550-INPUTS")
    (answers "OB-16550-DIVISOR-ZERO"))

  (decision
    (id "D-ODD-UART-SILENCES")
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
    (id "D-ODD-END")
    (authority laboratory)
    (statement "The board stops when the instruction that asked test0 has finished: the program executes nothing after it. So the first request counts, and no second one can be made. The run's outcome is the request, with its code.")
    (source "QEMU 9c88811b hw/misc/sifive_test.c, sifive_test_write; P5-BOARD.15")
    (answers "OB-FINISH-STOP")))
