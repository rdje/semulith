;; expectations/read.expected.sexp — reads of `atmega328p-twi-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. The same bus. The memory gives 0x5a and then 0xc3.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-twi-lab-v0/expectations/read.expected.sexp schema/expectations.sexp

(expectations
  (program "two bytes from a memory")
  (step (n 1) (insn "0xa4 is written to TWCR, and TWINT becomes 1")
    (writes (write (reg "twsr") (value "0x08")))
    (derivation "A START.")
    (source "Table 22-3"))
  (step (n 2) (insn "0xa1 is written to TWDR, 0x84 to TWCR, and TWINT becomes 1")
    (writes (write (reg "twsr") (value "0x40")))
    (derivation "Address 0x50 for reading, and a yes.")
    (source "Table 22-3"))
  (step (n 3) (insn "0xc4 is written to TWCR, and TWINT becomes 1")
    (writes (write (reg "twsr") (value "0x50")) (write (reg "twdr") (value "0x5a")))
    (derivation "TWEA: the chip said yes, so there is one more byte.")
    (source "Table 22-3"))
  (step (n 4) (insn "0x84 is written to TWCR, and TWINT becomes 1")
    (writes (write (reg "twsr") (value "0x58")) (write (reg "twdr") (value "0xc3")))
    (derivation "It said no. This was the last one.")
    (source "Table 22-3"))
  (step (n 5) (insn "0xa4 is written to TWCR, and TWINT becomes 1")
    (writes (write (reg "twsr") (value "0x10")))
    (derivation "A START without a STOP before it.")
    (source "Table 22-3"))
  (step (n 6) (insn "0xa3 is written to TWDR, 0x84 to TWCR, and TWINT becomes 1")
    (writes (write (reg "twsr") (value "0x48")))
    (derivation "Nobody has the address 0x51.")
    (source "Table 22-3")))
