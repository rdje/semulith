;; expectations/single.expected.sexp — reads of `nrf52833-saadc-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. Times are in cycles of 16 MHz. A conversion takes 10 microseconds for listening, the value after a reset, and 2 more: 192 cycles. The voltage at AIN0 is 1.5 volts.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-saadc-lab-v0/expectations/single.expected.sexp schema/expectations.sexp

(expectations
  (program "one channel is converted")
  (step (n 1) (insn "a reset")
    (writes (write (reg "status") (value "0x00000000")) (write (reg "enable") (value "0x00000000")) (write (reg "pselp0") (value "0x00000000")) (write (reg "pseln7") (value "0x00000000")) (write (reg "config0") (value "0x00020000")) (write (reg "limit7") (value "0x7fff8000")) (write (reg "resolution") (value "0x00000001")) (write (reg "oversample") (value "0x00000000")) (write (reg "samplerate") (value "0x00000000")) (write (reg "ptr") (value "0x00000000")) (write (reg "maxcnt") (value "0x00000000")) (write (reg "amount") (value "0x00000000")))
    (derivation "The values of the tables.")
    (source "§6.21.9.16 to §6.21.9.27"))
  (step (n 2) (insn "1 is written to PSELP of channel 0, 0x20000000 to PTR, 1 to MAXCNT, 0x2 to INTENSET, 1 to ENABLE and 1 to TASKS_START")
    (writes (write (reg "started") (value "0x00000001")) (write (reg "status") (value "0x00000000")) (write (reg "line") (value "0")))
    (derivation "The buffer has been taken over, and nothing is converted yet.")
    (source "§6.21.4"))
  (step (n 3) (insn "1 is written to TASKS_SAMPLE; 191 cycles")
    (writes (write (reg "status") (value "0x00000001")) (write (reg "done") (value "0x00000000")) (write (reg "end") (value "0x00000000")))
    (derivation "The conversion goes on.")
    (source "§6.21.1.1; §6.21.10.1"))
  (step (n 4) (insn "a cycle")
    (writes (write (reg "status") (value "0x00000000")) (write (reg "done") (value "0x00000001")) (write (reg "resultdone") (value "0x00000001")) (write (reg "end") (value "0x00000001")) (write (reg "amount") (value "0x00000001")) (write (reg "line") (value "1")) (write (reg "result0") (value "426")))
    (derivation "1.5 volts of 3.6 volts, times 1024, is 426.67.")
    (source "§6.21.2; §6.21.3")))
