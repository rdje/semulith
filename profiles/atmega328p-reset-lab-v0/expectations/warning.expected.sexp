;; expectations/warning.expected.sexp — reads of `atmega328p-reset-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. A shipped chip at 5 V. `asks` is whether the watchdog asks for its interrupt.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-reset-lab-v0/expectations/warning.expected.sexp schema/expectations.sexp

(expectations
  (program "first an interrupt, then a reset")
  (step (n 1) (insn "0x48 is written to WDTCSR, and 2048 cycles of the oscillator pass")
    (writes (write (reg "wdtcsr") (value "0xc8")) (write (reg "asks") (value "0x1")) (write (reg "resets") (value "0x0")))
    (derivation "WDIF.")
    (source "§11.9.2"))
  (step (n 2) (insn "the processor takes the interrupt")
    (writes (write (reg "wdtcsr") (value "0x08")) (write (reg "asks") (value "0x0")))
    (derivation "WDIE and WDIF are cleared.")
    (source "§11.9.2"))
  (step (n 3) (insn "2048 cycles of the oscillator pass")
    (writes (write (reg "resets") (value "0x1")) (write (reg "mcusr") (value "0x09")))
    (derivation "The watchdog is in the mode for a reset. PORF is there since the beginning.")
    (source "Table 11-1")))
