;; expectations/average.expected.sexp — reads of `nrf52833-saadc-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. Channel 0 has BURST. OVERSAMPLE is 2, and a result has 8 bits. A conversion takes 80 cycles.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-saadc-lab-v0/expectations/average.expected.sexp schema/expectations.sexp

(expectations
  (program "the average of four conversions")
  (step (n 1) (insn "1 is written to PSELP of channel 0, 0x1000000 to CONFIG, 0 to RESOLUTION, 2 to OVERSAMPLE, 0x20000000 to PTR, 1 to MAXCNT, 1 to ENABLE and 1 to TASKS_START; 1.8 volts are at AIN0; 1 is written to TASKS_SAMPLE; 160 cycles")
    (writes (write (reg "done") (value "0x00000001")) (write (reg "resultdone") (value "0x00000000")) (write (reg "status") (value "0x00000001")))
    (derivation "Two conversions are done, and there is no result yet.")
    (source "§6.21.6; §6.21.9.20"))
  (step (n 2) (insn "0.9 volts are at AIN0; 160 cycles")
    (writes (write (reg "resultdone") (value "0x00000001")) (write (reg "end") (value "0x00000001")) (write (reg "amount") (value "0x00000001")) (write (reg "status") (value "0x00000000")) (write (reg "result0") (value "96")))
    (derivation "1.8 volts give 128, and 0.9 volts 64. The average of two of each is 96.")
    (source "§6.21.6; §6.21.9.20")))
