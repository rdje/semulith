;; expectations/seven.expected.sexp — reads of `atmega328p-port-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. Port C after a reset, with nothing connected.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-port-lab-v0/expectations/seven.expected.sexp schema/expectations.sexp

(expectations
  (program "port C, which has seven pins")
  (step (n 1) (insn "0xff is written to DDRC")
    (writes (write (reg "ddrx") (value "0x7f")))
    (derivation "There is no pin 7.")
    (source "§14.4.6"))
  (step (n 2) (insn "0xff is written to PORTC, and NOP")
    (writes (write (reg "portx") (value "0x7f")) (write (reg "pinx") (value "0x7f")))
    (derivation "All seven are driven high.")
    (source "§14.4.5; §14.4.7"))
  (step (n 3) (insn "0xff is written to PINC")
    (writes (write (reg "portx") (value "0x00")))
    (derivation "All seven toggle.")
    (source "§14.2.2")))
