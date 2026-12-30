;; expectations/battery.expected.sexp — reads of `atmega328p-comparator-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. The reference of the chip is 1.1 V. AIN1 has a part of the voltage of a battery, and AIN0 has 0 V. `asks` is whether the comparator asks for its interrupt.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-comparator-lab-v0/expectations/battery.expected.sexp schema/expectations.sexp

(expectations
  (program "a battery that runs low")
  (step (n 1) (insn "0x4b is written to ACSR with 1.5 V at AIN1, and three cycles pass")
    (writes (write (reg "acsr") (value "0x4b")) (write (reg "asks") (value "0x0")))
    (derivation "ACBG, ACIE, and the change to 1 counts. The battery is good.")
    (source "§23.3.2; Table 23-2"))
  (step (n 2) (insn "AIN1 falls to 1.0 V, and a cycle passes")
    (writes (write (reg "acsr") (value "0x4b")))
    (derivation "The first stage has it.")
    (source "§23.3.2"))
  (step (n 3) (insn "one more")
    (writes (write (reg "acsr") (value "0x7b")) (write (reg "asks") (value "0x1")))
    (derivation "ACO and ACI.")
    (source "§23.3.2"))
  (step (n 4) (insn "the processor takes the interrupt")
    (writes (write (reg "acsr") (value "0x6b")) (write (reg "asks") (value "0x0")))
    (derivation "ACI is cleared.")
    (source "§23.3.2"))
  (step (n 5) (insn "AIN1 comes back to 1.5 V, and two cycles pass")
    (writes (write (reg "acsr") (value "0x4b")))
    (derivation "A change to 0 does not count.")
    (source "Table 23-2")))
