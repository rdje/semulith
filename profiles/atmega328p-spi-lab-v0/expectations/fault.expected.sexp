;; expectations/fault.expected.sexp — reads of `atmega328p-spi-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. A master with its interrupt: 0xd0 in SPCR. SS is an input. `asks` is whether the port asks for its interrupt, and `mosi` is 2 while the pin is an input.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-spi-lab-v0/expectations/fault.expected.sexp schema/expectations.sexp

(expectations
  (program "two masters")
  (step (n 1) (insn "0xd0 is written to SPCR, 0x55 to SPDR, and SS goes low")
    (writes (write (reg "spcr") (value "0xc0")) (write (reg "asks") (value "0x1")) (write (reg "mosi") (value "0x2")))
    (derivation "MSTR goes to 0, and the pins become inputs.")
    (source "§19.3.2"))
  (step (n 2) (insn "the processor takes the interrupt")
    (writes (write (reg "asks") (value "0x0")) (write (reg "spsr") (value "0x00")))
    (derivation "SPIF is cleared.")
    (source "§19.5.2"))
  (step (n 3) (insn "SS goes high, and 0xd0 is written to SPCR")
    (writes (write (reg "spcr") (value "0xd0")) (write (reg "mosi") (value "0x0")))
    (derivation "It is a master again. With CPHA at 0 MOSI has the highest bit of 0x55.")
    (source "§19.3.2; Figure 19-3")))
