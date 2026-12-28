;; expectations/moved.expected.sexp — reads of `goldfish-rtc-lab-v0`, derived from QEMU's code by hand (BOARD-COMPOSE.7,
;; 2026-12-28). A step's insn is the stimulus and its writes are the reads that follow. Interrupts are enabled in the first step. The machine is switched on at 1,000 ns.
;; `line` is the level of the interrupt line.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/goldfish-rtc-lab-v0/expectations/moved.expected.sexp schema/expectations.sexp

(expectations
  (program "an alarm and a time that is written, a stopped alarm, and a reset")
  (step (n 1) (insn "1 is written to irq_enabled, 2000 to alarm_low and 5000 to time_low")
    (writes (write (reg "alarm_status") (value "0x00000001")) (write (reg "line") (value "0")))
    (derivation "The alarm is due in 1000 ns, and the write of the time does not change that.")
    (source "goldfish_rtc_write; goldfish_rtc_set_alarm"))
  (step (n 2) (insn "999 ns")
    (writes (write (reg "time_low") (value "0x0000176f")) (write (reg "alarm_status") (value "0x00000001")) (write (reg "line") (value "0")))
    (derivation "The time says 5999.")
    (source "goldfish_rtc_set_alarm"))
  (step (n 3) (insn "1 ns")
    (writes (write (reg "time_low") (value "0x00001770")) (write (reg "alarm_status") (value "0x00000000")) (write (reg "line") (value "1")))
    (derivation "1000 ns after it was set.")
    (source "goldfish_rtc_interrupt"))
  (step (n 4) (insn "0 is written to clear_interrupt, 10000 to alarm_low and 0 to clear_alarm; 5000 ns")
    (writes (write (reg "time_low") (value "0x00002af8")) (write (reg "alarm_low") (value "0x00002710")) (write (reg "alarm_status") (value "0x00000000")) (write (reg "line") (value "0")))
    (derivation "The alarm was stopped before its time, and it keeps its number.")
    (source "goldfish_rtc_clear_alarm"))
  (step (n 5) (insn "20000 is written to alarm_low; a reset; 10000 ns")
    (writes (write (reg "time_low") (value "0x00005208")) (write (reg "alarm_low") (value "0x00000000")) (write (reg "irq_enabled") (value "0x00000000")) (write (reg "alarm_status") (value "0x00000000")) (write (reg "line") (value "0")))
    (derivation "The reset stopped the alarm. The time went on: 11000 + 10000.")
    (source "goldfish_rtc_reset")))
