;; expectations/channels.expected.sexp — reads of `nrf52833-saadc-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. The channels 1, 2 and 5 are there, as in Figure 138. Each has the range from 0 to VDD, 3 volts, and 12 bits. A conversion takes 3 and 2 microseconds: 80 cycles.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-saadc-lab-v0/expectations/channels.expected.sexp schema/expectations.sexp

(expectations
  (program "three channels in turn")
  (step (n 1) (insn "2, 3 and 6 are written to PSELP of the channels 1, 2 and 5, 0x1200 to CONFIG of each, 2 to RESOLUTION, 0x20000000 to PTR, 4 to MAXCNT, 1 to ENABLE and 1 to TASKS_START; 0.75, 1.5 and 2.25 volts are at AIN1, AIN2 and AIN5; 1 is written to TASKS_SAMPLE; 240 cycles")
    (writes (write (reg "done") (value "0x00000001")) (write (reg "end") (value "0x00000000")) (write (reg "status") (value "0x00000000")) (write (reg "result0") (value "1024")) (write (reg "result1") (value "2048")) (write (reg "result2") (value "3072")))
    (derivation "A quarter, the half and three quarters of 4096, from the lowest channel on.")
    (source "§6.21; §6.21.2; §6.21.4"))
  (step (n 2) (insn "0 is written to EVENTS_DONE; 3 volts are at AIN1; 1 is written to TASKS_SAMPLE; 80 cycles")
    (writes (write (reg "done") (value "0x00000001")) (write (reg "end") (value "0x00000001")) (write (reg "amount") (value "0x00000004")) (write (reg "result0") (value "1024")) (write (reg "result3") (value "4095")))
    (derivation "The first channel again. Its highest result is 4095, and the buffer is full.")
    (source "§6.21.4, Figure 138")))
