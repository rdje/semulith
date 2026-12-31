;; expectations/locks.expected.sexp — reads of `rp2350-bootram-lab-v0`, derived from the data sheet by hand (MCU-RP2350.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. `first` and `second` are what a read of the named lock gives, one after the other. The lock 1 is that of the flash memory, and with the lock 7 the ROM looks at the others (§5.4.4).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-bootram-lab-v0/expectations/locks.expected.sexp schema/expectations.sexp

(expectations
  (program "two programs that want the flash memory")
  (step (n 1) (insn "a power-up")
    (writes (write (reg "bootlock_stat") (value "0x000000ff")) (write (reg "write_once0") (value "0x00000000")) (write (reg "write_once1") (value "0x00000000")))
    (derivation "All locks are free.")
    (source "Tables 436 and 437"))
  (step (n 2) (insn "BOOTLOCK7 is read")
    (writes (write (reg "first") (value "0x00000080")) (write (reg "bootlock_stat") (value "0x0000007f")))
    (derivation "1 << 7. The lock is taken, so its bit is 0.")
    (source "§5.4.4; Tables 437 and 438"))
  (step (n 3) (insn "BOOTLOCK1 is read twice")
    (writes (write (reg "first") (value "0x00000002")) (write (reg "second") (value "0x00000000")) (write (reg "bootlock_stat") (value "0x0000007d")))
    (derivation "The first program gets it, and the second one does not.")
    (source "Table 438"))
  (step (n 4) (insn "0 is written to BOOTLOCK1")
    (writes (write (reg "bootlock_stat") (value "0x0000007f")))
    (derivation "Any write releases it.")
    (source "Table 438"))
  (step (n 5) (insn "BOOTLOCK1 is read")
    (writes (write (reg "first") (value "0x00000002")) (write (reg "bootlock_stat") (value "0x0000007d")))
    (derivation "The second program has it now.")
    (source "Table 438"))
  (step (n 6) (insn "0xff is written to BOOTLOCK_STAT")
    (writes (write (reg "bootlock_stat") (value "0x000000ff")))
    (derivation "All are free at once.")
    (source "Table 437")))
