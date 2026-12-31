;; expectations/longest.expected.sexp — reads of `rp2350-ticks-lab-v0`, derived from the data sheet by hand (MCU-RP2350.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. Group 1, for processor 1.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-ticks-lab-v0/expectations/longest.expected.sexp schema/expectations.sexp

(expectations
  (program "the longest interval")
  (step (n 1) (insn "0xffffffff is written to CYCLES, and 1 to CTRL")
    (writes (write (reg "cycles1") (value "0x000001ff")) (write (reg "count1") (value "0x000001ff")) (write (reg "ctrl1") (value "0x00000003")))
    (derivation "CYCLES has 9 bits.")
    (source "Tables 618 to 635"))
  (step (n 2) (insn "510 cycles")
    (writes (write (reg "ticks1") (value "0")) (write (reg "count1") (value "0x00000001")))
    (derivation "511 - 510.")
    (source "Tables 618 to 635"))
  (step (n 3) (insn "one cycle")
    (writes (write (reg "ticks1") (value "1")) (write (reg "count1") (value "0x000001ff")))
    (derivation "The tick, and a new interval.")
    (source "Tables 618 to 635")))
