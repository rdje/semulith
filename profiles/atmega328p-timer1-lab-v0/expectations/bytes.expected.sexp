;; expectations/bytes.expected.sexp — reads of `atmega328p-timer1-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. After a reset. The timer has no clock.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-timer1-lab-v0/expectations/bytes.expected.sexp schema/expectations.sexp

(expectations
  (program "sixteen bits over a bus of eight")
  (step (n 1) (insn "0x12 is written to TCNT1H")
    (writes (write (reg "tcnt1") (value "0x0000")) (write (reg "temp") (value "0x12")))
    (derivation "It waits in the shared byte.")
    (source "§16.3"))
  (step (n 2) (insn "0x34 is written to TCNT1L")
    (writes (write (reg "tcnt1") (value "0x1234")))
    (derivation "Both bytes land at once.")
    (source "§16.3"))
  (step (n 3) (insn "0x56 is written to OCR1AL")
    (writes (write (reg "ocr1a") (value "0x1256")))
    (derivation "The shared byte still has 0x12.")
    (source "§16.3.1"))
  (step (n 4) (insn "0xab is written to OCR1BH, and TCNT1L is read")
    (writes (write (reg "data") (value "0x34")) (write (reg "temp") (value "0x12")) (write (reg "ocr1b") (value "0x0000")))
    (derivation "The read copies the upper byte of the counter over the 0xab.")
    (source "§16.3"))
  (step (n 5) (insn "0x01 is written to TCCR1A and 0x08 to TCCR1B, and then 0x07 to OCR1BH and 0x77 to OCR1BL")
    (writes (write (reg "ocr1b") (value "0x0077")))
    (derivation "In mode 5 a compare value has eight bits.")
    (source "§16.9.3; Table 16-4")))
