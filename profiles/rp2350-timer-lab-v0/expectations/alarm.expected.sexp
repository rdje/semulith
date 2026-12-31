;; expectations/alarm.expected.sexp — reads of `rp2350-timer-lab-v0`, derived from the data sheet by hand (MCU-RP2350.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. `line0` to `line3` are the interrupt lines of the four alarms, each 0 or 1.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-timer-lab-v0/expectations/alarm.expected.sexp schema/expectations.sexp

(expectations
  (program "an alarm in three microseconds")
  (step (n 1) (insn "a power-up")
    (writes (write (reg "armed") (value "0x00000000")) (write (reg "intr") (value "0x00000000")) (write (reg "dbgpause") (value "0x00000006")) (write (reg "line0") (value "0")))
    (derivation "No alarm is armed, and both processors pause the timer in debug mode.")
    (source "Tables 1236, 1239 and 1243"))
  (step (n 2) (insn "0x4 is written to INTE, and 0x3 to ALARM2")
    (writes (write (reg "armed") (value "0x00000004")) (write (reg "alarm2") (value "0x00000003")) (write (reg "ints") (value "0x00000000")))
    (derivation "The write arms the alarm.")
    (source "§12.8.3; Table 1236"))
  (step (n 3) (insn "two ticks")
    (writes (write (reg "timerawl") (value "0x00000002")) (write (reg "armed") (value "0x00000004")) (write (reg "line2") (value "0")))
    (derivation "The time is 2.")
    (source "§12.8.3"))
  (step (n 4) (insn "a tick")
    (writes (write (reg "armed") (value "0x00000000")) (write (reg "intr") (value "0x00000004")) (write (reg "ints") (value "0x00000004")) (write (reg "line2") (value "1")) (write (reg "line0") (value "0")) (write (reg "line3") (value "0")))
    (derivation "The time is 3: the alarm fires, is no longer armed, and requests the line of its own.")
    (source "§12.8.3"))
  (step (n 5) (insn "a tick")
    (writes (write (reg "intr") (value "0x00000004")) (write (reg "line2") (value "1")))
    (derivation "The interrupt stays until a program clears it.")
    (source "§12.8.3"))
  (step (n 6) (insn "0x4 is written to INTR at + 0x3000")
    (writes (write (reg "intr") (value "0x00000000")) (write (reg "line2") (value "0")))
    (derivation "The program of the data sheet clears it so.")
    (source "§12.8.4.2")))
