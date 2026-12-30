;; expectations/slave.expected.sexp — reads of `atmega328p-spi-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. A slave with CPOL and CPHA at 1: 0x4c in SPCR. A bit goes out when SCK falls, and one is taken when it rises. Each level of SCK stays for four cycles. `miso` is 2 while the pin is an input.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-spi-lab-v0/expectations/slave.expected.sexp schema/expectations.sexp

(expectations
  (program "chosen, and left too early")
  (step (n 1) (insn "0x4c is written to SPCR, 0x9a to SPDR, and SS is high")
    (writes (write (reg "miso") (value "0x2")))
    (derivation "It does not take part.")
    (source "§19.3.1"))
  (step (n 2) (insn "SS goes low, and 0xc3 comes on MOSI")
    (writes (write (reg "sent") (value "0x9a")) (write (reg "spsr") (value "0x80")))
    (derivation "The two bytes are exchanged.")
    (source "§19.2"))
  (step (n 3) (insn "SPDR is read, and 0x11 is written there")
    (writes (write (reg "value") (value "0xc3")) (write (reg "spsr") (value "0x00")))
    (derivation "The flag has been seen.")
    (source "§19.5.2"))
  (step (n 4) (insn "three bits come, and SS goes high")
    (writes (write (reg "miso") (value "0x2")) (write (reg "spsr") (value "0x00")))
    (derivation "They are dropped.")
    (source "§19.3.1"))
  (step (n 5) (insn "0x22 is written to SPDR, SS goes low, and 0x5a comes")
    (writes (write (reg "sent") (value "0x22")) (write (reg "spsr") (value "0x80")))
    (derivation "It counts from the beginning.")
    (source "§19.3.1"))
  (step (n 6) (insn "SPDR is read")
    (writes (write (reg "value") (value "0x5a")))
    (derivation "All eight bits are the new ones.")
    (source "§19.3.1")))
