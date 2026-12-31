;; expectations/longest.expected.sexp — reads of `rp2350-watchdog-lab-v0`, derived from the data sheet by hand (MCU-RP2350.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. `ticks` is the number of ticks until a reset is asked for.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-watchdog-lab-v0/expectations/longest.expected.sexp schema/expectations.sexp

(expectations
  (program "the longest time")
  (step (n 1) (insn "0xffffff is written to LOAD, and ENABLE is set")
    (writes (write (reg "ticks") (value "16777215")))
    (derivation "One is taken in each tick. With a tick of a microsecond this is 16.78 seconds; the table says 'approximately 16 seconds'. On the RP2040 it is half of that.")
    (source "Table 1249")))
