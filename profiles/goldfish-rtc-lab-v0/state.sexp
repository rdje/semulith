;; state.sexp — the state of `goldfish-rtc-lab-v0` (BOARD-COMPOSE.7, 2026-12-28).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/goldfish-rtc-lab-v0/state.sexp schema/state.sexp

(state (profile_id "goldfish-rtc-lab-v0")
  (note "The time, the alarm and the request. All of it is in the three records below.")
  (register_family (id "time") (count 1) (width_bits 64) (ids "time") (authority execution-environment) (source "QEMU 9c88811b hw/rtc/goldfish_rtc.c goldfish_rtc_get_count")
    (comment "Nanoseconds since the beginning of 1970, if nobody has written it.")
    (reset (value "none") (authority execution-environment) (source "QEMU 9c88811b hw/rtc/goldfish_rtc.c goldfish_rtc_get_count") (statement "A reset leaves it (REQ-D-RTC-RESET-TIME).")))
  (register_family (id "alarm") (count 1) (width_bits 64) (ids "alarm") (authority execution-environment) (source "QEMU 9c88811b hw/rtc/goldfish_rtc.c goldfish_rtc_write")
    (comment "The time that the alarm was last set to, or is about to be.")
    (reset (value "0") (authority execution-environment) (source "QEMU 9c88811b hw/rtc/goldfish_rtc.c goldfish_rtc_write") (statement "goldfish_rtc_reset")))
  (register_family (id "flags") (count 3) (width_bits 1) (ids "alarm_running, irq_pending, irq_enabled") (authority execution-environment) (source "QEMU 9c88811b hw/rtc/goldfish_rtc.c goldfish_rtc_reset")
    (comment "Whether an alarm waits, whether a request is kept, and whether it raises the line.")
    (reset (value "0, 0, 0") (authority execution-environment) (source "QEMU 9c88811b hw/rtc/goldfish_rtc.c goldfish_rtc_reset") (statement "goldfish_rtc_reset")))
  (hidden_state_census
    (question "What must a model hold beside the time, the alarm time and the three flags?")
    (answer "Two things: the high half that a read of the low one keeps, and how long the alarm still has to wait.")
    (candidates
      (checked (candidate "the high half of the time at the last read of TIME_LOW") (present true) (why "TIME_HIGH gives it, however much later (REQ-D-RTC-READ-TIME).")))
    (candidates
      (checked (candidate "how long the alarm has to wait") (present true) (why "It is not the difference of the two times: a write of the time does not move the alarm (REQ-D-RTC-WRITE-TIME-ALARM).")))
    (candidates
      (checked (candidate "the level of the interrupt line") (present false) (why "It is a function of two flags (REQ-D-RTC-LINE).")))
    (consequence "The model holds both beside the registers.")))
