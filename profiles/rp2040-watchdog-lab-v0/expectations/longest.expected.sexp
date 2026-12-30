;; expectations/longest.expected.sexp — reads of `rp2040-watchdog-lab-v0`, derived from the data sheet by hand (MCU-RP2040.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. `ticks` is the number of ticks until the chip is reset.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-watchdog-lab-v0/expectations/longest.expected.sexp schema/expectations.sexp

(expectations
  (program "the longest time")
  (step (n 1) (insn "0xffffff is written to LOAD, and ENABLE is set")
    (writes (write (reg "ticks") (value "8388608")))
    (derivation "Two are taken in each tick, and the odd one is left for the last. With a tick of a microsecond this is 8.39 seconds; the erratum says '~8.3 seconds'.")
    (source "erratum RP2040-E1; Table 547")))
