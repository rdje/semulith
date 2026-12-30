;; expectations/toggle.expected.sexp — reads of `atmega328p-port-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. Port B after a reset. Nothing is connected but the lamp, which drives nothing. SBI and CBI take two cycles, and the store is in the second one.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-port-lab-v0/expectations/toggle.expected.sexp schema/expectations.sexp

(expectations
  (program "a lamp at pin 5, switched with SBI")
  (step (n 1) (insn "SBI DDRB, 5")
    (writes (write (reg "ddrx") (value "0x20")) (write (reg "portx") (value "0x00")))
    (derivation "One pin becomes an output, and it is low.")
    (source "§14.2.1; §8.5"))
  (step (n 2) (insn "SBI PINB, 5")
    (writes (write (reg "portx") (value "0x20")) (write (reg "pinx") (value "bit5=0")))
    (derivation "The one toggles the bit in PORTB. PINB is a cycle behind.")
    (source "§14.2.2; §14.2.4"))
  (step (n 3) (insn "NOP")
    (writes (write (reg "pinx") (value "bit5=1")))
    (derivation "Now it shows the lamp.")
    (source "§14.2.4"))
  (step (n 4) (insn "CBI PINB, 5")
    (writes (write (reg "portx") (value "0x20")))
    (derivation "A zero toggles nothing.")
    (source "§14.2.2"))
  (step (n 5) (insn "0x21 is written to PINB")
    (writes (write (reg "portx") (value "0x01")) (write (reg "ddrx") (value "0x20")))
    (derivation "Two bits toggle: that of the output, and that of an input, which gets a pull-up.")
    (source "§14.2.2"))
  (step (n 6) (insn "NOP")
    (writes (write (reg "pinx") (value "bit5=0; bit0=1")))
    (derivation "The lamp is off, and the pull-up holds the input high.")
    (source "§14.2.1")))
