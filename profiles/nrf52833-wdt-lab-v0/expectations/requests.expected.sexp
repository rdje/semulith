;; expectations/requests.expected.sexp — reads of `nrf52833-wdt-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. `reset` is 1 with the step of the slow clock that resets the chip.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-wdt-lab-v0/expectations/requests.expected.sexp schema/expectations.sexp

(expectations
  (program "two requests, and then silence")
  (step (n 1) (insn "a reset")
    (writes (write (reg "crv") (value "0xffffffff")) (write (reg "rren") (value "0x00000001")) (write (reg "config") (value "0x00000001")) (write (reg "reqstatus") (value "0x00000001")) (write (reg "runstatus") (value "0x00000000")))
    (derivation "The values of the tables.")
    (source "§6.34.4.5 to §6.34.4.9"))
  (step (n 2) (insn "CRV 4, RREN 0x81 and the task START; four steps")
    (writes (write (reg "runstatus") (value "0x00000001")) (write (reg "reqstatus") (value "0x00000081")) (write (reg "timeout") (value "0x00000000")))
    (derivation "Five steps are needed for the end.")
    (source "§6.34; §6.34.4.6"))
  (step (n 3) (insn "0x6e524635 is written to RR0")
    (writes (write (reg "reqstatus") (value "0x00000080")))
    (derivation "One request is missing.")
    (source "§6.34.4.6"))
  (step (n 4) (insn "0x6e524635 is written to RR7; four steps")
    (writes (write (reg "reqstatus") (value "0x00000081")) (write (reg "timeout") (value "0x00000000")) (write (reg "reset") (value "0")))
    (derivation "With the second one the counter has begun again.")
    (source "§6.34.1"))
  (step (n 5) (insn "0x7 is written to CRV; a step")
    (writes (write (reg "crv") (value "0x00000004")) (write (reg "timeout") (value "0x00000001")) (write (reg "reset") (value "1")))
    (derivation "The value is locked, and the time is over.")
    (source "§6.34.3")))
