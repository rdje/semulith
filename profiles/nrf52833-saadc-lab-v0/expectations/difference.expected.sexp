;; expectations/difference.expected.sexp — reads of `nrf52833-saadc-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. Channel 3 has AIN6 against AIN7, with a gain of 1 and the reference of 0.6 volts: the range is from -0.6 to 0.6 volts. A conversion takes 80 cycles.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-saadc-lab-v0/expectations/difference.expected.sexp schema/expectations.sexp

(expectations
  (program "a difference, and the way it stands in the memory")
  (step (n 1) (insn "7 is written to PSELP and 8 to PSELN of channel 3, 0x100500 to CONFIG, 0x20000000 to PTR, 2 to MAXCNT, 1 to ENABLE and 1 to TASKS_START; 1 volt is at AIN6 and 1.3 volts at AIN7; 1 is written to TASKS_SAMPLE; 80 cycles")
    (writes (write (reg "result0") (value "0xff00")))
    (derivation "-0.3 volts of 0.6 volts, times 512, is -256.")
    (source "§6.21.3"))
  (step (n 2) (insn "1.6 volts are at AIN6; 1 is written to TASKS_SAMPLE; 80 cycles")
    (writes (write (reg "result0") (value "0xff00")) (write (reg "result1") (value "256")) (write (reg "end") (value "0x00000001")) (write (reg "amount") (value "0x00000002")))
    (derivation "0.3 volts give 256.")
    (source "§6.21.3")))
