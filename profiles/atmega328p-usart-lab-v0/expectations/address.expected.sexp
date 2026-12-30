;; expectations/address.expected.sexp — reads of `atmega328p-usart-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. After a reset 0x01 is written to UCSR0A and 0x14 to UCSR0B: nine bits, of which UCSR0C has two already.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-usart-lab-v0/expectations/address.expected.sexp schema/expectations.sexp

(expectations
  (program "one of several chips on a line")
  (step (n 1) (insn "0x10 arrives with the ninth bit 0")
    (writes (write (reg "ucsr0a") (value "0x21")))
    (derivation "Data for another chip.")
    (source "§20.9"))
  (step (n 2) (insn "0x02 arrives with the ninth bit 1")
    (writes (write (reg "ucsr0a") (value "0xa1")) (write (reg "ucsr0b") (value "0x16")) (write (reg "udr0") (value "0x02")))
    (derivation "An address. RXB80 is set.")
    (source "§20.9; §20.7.2"))
  (step (n 3) (insn "0x00 is written to UCSR0A, and 0x10 arrives with the ninth bit 0")
    (writes (write (reg "ucsr0a") (value "0xa0")) (write (reg "ucsr0b") (value "0x14")) (write (reg "udr0") (value "0x10")))
    (derivation "Now the data count.")
    (source "§20.9.1")))
