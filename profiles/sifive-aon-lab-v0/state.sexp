;; state.sexp — the state of `sifive-aon-lab-v0` (MCU-FE310.2, 2026-12-28).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-aon-lab-v0/state.sexp schema/state.sexp

(state (profile_id "sifive-aon-lab-v0")
  (note "Both counters with their settings, the backup registers, the two programs, where the power unit is in them, and the last two looks at a pin.")
  (register_family (id "slow_clock") (count 2) (width_bits 32) (ids "lfrosccfg, lfclkmux") (authority architecture) (source "FE310-G002 manual v1p7 Tables 14 and 15")
    (comment "The settings of the slow clock.")
    (reset (value "0x40100004 and 0") (authority architecture) (source "FE310-G002 manual v1p7 Tables 14 and 15") (statement "REQ-D-AON-RESET")))
  (register_family (id "watchdog") (count 3) (width_bits 32) (ids "wdogcfg, wdogcount, wdogcmp0") (authority architecture) (source "FE310-G002 manual v1p7 Tables 37 and 38; §14.1")
    (comment "The settings with the pending bit, the count and the compare value.")
    (reset (value "0") (authority architecture) (source "FE310-G002 manual v1p7 Tables 37 and 38; §14.1") (statement "The enables; the others have no value in the manual (REQ-D-AON-RESET-KEPT)")))
  (register_family (id "keys") (count 2) (width_bits 1) (ids "wdogkey, pmukey") (authority architecture) (source "FE310-G002 manual v1p7 §14.5; §15.3")
    (comment "Open for one write.")
    (reset (value "0") (authority architecture) (source "FE310-G002 manual v1p7 §14.5; §15.3") (statement "REQ-D-AON-RESET")))
  (register_family (id "rtc") (count 1) (width_bits 48) (ids "rtccounthi and rtccountlo") (authority architecture) (source "FE310-G002 manual v1p7 §16.1")
    (comment "The count.")
    (reset (value "none") (authority architecture) (source "FE310-G002 manual v1p7 §16.1") (statement "The manual gives none (REQ-D-AON-RESET-KEPT)")))
  (register_family (id "rtc_settings") (count 2) (width_bits 32) (ids "rtccfg, rtccmp0") (authority architecture) (source "FE310-G002 manual v1p7 Tables 49 and 50")
    (comment "The settings and the compare value. The pending bit is not kept: it is a comparison.")
    (reset (value "0") (authority architecture) (source "FE310-G002 manual v1p7 Tables 49 and 50") (statement "rtcenalways; the others have no value in the manual")))
  (register_family (id "backup") (count 16) (width_bits 32) (ids "backup_0 to backup_15") (authority architecture) (source "FE310-G002 manual v1p7 Table 36")
    (comment "Whatever a program puts there.")
    (reset (value "none") (authority architecture) (source "FE310-G002 manual v1p7 Table 36") (statement "The manual gives none (REQ-D-AON-RESET-KEPT)")))
  (register_family (id "programs") (count 16) (width_bits 10) (ids "pmuwakeupi0 to 7, pmusleepi0 to 7") (authority architecture) (source "FE310-G002 manual v1p7 Table 40")
    (comment "The instructions of the power unit.")
    (reset (value "Tables 41 and 42") (authority architecture) (source "FE310-G002 manual v1p7 Table 40") (statement "REQ-D-AON-PMU-DEFAULT")))
  (register_family (id "power_unit") (count 4) (width_bits 32) (ids "pmuie, the two causes, the outputs") (authority architecture) (source "FE310-G002 manual v1p7 §15.4; §15.7")
    (comment "What wakes, what woke, what reset, and the six outputs.")
    (reset (value "1, 0, the cause, all ones") (authority architecture) (source "FE310-G002 manual v1p7 §15.4; §15.7") (statement "REQ-D-AON-RESET, REQ-D-AON-CAUSE, REQ-D-AON-PMU-RESET")))
  (hidden_state_census
    (question "What must a model hold beside the registers?")
    (answer "Where the power unit is in its program, how long it still waits, a request to sleep, and the last two looks at the pin.")
    (candidates
      (checked (candidate "the place in the program and the cycles left") (present true) (why "A delay is up to 2^15 cycles, and the outputs change behind it.")))
    (candidates
      (checked (candidate "a request to sleep that waits") (present true) (why "A program can ask while the wakeup program still runs (REQ-D-AON-SLEEP-EARLY).")))
    (candidates
      (checked (candidate "the pin dwakeup_n at the last two edges") (present true) (why "Two edges are needed.")))
    (candidates
      (checked (candidate "the pending bit of the real-time counter") (present false) (why "It is the comparison itself (REQ-D-AON-RTC-COMPARE).")))
    (candidates
      (checked (candidate "the time since the last reset") (present false) (why "Nothing depends on it but the program, which has its own place.")))
    (consequence "The model holds these four beside the registers.")))
