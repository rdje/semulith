;; expectations/resets.expected.sexp — reads of `nrf52833-power-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. What stands in the registers after one reset after the other.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-power-lab-v0/expectations/resets.expected.sexp schema/expectations.sexp

(expectations
  (program "why the chip was reset")
  (step (n 1) (insn "0xa5 is written to GPREGRET and 0x5a to GPREGRET2; a program resets the chip")
    (writes (write (reg "resetreas") (value "0x00000004")) (write (reg "gpregret") (value "0x000000a5")) (write (reg "gpregret2") (value "0x0000005a")))
    (derivation "Bit 2. The two bytes stay.")
    (source "§5.3.7.11; §5.3.6.8"))
  (step (n 2) (insn "a lockup")
    (writes (write (reg "resetreas") (value "0x0000000c")) (write (reg "gpregret") (value "0x000000a5")))
    (derivation "Bit 3 comes to bit 2.")
    (source "§5.3.7.11; §5.3.6.8"))
  (step (n 3) (insn "0x4 is written to RESETREAS")
    (writes (write (reg "resetreas") (value "0x00000008")))
    (derivation "A 1 clears its bit.")
    (source "§5.3.7.11"))
  (step (n 4) (insn "0x2 is written to POWERCLR of part 8, 0x10000 to POWERSET of part 0, and 1 to SYSTEMOFF; a pin wakes the chip up")
    (writes (write (reg "resetreas") (value "0x00010008")) (write (reg "power8") (value "0x0000fffd")) (write (reg "power0") (value "0x0001ffff")) (write (reg "gpregret") (value "0x000000a5")))
    (derivation "Bit 16. The registers of the memory stay.")
    (source "§5.3.7.11; §5.3.7.20 to §5.3.7.22; §5.3.6.8"))
  (step (n 5) (insn "the watchdog resets the chip")
    (writes (write (reg "resetreas") (value "0x0001000a")) (write (reg "power8") (value "0x0000ffff")) (write (reg "power0") (value "0x0000ffff")) (write (reg "gpregret") (value "0x00000000")) (write (reg "gpregret2") (value "0x00000000")))
    (derivation "Bit 1. The retained registers are cleared.")
    (source "§5.3.7.11; §5.3.6.8"))
  (step (n 6) (insn "the supply goes and comes again")
    (writes (write (reg "resetreas") (value "0x00000000")))
    (derivation "No bit stands for it.")
    (source "§5.3.7.11")))
