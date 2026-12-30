;; expectations/radio.expected.sexp — reads of `nrf52833-clock-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. The crystal of the board needs 60 microseconds to power up. Times are in microseconds, 16 cycles each.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-clock-lab-v0/expectations/radio.expected.sexp schema/expectations.sexp

(expectations
  (program "the crystal for the radio")
  (step (n 1) (insn "a reset")
    (writes (write (reg "hfxodebounce") (value "0x00000010")) (write (reg "hfclkrun") (value "0x00000000")) (write (reg "hfclkstat") (value "0x00000000")) (write (reg "lfclkstat") (value "0x00000000")) (write (reg "lfclksrc") (value "0x00000000")) (write (reg "ctiv") (value "0x00000000")))
    (derivation "The values of the tables.")
    (source "§5.4.3.16 to §5.4.3.24"))
  (step (n 2) (insn "INTENSET 1 and the task HFCLKSTART; 315 microseconds")
    (writes (write (reg "hfclkrun") (value "0x00000001")) (write (reg "hfclkstat") (value "0x00000000")) (write (reg "hfclkstarted") (value "0x00000000")) (write (reg "line") (value "0")))
    (derivation "60 to power up, and 0x10 * 16 = 256 to settle: 316 in all.")
    (source "§5.4.1; §5.4.3.22"))
  (step (n 3) (insn "a microsecond")
    (writes (write (reg "hfclkstarted") (value "0x00000001")) (write (reg "hfclkstat") (value "0x00010001")) (write (reg "line") (value "1")))
    (derivation "The crystal gives the clock: bit 0 and bit 16.")
    (source "§5.4.1; §5.4.3.17"))
  (step (n 4) (insn "0 is written to EVENTS_HFCLKSTARTED; the task HFCLKSTOP")
    (writes (write (reg "hfclkstarted") (value "0x00000000")) (write (reg "hfclkstat") (value "0x00000000")) (write (reg "line") (value "0")))
    (derivation "The oscillator inside the chip gives it again.")
    (source "§5.4.1"))
  (step (n 5) (insn "0x40 is written to HFXODEBOUNCE; the task HFCLKSTART; 1083 microseconds")
    (writes (write (reg "hfclkstarted") (value "0x00000000")))
    (derivation "60 + 64 * 16 = 1084.")
    (source "§5.4.3.22"))
  (step (n 6) (insn "a microsecond")
    (writes (write (reg "hfclkstarted") (value "0x00000001")))
    (derivation "The time is over.")
    (source "§5.4.3.22")))
