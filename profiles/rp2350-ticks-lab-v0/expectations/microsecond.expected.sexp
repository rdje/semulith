;; expectations/microsecond.expected.sexp — reads of `rp2350-ticks-lab-v0`, derived from the data sheet by hand (MCU-RP2350.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. Group 2, for timer 0. Each step stores words, or lets cycles of the reference clock pass. `ticks2` counts the ticks of the step.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-ticks-lab-v0/expectations/microsecond.expected.sexp schema/expectations.sexp

(expectations
  (program "a microsecond from a crystal of 12 MHz")
  (step (n 1) (insn "a power-up, and 1,000 cycles")
    (writes (write (reg "ctrl2") (value "0x00000000")) (write (reg "cycles2") (value "0x00000000")) (write (reg "count2") (value "0x00000000")) (write (reg "ticks2") (value "0")))
    (derivation "Nothing is started.")
    (source "Tables 618 to 635"))
  (step (n 2) (insn "12 is written to CYCLES, and 1 to CTRL")
    (writes (write (reg "ctrl2") (value "0x00000003")) (write (reg "cycles2") (value "0x0000000c")) (write (reg "count2") (value "0x0000000c")))
    (derivation "ENABLE and RUNNING are set. That a whole interval remains is the choice of the laboratory (REQ-D-TICKS-START).")
    (source "Tables 618 to 635"))
  (step (n 3) (insn "5 cycles")
    (writes (write (reg "ticks2") (value "0")) (write (reg "count2") (value "0x00000007")))
    (derivation "12 - 5.")
    (source "Tables 618 to 635"))
  (step (n 4) (insn "7 cycles")
    (writes (write (reg "ticks2") (value "1")) (write (reg "count2") (value "0x0000000c")))
    (derivation "The twelfth cycle brings the tick, and the next interval begins.")
    (source "§8.5.1; Tables 618 to 635"))
  (step (n 5) (insn "12,000 cycles")
    (writes (write (reg "ticks2") (value "1000")) (write (reg "count2") (value "0x0000000c")))
    (derivation "A thousand microseconds.")
    (source "§8.5.1"))
  (step (n 6) (insn "1 is written to CTRL at + 0x3000")
    (writes (write (reg "ctrl2") (value "0x00000000")) (write (reg "cycles2") (value "0x0000000c")) (write (reg "count2") (value "0x00000000")))
    (derivation "The bit is cleared, and the length stays. That COUNT reads 0 is the choice of the laboratory (REQ-D-TICKS-COUNT-STOPPED).")
    (source "§2.1.3; Tables 618 to 635")))
