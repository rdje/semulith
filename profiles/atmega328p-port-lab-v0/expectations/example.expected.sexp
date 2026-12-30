;; expectations/example.expected.sexp — reads of `atmega328p-port-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. Port B after a reset. Something outside holds pins 4 and 5 low, and nothing else is connected. Each step is one cycle.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-port-lab-v0/expectations/example.expected.sexp schema/expectations.sexp

(expectations
  (program "the data sheet's own example of §14.2.4")
  (step (n 1) (insn "0xc3 is written to PORTB")
    (writes (write (reg "portx") (value "0xc3")) (write (reg "ddrx") (value "0x00")))
    (derivation "The pins are still inputs, and four of them get a pull-up.")
    (source "§14.2.1"))
  (step (n 2) (insn "0x0f is written to DDRB")
    (writes (write (reg "ddrx") (value "0x0f")) (write (reg "pinx") (value "bit7=1; bit6=1; bit5=0; bit4=0; bit1=1; bit0=1")))
    (derivation "PINB still shows the pins as they were during the store: four with a pull-up, and two that are held low.")
    (source "§14.2.4, Figure 14-4"))
  (step (n 3) (insn "NOP")
    (writes (write (reg "pinx") (value "0xc3")))
    (derivation "Pins 0 and 1 are driven high and 2 and 3 low. Pins 6 and 7 have their pull-ups.")
    (source "§14.2.4")))
