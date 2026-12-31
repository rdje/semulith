;; expectations/several.expected.sexp — reads of `rp2350-ticks-lab-v0`, derived from the data sheet by hand (MCU-RP2350.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. Groups 2, 4 and 5: timer 0, the watchdog and the RISC-V timer.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-ticks-lab-v0/expectations/several.expected.sexp schema/expectations.sexp

(expectations
  (program "groups with different lengths")
  (step (n 1) (insn "the lengths 12, 120 and 1 are written, and the three groups are started")
    (writes (write (reg "count2") (value "0x0000000c")) (write (reg "count4") (value "0x00000078")) (write (reg "count5") (value "0x00000001")) (write (reg "ctrl0") (value "0x00000000")))
    (derivation "Each has its own length. Group 0 was not started.")
    (source "§8.5.1; Tables 618 to 635"))
  (step (n 2) (insn "240 cycles")
    (writes (write (reg "ticks2") (value "20")) (write (reg "ticks4") (value "2")) (write (reg "ticks5") (value "240")) (write (reg "ticks0") (value "0")))
    (derivation "240 / 12, 240 / 120 and 240 / 1.")
    (source "§8.5.1"))
  (step (n 3) (insn "7 cycles")
    (writes (write (reg "ticks2") (value "0")) (write (reg "ticks4") (value "0")) (write (reg "ticks5") (value "7")) (write (reg "count2") (value "0x00000005")) (write (reg "count4") (value "0x00000071")) (write (reg "count5") (value "0x00000001")))
    (derivation "12 - 7 and 120 - 7. With a length of 1 the next tick is always one cycle away.")
    (source "Tables 618 to 635"))
  (step (n 4) (insn "1 is written to CTRL of group 4 at + 0x1000, and 1,000 cycles pass")
    (writes (write (reg "ticks2") (value "83")) (write (reg "ticks4") (value "0")) (write (reg "ticks5") (value "1000")) (write (reg "count2") (value "0x00000001")) (write (reg "ctrl4") (value "0x00000000")))
    (derivation "The bit is toggled: the watchdog gets no ticks, and the others go on. After 1,247 cycles 103 intervals of 12 have passed, after 247 there were 20. 103 times 12 is 1,236, so 11 cycles of the next one are over.")
    (source "§2.1.3; §8.5.1; Tables 618 to 635")))
