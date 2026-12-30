;; expectations/reboot.expected.sexp — reads of `rp2040-watchdog-lab-v0`, derived from the data sheet by hand (MCU-RP2040.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. `reset` is 1 if the watchdog has reset the chip in this step, and 0 otherwise. The tick has 12 cycles, as in the other file.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-watchdog-lab-v0/expectations/reboot.expected.sexp schema/expectations.sexp

(expectations
  (program "a program that does not come back within 100 microseconds")
  (step (n 1) (insn "0x5eed is written to SCRATCH0, 0x20c to TICK, 200 to LOAD, and 0x40000000 to CTRL at + 0x2000")
    (writes (write (reg "ctrl") (value "0x470000c8")) (write (reg "reason") (value "0x00000000")))
    (derivation "The counter has twice the number of ticks, because of the erratum. The bits that pause are set after a power-up.")
    (source "§4.7.5.1; Table 546; erratum RP2040-E1"))
  (step (n 2) (insn "99 ticks")
    (writes (write (reg "ctrl") (value "0x47000002")) (write (reg "reset") (value "0")))
    (derivation "Each has taken two.")
    (source "erratum RP2040-E1"))
  (step (n 3) (insn "200 is written to LOAD")
    (writes (write (reg "ctrl") (value "0x470000c8")))
    (derivation "The program has come back in time.")
    (source "§4.7.3"))
  (step (n 4) (insn "99 ticks")
    (writes (write (reg "ctrl") (value "0x47000002")) (write (reg "reset") (value "0")))
    (derivation "The counter has begun anew.")
    (source "§4.7.3"))
  (step (n 5) (insn "a tick")
    (writes (write (reg "reset") (value "1")) (write (reg "reason") (value "0x00000001")) (write (reg "scratch0") (value "0x00005eed")) (write (reg "ctrl") (value "0x07000000")) (write (reg "tick") (value "0x00000200")))
    (derivation "The counter is 0. The scratch register is as before. That CTRL and TICK are as after a power-up is the choice of the laboratory (REQ-D-WATCHDOG-AFTER).")
    (source "§4.7.1; §4.7.4; Table 548"))
  (step (n 6) (insn "0x80000000 is written to CTRL at + 0x2000")
    (writes (write (reg "reset") (value "1")) (write (reg "reason") (value "0x00000002")) (write (reg "ctrl") (value "0x07000000")) (write (reg "scratch0") (value "0x00005eed")))
    (derivation "A program asks for a reset, without ENABLE.")
    (source "§4.7.5.1; Tables 546 and 548")))
