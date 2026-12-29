;; expectations/watchdog.expected.sexp — reads of `rp2040-resets-lab-v0`, derived from the data sheet by hand (MCU-RP2040.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. Each step stores one word, or is the watchdog.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-resets-lab-v0/expectations/watchdog.expected.sexp schema/expectations.sexp

(expectations
  (program "what the watchdog puts back")
  (step (n 1) (insn "0x00000000 is written to RESET")
    (writes (write (reg "reset") (value "0x00000000")) (write (reg "reset_done") (value "0x01ffffff")))
    (derivation "Every part is let go.")
    (source "Tables 202 and 204"))
  (step (n 2) (insn "0xffffffff is written to WDSEL")
    (writes (write (reg "wdsel") (value "0x01ffffff")) (write (reg "reset") (value "0x00000000")))
    (derivation "Bits 25 to 31 are reserved. The choice alone resets nothing.")
    (source "Table 203"))
  (step (n 3) (insn "0x00200020 is written to WDSEL")
    (writes (write (reg "wdsel") (value "0x00200020")) (write (reg "reset") (value "0x00000000")))
    (derivation "TIMER and IO_BANK0.")
    (source "Table 203"))
  (step (n 4) (insn "the watchdog fires")
    (writes (write (reg "reset") (value "0x00200020")) (write (reg "reset_done") (value "0x01dfffdf")) (write (reg "wdsel") (value "0x00200020")))
    (derivation "The two parts are held, by the choice of the laboratory until a program lets them go, and WDSEL stays, by its choice too (REQ-D-RST-WATCHDOG-HELD, REQ-D-RST-WATCHDOG-SELECT).")
    (source "§2.14.2; Tables 202, 203 and 204"))
  (step (n 5) (insn "0x00200000 is written to RESET at + 0x3000")
    (writes (write (reg "reset") (value "0x00000020")) (write (reg "reset_done") (value "0x01ffffdf")))
    (derivation "TIMER is let go.")
    (source "§2.1.2; Table 202 and 204"))
  (step (n 6) (insn "the watchdog fires")
    (writes (write (reg "reset") (value "0x00200020")) (write (reg "reset_done") (value "0x01dfffdf")))
    (derivation "The same two again. IO_BANK0 was still held.")
    (source "§2.14.2; Table 203")))
