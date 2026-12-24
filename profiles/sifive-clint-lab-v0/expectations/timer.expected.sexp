;; expectations/timer.expected.sexp — reads of `sifive-clint-lab-v0`, derived from the manual before a model existed
;; (P5-BOARD.15, 2026-12-24). A step's insn is the stimulus and its writes are the reads that follow; mtip and msip-pending are the
;; levels that hart 0 sees in mip.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-clint-lab-v0/expectations/timer.expected.sexp schema/expectations.sexp

(expectations
  (program "the counter, the comparison and the wrap-around")
  (step (n 1) (insn "reset; read mtime")
    (writes (write (reg "mtime") (value "0x0")))
    (derivation "mtime is cleared.")
    (source "§9.3"))
  (step (n 2) (insn "read mtimecmp: nothing pinned")
    (writes)
    (derivation "A reset leaves it alone, and no power-on value is given.")
    (source "§9.3"))
  (step (n 3) (insn "write 5 to mtimecmp; four ticks pass; read mtime")
    (writes (write (reg "mtime") (value "0x4")) (write (reg "mtip") (value "0")))
    (derivation "Four ticks are counted, and 4 is less than 5.")
    (source "§9.3; RISC-V Machine-Level ISA 1.13 §2.1.2.1"))
  (step (n 4) (insn "one more tick")
    (writes (write (reg "mtime") (value "0x5")) (write (reg "mtip") (value "1")))
    (derivation "Equal is enough.")
    (source "§9.3"))
  (step (n 5) (insn "write 6 to mtimecmp")
    (writes (write (reg "mtip") (value "0")))
    (derivation "The interrupt lasts until mtimecmp is greater than mtime.")
    (source "RISC-V Machine-Level ISA 1.13 §2.1.2.1"))
  (step (n 6) (insn "write 0xffffffffffffffff to mtime")
    (writes (write (reg "mtime") (value "0xffffffffffffffff")) (write (reg "mtip") (value "1")))
    (derivation "mtime can be written, and the comparison is unsigned: as a signed number it would be -1, less than 6.")
    (source "§9.3; RISC-V Machine-Level ISA 1.13 §2.1.2.1"))
  (step (n 7) (insn "one tick")
    (writes (write (reg "mtime") (value "0x0")) (write (reg "mtip") (value "0")))
    (derivation "The count overflows and wraps around.")
    (source "RISC-V Machine-Level ISA 1.13 §2.1.2.1")))
