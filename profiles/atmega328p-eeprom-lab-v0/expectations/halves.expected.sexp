;; expectations/halves.expected.sexp — reads of `atmega328p-eeprom-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. The byte at 0 is 0x0f. `asks` is whether the EEPROM asks for its interrupt.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-eeprom-lab-v0/expectations/halves.expected.sexp schema/expectations.sexp

(expectations
  (program "first erased, then written")
  (step (n 1) (insn "0x3c is written to EEDR and 0x18 to EECR")
    (writes (write (reg "eecr") (value "0x18")) (write (reg "asks") (value "0x1")))
    (derivation "Mode 1, and EERIE. Nothing is on its way, so it asks.")
    (source "§8.6.3"))
  (step (n 2) (insn "0x1c is written to EECR, and 0x1a two cycles later")
    (writes (write (reg "eecr") (value "0x1a")) (write (reg "asks") (value "0x0")) (write (reg "byte") (value "0x0f")))
    (derivation "It erases, and does not ask meanwhile.")
    (source "Table 8-1; §8.6.3"))
  (step (n 3) (insn "0x28 is written to EECR")
    (writes (write (reg "eecr") (value "0x1a")))
    (derivation "The mode stays while EEPE is 1.")
    (source "§8.6.3"))
  (step (n 4) (insn "the write ends")
    (writes (write (reg "eecr") (value "0x18")) (write (reg "asks") (value "0x1")) (write (reg "byte") (value "0xff")))
    (derivation "The byte is erased.")
    (source "Table 8-1; §28.8.2"))
  (step (n 5) (insn "0x2c is written to EECR, 0x2a two cycles later, and the write ends")
    (writes (write (reg "eecr") (value "0x28")) (write (reg "byte") (value "0x3c")))
    (derivation "Mode 2 writes it.")
    (source "Table 8-1")))
