;; expectations/lost.expected.sexp — reads of `atmega328p-twi-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. TWAR is 0x30 and TWCR is 0x44. Another master makes its START in the same cycle as this chip, and its clock is as fast.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-twi-lab-v0/expectations/lost.expected.sexp schema/expectations.sexp

(expectations
  (program "two masters at once")
  (step (n 1) (insn "both make a START")
    (writes (write (reg "twsr") (value "0x08")))
    (derivation "Neither of them notices.")
    (source "§22.8"))
  (step (n 2) (insn "0x36 is written to TWDR and 0xc4 to TWCR, and the other one sends 0x34")
    (writes (write (reg "twsr") (value "0x38")) (write (reg "twdr") (value "0x34")))
    (derivation "Bit 1 was 0 on the bus. The address on it is that of a third chip.")
    (source "Table 22-2"))
  (step (n 3) (insn "0xe4 is written to TWCR, and the other one sends a STOP")
    (writes (write (reg "twcr") (value "0x64")) (write (reg "twsr") (value "0xf8")))
    (derivation "TWSTA waits for a free bus.")
    (source "Table 22-2"))
  (step (n 4) (insn "both make a START")
    (writes (write (reg "twsr") (value "0x08")))
    (derivation "Once more at the same time.")
    (source "§22.8"))
  (step (n 5) (insn "0x32 is written to TWDR and 0xc4 to TWCR, and the other one sends 0x30")
    (writes (write (reg "twsr") (value "0x68")) (write (reg "twdr") (value "0x30")))
    (derivation "Lost, and called by the one that won.")
    (source "Figure 22-21")))
