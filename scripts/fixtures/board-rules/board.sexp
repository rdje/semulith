;; board.sexp — a frozen board that keeps every rule of systems/board-rules-v0.sexp (BOARD-COMPOSE.1). It is nobody's board: the controls
;; of `scripts/board_rules.py` change it in one point each, so a change of a real board never changes what a control proves.
(board
  (id "example-lab-v0")
  (version "0")
  (status experimental)
  (processor
    (unit "rv64gc-lab-v0")
    (version "3")
    (dossier-sha256 "0000000000000000000000000000000000000000000000000000000000000000")
    (contract "rv64gc-lab-env-v7")
    (contract-version "7"))

  (device
    (id "uart0")
    (unit "tl16c550c-lab-v0")
    (kind tl16c550c)
    (material "NONE")
    (revision "none")
    (sha256 "0000000000000000000000000000000000000000000000000000000000000000")
    (access-widths 8)
    (interrupt controller-source)
    (interrupt-source 3)
    (input-hz 3686400)
    (backend (rx recorded-input) (tx host-console)))

  (device
    (id "clint0")
    (unit "sifive-clint-lab-v0")
    (kind sifive-clint)
    (material "NONE")
    (revision "none")
    (sha256 "0000000000000000000000000000000000000000000000000000000000000000")
    (access-widths 32)
    (access-widths 64)
    (interrupt machine-levels)
    (backend (rx none) (tx none)))

  (device
    (id "plic0")
    (unit "riscv-plic-lab-v0")
    (kind riscv-plic)
    (material "NONE")
    (revision "none")
    (sha256 "0000000000000000000000000000000000000000000000000000000000000000")
    (access-widths 32)
    (interrupt external-levels)
    (backend (rx none) (tx none)))

  (device
    (id "disk0")
    (unit "virtio-blk-lab-v0")
    (kind virtio-blk)
    (material "NONE")
    (revision "none")
    (sha256 "0000000000000000000000000000000000000000000000000000000000000000")
    (access-widths 32)
    (interrupt controller-source)
    (interrupt-source 1)
    (steps-between-looks 1000)
    (backend (rx disk-image) (tx disk-image)))

  (memory-map
    (region (name "ram0") (base "0x8000_0000") (size "0x800_0000") (kind ram) (executable true))
    (region (name "uart0") (base "0x1000_0000") (size "0x100") (kind mmio) (executable false) (device "uart0"))
    (region (name "clint0") (base "0x200_0000") (size "0x1_0000") (kind mmio) (executable false) (device "clint0"))
    (region (name "plic0") (base "0xc00_0000") (size "0x60_0000") (kind mmio) (executable false) (device "plic0"))
    (region (name "disk0") (base "0x1000_1000") (size "0x1000") (kind mmio) (executable false) (device "disk0")))

  (reset (kinds cold) (entry "the image's entry") (retained-state disk) (satisfies "OB-NONE"))

  (timers
    (present true)
    (device "clint0")
    (frequency-hz 10000000)
    (ticks-per-step 1)
    (reason "one clock")
    (satisfies "OB-NONE"))

  (interrupt-controller
    (present true)
    (device "plic0")
    (sources 4)
    (priority-bits 3)
    (context "hart 0 in machine mode")
    (context "hart 0 in supervisor mode")
    (reason "one controller")
    (satisfies "OB-NONE"))

  (serial-console (device "uart0"))

  (boot
    (image-format elf64)
    (load-region "ram0")
    (entry image-entry)
    (register-state cold-reset-state)
    (argument-convention none)
    (firmware-services none)
    (abi freestanding)
    (hardware-description hardware-sexp-internal))

  (test-control
    (console-capture host-console)
    (completion idle-or-step-budget)
    (reset cold-reload)
    (input-injection recorded-backends)
    (execution-budget step-budget)
    (trace-selection absent)
    (snapshots absent))

  (decision (id "D-EXAMPLE") (authority laboratory) (statement "Nobody's board.") (source "BOARD-COMPOSE.1")))
