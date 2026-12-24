;; expectations/halves.expected.sexp — reads of `sifive-clint-lab-v0`, derived from the manual before a model existed
;; (P5-BOARD.15, 2026-12-24). A step's insn is the stimulus and its writes are the reads that follow; mtip and msip-pending are the
;; levels that hart 0 sees in mip.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-clint-lab-v0/expectations/halves.expected.sexp schema/expectations.sexp

(expectations
  (program "a new compare value in three 32-bit writes, as the machine-level ISA shows it")
  (step (n 1) (insn "reset; write 0x20 to mtimecmp; 16 ticks pass")
    (writes (write (reg "mtime") (value "0x10")) (write (reg "mtip") (value "0")))
    (derivation "0x10 is less than 0x20.")
    (source "§9.3"))
  (step (n 2) (insn "write 0xffffffff to the low half of mtimecmp")
    (writes (write (reg "mtimecmp") (value "0xffffffff")) (write (reg "mtip") (value "0")))
    (derivation "One half changes: no smaller than the old value.")
    (source "RISC-V Machine-Level ISA 1.13 §2.1.2.1"))
  (step (n 3) (insn "write 1 to its high half")
    (writes (write (reg "mtimecmp") (value "0x1ffffffff")) (write (reg "mtip") (value "0")))
    (derivation "No smaller than the new value.")
    (source "RISC-V Machine-Level ISA 1.13 §2.1.2.1"))
  (step (n 4) (insn "write 8 to its low half")
    (writes (write (reg "mtimecmp") (value "0x100000008")) (write (reg "mtip") (value "0")))
    (derivation "The new value. A low half written first would have raised the interrupt, since 8 is less than 0x10.")
    (source "RISC-V Machine-Level ISA 1.13 §2.1.2.1")))
