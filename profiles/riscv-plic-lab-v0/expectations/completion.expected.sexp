;; expectations/completion.expected.sexp — reads of `riscv-plic-lab-v0`, derived from the specification before a model existed
;; (P7-COMPUTER.2, 2026-12-24). A step's insn is the stimulus and its writes are the reads that follow. `eip0` and `eip1` are the
;; notifications of contexts 0 and 1, `pending` is the first word of the pending bits and `claim0` what a claim returned.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/riscv-plic-lab-v0/expectations/completion.expected.sexp schema/expectations.sexp

(expectations
  (program "a completion for a source that is not enabled")
  (step (n 1) (insn "every register written first: priority 2 for sources 3 and 5, 1 for source 7, 0 for the others; 3, 5 and 7 enabled for context 0; threshold 0; the line of source 7 goes on; a claim")
    (writes (write (reg "claim0") (value "0x7")) (write (reg "pending") (value "0x0")) (write (reg "eip0") (value "0")))
    (derivation "The only one.")
    (source "§8"))
  (step (n 2) (insn "the enable bit of source 7 is cleared; 7 is written to the claim/complete register")
    (writes (write (reg "pending") (value "0x0")) (write (reg "eip0") (value "0")))
    (derivation "The number is not that of an enabled source, so the completion is ignored, and the gateway goes on waiting.")
    (source "§9"))
  (step (n 3) (insn "the enable bit of source 7 is set again")
    (writes (write (reg "pending") (value "0x0")) (write (reg "eip0") (value "0")))
    (derivation "The line is on, but there was no completion.")
    (source "§1.2; §9"))
  (step (n 4) (insn "7 is written to the claim/complete register")
    (writes (write (reg "pending") (value "0x80")) (write (reg "eip0") (value "1")))
    (derivation "Now it counts, and the line is still on.")
    (source "§1.2; §9")))
