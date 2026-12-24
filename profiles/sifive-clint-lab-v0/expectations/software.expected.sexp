;; expectations/software.expected.sexp — reads of `sifive-clint-lab-v0`, derived from the manual before a model existed
;; (P5-BOARD.15, 2026-12-24). A step's insn is the stimulus and its writes are the reads that follow; mtip and msip-pending are the
;; levels that hart 0 sees in mip.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-clint-lab-v0/expectations/software.expected.sexp schema/expectations.sexp

(expectations
  (program "the software interrupt of one hart")
  (step (n 1) (insn "reset; read msip")
    (writes (write (reg "msip") (value "0x0")) (write (reg "msip-pending") (value "0")))
    (derivation "msip is cleared.")
    (source "§9.2"))
  (step (n 2) (insn "write 0xffffffff to msip")
    (writes (write (reg "msip") (value "0x1")) (write (reg "msip-pending") (value "1")))
    (derivation "The upper 31 bits are tied to 0, and bit 0 is the interrupt.")
    (source "§9.2"))
  (step (n 3) (insn "write 0xfffffffe to msip")
    (writes (write (reg "msip") (value "0x0")) (write (reg "msip-pending") (value "0")))
    (derivation "Bit 0 is clear, and the others are not kept.")
    (source "§9.2")))
