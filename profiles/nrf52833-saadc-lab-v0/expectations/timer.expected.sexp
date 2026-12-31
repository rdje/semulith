;; expectations/timer.expected.sexp — reads of `nrf52833-saadc-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. CC is 160: a sample each 10 microseconds. The limits are 600 and 300, and a result has 10 bits. A conversion takes 80 cycles.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-saadc-lab-v0/expectations/timer.expected.sexp schema/expectations.sexp

(expectations
  (program "the timer takes the samples, and two limits")
  (step (n 1) (insn "1 is written to PSELP of channel 0, 0 to CONFIG, 0x0258012c to LIMIT, 0x10a0 to SAMPLERATE, 0x20000000 to PTR, 8 to MAXCNT, 1 to ENABLE and 1 to TASKS_START; 1.8 volts are at AIN0; 240 cycles")
    (writes (write (reg "done") (value "0x00000001")) (write (reg "limith0") (value "0x00000000")) (write (reg "limitl0") (value "0x00000000")))
    (derivation "512 is between the limits.")
    (source "§6.21.5; §6.21.7"))
  (step (n 2) (insn "0 is written to EVENTS_DONE; 2.4 volts are at AIN0; 159 cycles")
    (writes (write (reg "done") (value "0x00000000")))
    (derivation "The next one is not done yet.")
    (source "§6.21.5"))
  (step (n 3) (insn "a cycle")
    (writes (write (reg "done") (value "0x00000001")) (write (reg "limith0") (value "0x00000001")) (write (reg "limitl0") (value "0x00000000")))
    (derivation "682 is above the high limit.")
    (source "§6.21.7"))
  (step (n 4) (insn "0 is written to EVENTS_CH[0].LIMITH; 0.9 volts are at AIN0; 160 cycles")
    (writes (write (reg "limith0") (value "0x00000000")) (write (reg "limitl0") (value "0x00000001")))
    (derivation "256 is below the low limit.")
    (source "§6.21.7"))
  (step (n 5) (insn "0 is written to EVENTS_DONE; 1 is written to TASKS_STOP; 1,000 cycles")
    (writes (write (reg "stopped") (value "0x00000001")) (write (reg "done") (value "0x00000000")) (write (reg "end") (value "0x00000000")))
    (derivation "The timer stands.")
    (source "§6.21.5; §6.21.4")))
