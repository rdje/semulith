;; expectations/watchdog.expected.sexp — reads of `rp2350-psm-lab-v0`, derived from the data sheet by hand (MCU-RP2350.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. The file begins with all parts ready.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-psm-lab-v0/expectations/watchdog.expected.sexp schema/expectations.sexp

(expectations
  (program "what a program resets, and what the watchdog does")
  (step (n 1) (insn "0x1000000 is written to FRCE_OFF at + 0x2000")
    (writes (write (reg "frce_off") (value "0x01000000")) (write (reg "done") (value "0x00ffffff")))
    (derivation "The second processor is in reset, and nothing comes after it.")
    (source "Table 531; Table 533"))
  (step (n 2) (insn "0x1000000 is written to FRCE_ON")
    (writes (write (reg "frce_on") (value "0x01000000")) (write (reg "done") (value "0x00ffffff")))
    (derivation "The register does nothing.")
    (source "§7.4.2"))
  (step (n 3) (insn "0x1000000 is written to FRCE_OFF at + 0x3000, and 20 cycles")
    (writes (write (reg "done") (value "0x01ffffff")))
    (derivation "The processor starts again.")
    (source "Table 531"))
  (step (n 4) (insn "0x100000 is written to WDSEL, and the watchdog fires")
    (writes (write (reg "done") (value "0x000fffff")))
    (derivation "The cache of the flash memory is selected. SIO, the access control and the processors come after it.")
    (source "§7.4.1; Table 532"))
  (step (n 5) (insn "20 cycles")
    (writes (write (reg "done") (value "0x01ffffff")) (write (reg "wdsel") (value "0x00100000")))
    (derivation "The sequence has gone on from there. That WDSEL is as before is the choice of the laboratory (REQ-D-PSM-WATCHDOG-KEEPS).")
    (source "§7.4.1"))
  (step (n 6) (insn "0x1fffff3 is written to WDSEL, and the watchdog fires")
    (writes (write (reg "done") (value "0x00000000")))
    (derivation "As the library of the maker chooses. The bits of both oscillators are 0, but PROC_COLD is selected, and they come after it.")
    (source "§7.4.1; Table 490")))
