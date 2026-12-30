;; expectations/errors.expected.sexp — reads of `atmega328p-usart-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. After a reset 0x26 is written to UCSR0C and 0x10 to UCSR0B. 0x41 has two ones, and 0x43 three.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-usart-lab-v0/expectations/errors.expected.sexp schema/expectations.sexp

(expectations
  (program "a noisy line with even parity")
  (step (n 1) (insn "0x41 arrives with the parity 0")
    (writes (write (reg "ucsr0a") (value "0xa0")) (write (reg "udr0") (value "0x41")))
    (derivation "Two ones are even.")
    (source "§20.4.1"))
  (step (n 2) (insn "0x41 arrives with the parity 1")
    (writes (write (reg "ucsr0a") (value "0xa4")) (write (reg "udr0") (value "0x41")))
    (derivation "Three are not: UPE0.")
    (source "§20.7.5"))
  (step (n 3) (insn "0x43 arrives with the parity 1 and a stop bit that is low")
    (writes (write (reg "ucsr0a") (value "0xb0")) (write (reg "udr0") (value "0x43")))
    (derivation "The parity is right. FE0 is set.")
    (source "§20.7.4"))
  (step (n 4) (insn "the line rests, and 0x43 arrives with the parity 0 and such a stop bit")
    (writes (write (reg "ucsr0a") (value "0xb4")) (write (reg "udr0") (value "0x43")))
    (derivation "Both errors.")
    (source "§20.7.4"))
  (step (n 5) (insn "the line rests, and 0x43 arrives as it should")
    (writes (write (reg "ucsr0a") (value "0xa0")) (write (reg "udr0") (value "0x43")))
    (derivation "The errors belong to a character and not to the port.")
    (source "§20.7.4")))
