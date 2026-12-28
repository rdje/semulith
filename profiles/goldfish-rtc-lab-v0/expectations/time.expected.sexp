;; expectations/time.expected.sexp — reads of `goldfish-rtc-lab-v0`, derived from QEMU's code by hand (BOARD-COMPOSE.7,
;; 2026-12-28). A step's insn is the stimulus and its writes are the reads that follow. A read of time_low comes before one of time_high. The machine is switched on at 0x18847a2bffffff9c, 100 ns before its low half overflows.
;; `line` is the level of the interrupt line.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/goldfish-rtc-lab-v0/expectations/time.expected.sexp schema/expectations.sexp

(expectations
  (program "how the time is read and written")
  (step (n 1) (insn "time_high is read, then time_low")
    (writes (write (reg "time_high") (value "0x00000000")) (write (reg "time_low") (value "0xffffff9c")))
    (derivation "Nothing was kept before the first read of the low half. Our choice is 0 (REQ-D-RTC-READ-HIGH-FIRST).")
    (source "goldfish_rtc_read"))
  (step (n 2) (insn "100 ns; time_high is read")
    (writes (write (reg "time_high") (value "0x18847a2b")))
    (derivation "The low half has overflowed, and nobody has read it since: the kept half is the old one.")
    (source "goldfish_rtc_read"))
  (step (n 3) (insn "time_low is read, then time_high")
    (writes (write (reg "time_low") (value "0x00000000")) (write (reg "time_high") (value "0x18847a2c")))
    (derivation "0x18847a2bffffff9c + 0x64 = 0x18847a2c00000000.")
    (source "goldfish_rtc_read"))
  (step (n 4) (insn "0x12345678 is written to time_low")
    (writes (write (reg "time_low") (value "0x12345678")) (write (reg "time_high") (value "0x18847a2c")))
    (derivation "The other half stays.")
    (source "goldfish_rtc_write"))
  (step (n 5) (insn "0x00000001 is written to time_high; 5 ns")
    (writes (write (reg "time_low") (value "0x1234567d")) (write (reg "time_high") (value "0x00000001")))
    (derivation "The time goes on from what was written.")
    (source "goldfish_rtc_write"))
  (step (n 6) (insn "a reset; 3 ns")
    (writes (write (reg "time_high") (value "0x00000001")) (write (reg "time_low") (value "0x12345680")))
    (derivation "A reset touches neither the kept half nor the time.")
    (source "goldfish_rtc_reset")))
