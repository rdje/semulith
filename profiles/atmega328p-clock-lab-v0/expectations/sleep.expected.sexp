;; expectations/sleep.expected.sexp — reads of `atmega328p-clock-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. After a reset with a clock from outside: the low fuse byte 0xe0 and the extended one 0xfd. `asleep` is whether SLEEP puts the chip to sleep, `cycles` how many cycles of the source it needs to wake up, and `micros` how many microseconds at least.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-clock-lab-v0/expectations/sleep.expected.sexp schema/expectations.sexp

(expectations
  (program "to sleep and to wake")
  (step (n 1) (insn "0x04 is written to SMCR, and then SLEEP")
    (writes (write (reg "smcr") (value "0x04")) (write (reg "asleep") (value "0x0")))
    (derivation "SE is 0.")
    (source "§10.11.1"))
  (step (n 2) (insn "0x05 is written to SMCR, then SLEEP, and a pin wakes the chip")
    (writes (write (reg "smcr") (value "0x05")) (write (reg "asleep") (value "0x1")) (write (reg "cycles") (value "0x6")) (write (reg "micros") (value "0x0")))
    (derivation "Power-down, with a clock from outside.")
    (source "Table 9-16"))
  (step (n 3) (insn "0x60 is written to MCUCR, and then 0x40")
    (writes (write (reg "mcucr") (value "0x40")))
    (derivation "The key, and the bit.")
    (source "§10.11.2"))
  (step (n 4) (insn "SLEEP, and a pin wakes the chip")
    (writes (write (reg "asleep") (value "0x1")) (write (reg "cycles") (value "0x6")) (write (reg "micros") (value "0x3c")))
    (derivation "Without the watch over the supply it takes about 60 microseconds.")
    (source "§10.2"))
  (step (n 5) (insn "three cycles pass")
    (writes (write (reg "mcucr") (value "0x00")))
    (derivation "The bit has gone.")
    (source "§10.11.2"))
  (step (n 6) (insn "SLEEP, and a pin wakes the chip")
    (writes (write (reg "cycles") (value "0x6")) (write (reg "micros") (value "0x0")))
    (derivation "The supply was watched this time.")
    (source "§10.11.2")))
