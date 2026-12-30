;; expectations/knob.expected.sexp — reads of `atmega328p-converter-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. AVCC has 5 V. ADC0 has 2 V, and ADC3 has 1.25 V. The clock of the converter is an eighth of that of the processor.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-converter-lab-v0/expectations/knob.expected.sexp schema/expectations.sexp

(expectations
  (program "a knob at a pin")
  (step (n 1) (insn "0x40 is written to ADMUX, and 0x83 to ADCSRA")
    (writes (write (reg "admux") (value "0x40")) (write (reg "adcsra") (value "0x83")))
    (derivation "AVCC is the reference, and ADC0 is chosen.")
    (source "Table 24-3; Table 24-4"))
  (step (n 2) (insn "0xc3 is written to ADCSRA")
    (writes (write (reg "adcsra") (value "0xc3")))
    (derivation "ADSC.")
    (source "§24.9.2"))
  (step (n 3) (insn "0x43 is written to ADMUX ten cycles later")
    (writes (write (reg "admux") (value "0x43")) (write (reg "adcsra") (value "0xc3")))
    (derivation "It counts for the next conversion.")
    (source "§24.5"))
  (step (n 4) (insn "ADIF becomes 1")
    (writes (write (reg "adcsra") (value "0x93")) (write (reg "adcl") (value "0x99")) (write (reg "adch") (value "0x01")))
    (derivation "2 V of 5 V are 409.6 steps, and 409 is 0x199.")
    (source "§24.7"))
  (step (n 5) (insn "0x63 is written to ADMUX, and 0xd3 to ADCSRA")
    (writes (write (reg "adcsra") (value "0xc3")) (write (reg "adcl") (value "0x40")) (write (reg "adch") (value "0x66")))
    (derivation "ADLAR shows at once: 0x199 is at the left now. ADIF is cleared.")
    (source "§24.9.1; §24.9.2"))
  (step (n 6) (insn "ADIF becomes 1")
    (writes (write (reg "adch") (value "0x40")) (write (reg "adcl") (value "0x00")))
    (derivation "1.25 V of 5 V are 256 steps. The upper eight bits are 0x40.")
    (source "§24.9.3")))
