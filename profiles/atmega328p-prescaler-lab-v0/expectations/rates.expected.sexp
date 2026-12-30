;; expectations/rates.expected.sexp — reads of `atmega328p-prescaler-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. After a reset. `timer0` and `timer1` are how often each timer counts in the step. Over a whole number of periods this does not depend on where the prescaler stands.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-prescaler-lab-v0/expectations/rates.expected.sexp schema/expectations.sexp

(expectations
  (program "the rates of the prescaler")
  (step (n 1) (insn "ten cycles, with 1 for timer 0 and 0 for timer 1")
    (writes (write (reg "timer0") (value "0xa")) (write (reg "timer1") (value "0x0")) (write (reg "gtccr") (value "0x00")))
    (derivation "Every cycle, and none.")
    (source "Table 15-9"))
  (step (n 2) (insn "640 cycles, with 2 and 3")
    (writes (write (reg "timer0") (value "0x50")) (write (reg "timer1") (value "0xa")))
    (derivation "640 are 80 times 8 and 10 times 64.")
    (source "§17.1"))
  (step (n 3) (insn "4096 cycles, with 4 and 5")
    (writes (write (reg "timer0") (value "0x10")) (write (reg "timer1") (value "0x4")))
    (derivation "4096 are 16 times 256 and 4 times 1024.")
    (source "§17.1")))
