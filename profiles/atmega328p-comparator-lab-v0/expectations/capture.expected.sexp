;; expectations/capture.expected.sexp — reads of `atmega328p-comparator-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. AIN0 has 2 V, and AIN1 has 3 V. `capture` is what timer 1 gets, and 2 if it gets nothing from here.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-comparator-lab-v0/expectations/capture.expected.sexp schema/expectations.sexp

(expectations
  (program "the time of a change")
  (step (n 1) (insn "two cycles pass")
    (writes (write (reg "acsr") (value "0x00")) (write (reg "capture") (value "0x2")))
    (derivation "AIN0 has the lower voltage.")
    (source "§23.1"))
  (step (n 2) (insn "0x04 is written to ACSR")
    (writes (write (reg "acsr") (value "0x04")) (write (reg "capture") (value "0x0")))
    (derivation "ACIC.")
    (source "§23.3.2"))
  (step (n 3) (insn "AIN0 rises to 4 V, and a cycle passes")
    (writes (write (reg "capture") (value "0x1")) (write (reg "acsr") (value "0x04")))
    (derivation "The timer has it before ACO does.")
    (source "§23.3.2"))
  (step (n 4) (insn "one more")
    (writes (write (reg "acsr") (value "0x34")))
    (derivation "With ACIS at 0 every change counts.")
    (source "Table 23-2"))
  (step (n 5) (insn "0x14 is written to ACSR")
    (writes (write (reg "acsr") (value "0x24")))
    (derivation "A one clears ACI.")
    (source "§23.3.2")))
