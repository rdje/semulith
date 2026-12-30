;; expectations/counter.expected.sexp — reads of `nrf52833-timer-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. 
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-timer-lab-v0/expectations/counter.expected.sexp schema/expectations.sexp

(expectations
  (program "a counter of eight bits")
  (step (n 1) (insn "MODE 1, BITMODE 1, CC2 0x100, CC3 0xff and the task START")
    (writes (write (reg "mode") (value "0x00000001")) (write (reg "bitmode") (value "0x00000001")) (write (reg "cc2") (value "0x00000100")))
    (derivation "CC2 keeps what was written, with a bit that the counter does not have.")
    (source "§6.28.5.12; §6.28.5.14"))
  (step (n 2) (insn "a hundred cycles, 254 tasks COUNT and the task CAPTURE 0")
    (writes (write (reg "cc0") (value "0x000000fe")) (write (reg "compare3") (value "0x00000000")))
    (derivation "The clock does nothing in this mode.")
    (source "§6.28"))
  (step (n 3) (insn "a task COUNT")
    (writes (write (reg "compare3") (value "0x00000001")) (write (reg "compare2") (value "0x00000000")))
    (derivation "The highest value.")
    (source "§6.28"))
  (step (n 4) (insn "a task COUNT and the task CAPTURE 0")
    (writes (write (reg "compare2") (value "0x00000001")) (write (reg "cc0") (value "0x00000000")))
    (derivation "The counter starts over from 0. Only the lowest eight bits of CC2 are compared, and they are 0.")
    (source "§6.28; §6.28.2")))
