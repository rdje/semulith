;; expectations/ctc.expected.sexp — reads of `atmega328p-timer0-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. After a reset, with 0x03 in OCR0A, 0xff in OCR0B, and 0x42 in TCCR0A: mode 2, and OC0A toggles.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-timer0-lab-v0/expectations/ctc.expected.sexp schema/expectations.sexp

(expectations
  (program "a square wave in mode 2")
  (step (n 1) (insn "three clocks")
    (writes (write (reg "tcnt0") (value "0x03")) (write (reg "tifr0") (value "0x00")) (write (reg "oc0a") (value "0x00")))
    (derivation "The counter has the value of OCR0A.")
    (source "§15.7.2"))
  (step (n 2) (insn "one clock")
    (writes (write (reg "tcnt0") (value "0x00")) (write (reg "tifr0") (value "0x02")) (write (reg "oc0a") (value "0x01")))
    (derivation "It is cleared, and the output toggles.")
    (source "§15.7.2; Figure 15-11"))
  (step (n 3) (insn "four clocks")
    (writes (write (reg "tcnt0") (value "0x00")) (write (reg "oc0a") (value "0x00")))
    (derivation "A round has OCR0A + 1 clocks, and the wave twice as many.")
    (source "§15.7.2"))
  (step (n 4) (insn "0x02 is written to TIFR0 and 0x80 to TCCR0B")
    (writes (write (reg "tifr0") (value "0x00")) (write (reg "tccr0b") (value "0x00")) (write (reg "tcnt0") (value "0x00")) (write (reg "oc0a") (value "0x01")))
    (derivation "A forced match only does something to the output.")
    (source "§15.5.1"))
  (step (n 5) (insn "0x0a is written to TCNT0, and 246 clocks come")
    (writes (write (reg "tcnt0") (value "0x00")) (write (reg "tifr0") (value "0x05")) (write (reg "oc0a") (value "0x01")))
    (derivation "Above OCR0A the counter goes on to 255, which is the value of OCR0B. From there to 0 it sets TOV0, and OCF0B with it.")
    (source "§15.7.2; §15.5; Table 15-8")))
