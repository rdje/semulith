;; expectations/time.expected.sexp — reads of `rp2350-timer-lab-v0`, derived from the data sheet by hand (MCU-RP2350.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. 
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-timer-lab-v0/expectations/time.expected.sexp schema/expectations.sexp

(expectations
  (program "the time is set, and read while its lower half comes round")
  (step (n 1) (insn "0x1 is written to TIMEHW after 0xfffffffe to TIMELW")
    (writes (write (reg "timerawh") (value "0x00000001")) (write (reg "timerawl") (value "0xfffffffe")))
    (derivation "Both halves are set at once.")
    (source "§12.8.2; Tables 1228 and 1229"))
  (step (n 2) (insn "a tick")
    (writes (write (reg "timelr") (value "0xffffffff")))
    (derivation "The read keeps the upper half, which is 1.")
    (source "§12.8.2"))
  (step (n 3) (insn "another tick")
    (writes (write (reg "timerawh") (value "0x00000002")) (write (reg "timerawl") (value "0x00000000")) (write (reg "timehr") (value "0x00000001")))
    (derivation "The time is 0x2_00000000. TIMEHR still has the half that belongs to the read of TIMELR.")
    (source "§12.8.2; §12.8.4.1"))
  (step (n 4) (insn "nothing")
    (writes (write (reg "timehr") (value "0x00000002")))
    (derivation "The first read of TIMEHR has ended it.")
    (source "§12.8.4.1")))
