;; state.sexp — the state of `nrf52833-timer-lab-v0` (MCU-NRF52833.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-timer-lab-v0/state.sexp schema/state.sexp

(state (profile_id "nrf52833-timer-lab-v0")
  (note "A counter with the part of a step that has passed, whether it runs, six registers, and the settings.")
  (register_family (id "counter") (count 1) (width_bits 32) (ids "the counter") (authority architecture) (source "nRF52833 product specification v1.6 §6.28")
    (comment "It can be read through a capture alone.")
    (reset (value "0x00000000") (authority architecture) (source "nRF52833 product specification v1.6 §6.28") (statement "The section names no value after a reset, and START goes on from where the counter is. The model begins with 0.")))
  (register_family (id "running") (count 1) (width_bits 1) (ids "whether the timer runs") (authority architecture) (source "nRF52833 product specification v1.6 §6.28")
    (comment "START and STOP change it, and no register shows it.")
    (reset (value "0") (authority architecture) (source "nRF52833 product specification v1.6 §6.28") (statement "A timer has to be started.")))
  (register_family (id "phase") (count 1) (width_bits 16) (ids "the cycles since the last step") (authority architecture) (source "nRF52833 product specification v1.6 §6.28")
    (comment "The prescaler counts them.")
    (reset (value "0") (authority architecture) (source "nRF52833 product specification v1.6 §6.28") (statement "As the counter.")))
  (register_family (id "compares") (count 6) (width_bits 32) (ids "CC0 to CC5") (authority architecture) (source "nRF52833 product specification v1.6 §6.28.5.14")
    (comment "Values to wait for, or values that were taken.")
    (reset (value "0x00000000") (authority architecture) (source "nRF52833 product specification v1.6 §6.28.5.14") (statement "The table has 0 as the value after a reset.")))
  (register_family (id "settings") (count 3) (width_bits 4) (ids "MODE, BITMODE, PRESCALER") (authority architecture) (source "nRF52833 product specification v1.6 §6.28.5.11 to §6.28.5.13")
    (comment "How the counter goes on.")
    (reset (value "0, 0 and 4") (authority architecture) (source "nRF52833 product specification v1.6 §6.28.5.11 to §6.28.5.13") (statement "The three tables.")))
  (register_family (id "signals") (count 3) (width_bits 32) (ids "EVENTS_COMPARE, SHORTS, INTENSET") (authority architecture) (source "nRF52833 product specification v1.6 §6.28.5.7 to §6.28.5.9")
    (comment "The events, the shortcuts and which events interrupt.")
    (reset (value "0x00000000") (authority architecture) (source "nRF52833 product specification v1.6 §6.28.5.7 to §6.28.5.9") (statement "The tables have 0 as the value after a reset.")))
  (hidden_state_census
    (question "Does a timer keep anything that no register shows?")
    (answer "Yes: the counter, whether it runs, and the part of a step that has passed.")
    (candidates
      (checked (candidate "the counter") (present true) (why "A capture copies it to a register, and no register is the counter itself.")))
    (candidates
      (checked (candidate "whether the timer runs") (present true) (why "No register says so.")))
    (candidates
      (checked (candidate "the cycles since the last step") (present true) (why "With a large prescaler a step takes many cycles.")))
    (consequence "A program that wants to know whether a timer runs has to take the counter twice.")))
