;; expectations/watchdog.expected.sexp — reads of `rp2350-resets-lab-v0`, derived from the data sheet by hand (MCU-RP2350.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. Each step stores one word, or is the watchdog.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-resets-lab-v0/expectations/watchdog.expected.sexp schema/expectations.sexp

(expectations
  (program "what the watchdog puts back")
  (step (n 1) (insn "0x00000000 is written to RESET")
    (writes (write (reg "reset") (value "0x00000000")) (write (reg "reset_done") (value "0x1fffffff")))
    (derivation "Every part is let go.")
    (source "Tables 535 and 537"))
  (step (n 2) (insn "0xffffffff is written to WDSEL")
    (writes (write (reg "wdsel") (value "0x1fffffff")) (write (reg "reset") (value "0x00000000")))
    (derivation "Bits 29 to 31 are reserved. The choice alone resets nothing.")
    (source "Table 536"))
  (step (n 3) (insn "0x00800040 is written to WDSEL")
    (writes (write (reg "wdsel") (value "0x00800040")) (write (reg "reset") (value "0x00000000")))
    (derivation "TIMER0 and IO_BANK0.")
    (source "Table 536"))
  (step (n 4) (insn "the watchdog fires")
    (writes (write (reg "reset") (value "0x00800040")) (write (reg "reset_done") (value "0x1f7fffbf")) (write (reg "wdsel") (value "0x00800040")))
    (derivation "The two parts are held, by the choice of the laboratory until a program lets them go, and WDSEL stays, by its choice too (REQ-D-RST2-WATCHDOG-HELD, REQ-D-RST2-WATCHDOG-SELECT).")
    (source "§7.5.2; Tables 535, 536 and 537"))
  (step (n 5) (insn "0x00800000 is written to RESET at + 0x3000")
    (writes (write (reg "reset") (value "0x00000040")) (write (reg "reset_done") (value "0x1fffffbf")))
    (derivation "TIMER0 is let go.")
    (source "§2.1.3; Table 535 and 537"))
  (step (n 6) (insn "the watchdog fires")
    (writes (write (reg "reset") (value "0x00800040")) (write (reg "reset_done") (value "0x1f7fffbf")))
    (derivation "The same two again. IO_BANK0 was still held.")
    (source "§7.5.2; Table 536")))
