;; expectations/watchdog.expected.sexp — reads of `rp2040-psm-lab-v0`, derived from the data sheet by hand (MCU-RP2040.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. The file begins with all parts ready.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-psm-lab-v0/expectations/watchdog.expected.sexp schema/expectations.sexp

(expectations
  (program "what a program resets, and what the watchdog does")
  (step (n 1) (insn "0x10000 is written to FRCE_OFF at + 0x2000")
    (writes (write (reg "frce_off") (value "0x00010000")) (write (reg "done") (value "0x0000ffff")))
    (derivation "The second processor is in reset, and nothing comes after it.")
    (source "Table 198; Table 200"))
  (step (n 2) (insn "0x10000 is written to FRCE_OFF at + 0x3000, and 10 cycles")
    (writes (write (reg "done") (value "0x0001ffff")))
    (derivation "It starts again.")
    (source "Table 198"))
  (step (n 3) (insn "0x1fffc is written to WDSEL, and the watchdog fires")
    (writes (write (reg "done") (value "0x00000003")))
    (derivation "All but the two oscillators, as the library of the maker chooses.")
    (source "§2.13.4; Table 199"))
  (step (n 4) (insn "10 cycles")
    (writes (write (reg "done") (value "0x0001ffff")) (write (reg "wdsel") (value "0x0001fffc")))
    (derivation "The sequence has gone on from there. That WDSEL is as before is the choice of the laboratory (REQ-D-PSM-WATCHDOG-KEEPS).")
    (source "§2.13.4"))
  (step (n 5) (insn "0x1000 is written to WDSEL, and the watchdog fires")
    (writes (write (reg "done") (value "0x0000200f")))
    (derivation "The cache of the flash memory is selected, and the memories, the bus and the processors come after it.")
    (source "§2.13.4; §2.13.2")))
