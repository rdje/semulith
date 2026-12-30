;; expectations/unread.expected.sexp — reads of `atmega328p-usart-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. After a reset 0x10 is written to UCSR0B. The rate is that of the clock, 16 cycles for a bit. The frames have 8 bits and one stop bit.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-usart-lab-v0/expectations/unread.expected.sexp schema/expectations.sexp

(expectations
  (program "four characters that nobody reads")
  (step (n 1) (insn "0x53 arrives")
    (writes (write (reg "ucsr0a") (value "0xa0")))
    (derivation "RXC0 beside UDRE0.")
    (source "§20.7.3"))
  (step (n 2) (insn "0x50 and 0x49 arrive")
    (writes (write (reg "ucsr0a") (value "0xa0")))
    (derivation "Two are in the buffer, and the third one waits.")
    (source "§20.7.4"))
  (step (n 3) (insn "0x21 arrives")
    (writes (write (reg "ucsr0a") (value "0xa0")) (write (reg "udr0") (value "0x53")))
    (derivation "Its start bit was the end of 0x49. UDR0 gives the first one.")
    (source "§20.7.4"))
  (step (n 4) (insn "nothing happens")
    (writes (write (reg "ucsr0a") (value "0xa0")) (write (reg "udr0") (value "0x50")))
    (derivation "The second one.")
    (source "§20.11.1"))
  (step (n 5) (insn "nothing happens")
    (writes (write (reg "ucsr0a") (value "0xa8")) (write (reg "udr0") (value "0x21")))
    (derivation "Between 0x50 and this one a character was lost, and DOR0 says so.")
    (source "§20.7.4"))
  (step (n 6) (insn "nothing happens")
    (writes (write (reg "ucsr0a") (value "0x20")))
    (derivation "The buffer is empty.")
    (source "§20.7.3")))
