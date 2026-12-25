;; expectations/threshold.expected.sexp — reads of `riscv-plic-lab-v0`, derived from the specification before a model existed
;; (P7-COMPUTER.2, 2026-12-24). A step's insn is the stimulus and its writes are the reads that follow. `eip0` and `eip1` are the
;; notifications of contexts 0 and 1, `pending` is the first word of the pending bits and `claim0` what a claim returned.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/riscv-plic-lab-v0/expectations/threshold.expected.sexp schema/expectations.sexp

(expectations
  (program "a priority, a threshold and a claim that does not ask for it")
  (step (n 1) (insn "every register written first: priority 2 for sources 3 and 5, 1 for source 7, 0 for the others; 3, 5 and 7 enabled for context 0; threshold 0; then 2 to the threshold; the lines of sources 5 and 7 go on")
    (writes (write (reg "pending") (value "0xa0")) (write (reg "eip0") (value "0")))
    (derivation "Priorities 2 and 1 are not above 2.")
    (source "§7"))
  (step (n 2) (insn "1 is written to the threshold")
    (writes (write (reg "pending") (value "0xa0")) (write (reg "eip0") (value "1")))
    (derivation "Source 5 is above it.")
    (source "§7"))
  (step (n 3) (insn "2 is written to the threshold; a claim")
    (writes (write (reg "claim0") (value "0x5")) (write (reg "pending") (value "0x80")) (write (reg "eip0") (value "0")))
    (derivation "A claim does not look at the threshold.")
    (source "§8"))
  (step (n 4) (insn "a claim")
    (writes (write (reg "claim0") (value "0x7")) (write (reg "pending") (value "0x0")) (write (reg "eip0") (value "0")))
    (derivation "The next one, of priority 1.")
    (source "§8")))
