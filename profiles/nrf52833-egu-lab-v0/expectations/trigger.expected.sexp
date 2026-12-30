;; expectations/trigger.expected.sexp — reads of `nrf52833-egu-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. `line` is the interrupt of the device, 0 or 1.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-egu-lab-v0/expectations/trigger.expected.sexp schema/expectations.sexp

(expectations
  (program "two events, one of them with an interrupt")
  (step (n 1) (insn "a reset")
    (writes (write (reg "triggered3") (value "0x00000000")) (write (reg "intenset") (value "0x00000000")) (write (reg "line") (value "0")))
    (derivation "No event is kept, and none is enabled.")
    (source "§6.7.1.2; §6.7.1.4"))
  (step (n 2) (insn "0x8 is written to INTENSET")
    (writes (write (reg "inten") (value "0x00000008")) (write (reg "intenclr") (value "0x00000008")) (write (reg "line") (value "0")))
    (derivation "Event 3 may interrupt. All three registers read the same.")
    (source "§6.1.4"))
  (step (n 3) (insn "0x1 is written to TASKS_TRIGGER at 0x010")
    (writes (write (reg "triggered4") (value "0x00000001")) (write (reg "triggered3") (value "0x00000000")) (write (reg "line") (value "0")))
    (derivation "The task 4 makes the event 4, which does not interrupt.")
    (source "§6.7"))
  (step (n 4) (insn "0x1 is written to TASKS_TRIGGER at 0x00c")
    (writes (write (reg "triggered3") (value "0x00000001")) (write (reg "triggered4") (value "0x00000001")) (write (reg "line") (value "1")))
    (derivation "Event 3 interrupts.")
    (source "§6.7; §6.1.8"))
  (step (n 5) (insn "0x0 is written to EVENTS_TRIGGERED at 0x10c")
    (writes (write (reg "triggered3") (value "0x00000000")) (write (reg "triggered4") (value "0x00000001")) (write (reg "line") (value "0")))
    (derivation "The register is clear again. Event 4 is still kept.")
    (source "§6.1.6"))
  (step (n 6) (insn "0x18 is written to INTENSET, and then 0x8 to INTENCLR")
    (writes (write (reg "intenset") (value "0x00000010")) (write (reg "line") (value "1")))
    (derivation "Now event 4 interrupts, which has happened before.")
    (source "§6.1.4; §6.1.8")))
