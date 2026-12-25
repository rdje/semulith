;; expectations/contexts.expected.sexp — reads of `riscv-plic-lab-v0`, derived from the specification before a model existed
;; (P7-COMPUTER.2, 2026-12-24). A step's insn is the stimulus and its writes are the reads that follow. `eip0` and `eip1` are the
;; notifications of contexts 0 and 1, `pending` is the first word of the pending bits and `claim0` what a claim returned.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/riscv-plic-lab-v0/expectations/contexts.expected.sexp schema/expectations.sexp

(expectations
  (program "one source and two contexts")
  (step (n 1) (insn "every register written first: priority 2 for sources 3 and 5, 1 for source 7, 0 for the others; 3, 5 and 7 enabled for context 0; threshold 0; source 5 enabled for context 1 too, with threshold 0; the line of source 5 goes on")
    (writes (write (reg "pending") (value "0x20")) (write (reg "eip0") (value "1")) (write (reg "eip1") (value "1")))
    (derivation "Every context for which it is enabled is notified.")
    (source "§1.3"))
  (step (n 2) (insn "context 1 claims")
    (writes (write (reg "claim1") (value "0x5")) (write (reg "pending") (value "0x0")) (write (reg "eip0") (value "0")) (write (reg "eip1") (value "0")))
    (derivation "The first claim takes it.")
    (source "§1.3; §8"))
  (step (n 3) (insn "context 0 claims")
    (writes (write (reg "claim0") (value "0x0")) (write (reg "pending") (value "0x0")))
    (derivation "Nothing is left.")
    (source "§1.3; §8"))
  (step (n 4) (insn "context 0 writes 5 to its claim/complete register")
    (writes (write (reg "pending") (value "0x20")) (write (reg "eip0") (value "1")) (write (reg "eip1") (value "1")))
    (derivation "The block does not check who claimed. Source 5 is enabled for context 0, so the completion counts, and the line is still on.")
    (source "§9")))
