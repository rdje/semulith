;; expectations/outside.expected.sexp — reads of `atmega328p-port-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. Port D after a reset, with nothing connected.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-port-lab-v0/expectations/outside.expected.sexp schema/expectations.sexp

(expectations
  (program "pins that are driven from outside")
  (step (n 1) (insn "0xff is written to PORTD, and NOP")
    (writes (write (reg "pinx") (value "0xff")))
    (derivation "Eight pull-ups.")
    (source "§14.2.1"))
  (step (n 2) (insn "outside, all eight pins are driven to 0xa5, and NOP")
    (writes (write (reg "pinx") (value "0xa5")))
    (derivation "A pull-up gives way.")
    (source "§14.2.4, Figure 14-3"))
  (step (n 3) (insn "outside, only pins 7 to 4 are driven, to 0xa; 0x0f is written to DDRD, and NOP")
    (writes (write (reg "pinx") (value "0xaf")) (write (reg "portx") (value "0xff")))
    (derivation "Four pins are driven from outside, and four high by the chip.")
    (source "§14.2.1"))
  (step (n 4) (insn "0 is written to PORTD, and NOP")
    (writes (write (reg "pinx") (value "0xa0")))
    (derivation "The four outputs go low.")
    (source "§14.2.1")))
