;; state.sexp — the state of `nrf52833-rtc-lab-v0` (MCU-NRF52833.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-rtc-lab-v0/state.sexp schema/state.sexp

(state (profile_id "nrf52833-rtc-lab-v0")
  (note "A counter with the part of a period that has passed, the tasks that wait, the registers for compares, and the switches for the events.")
  (register_family (id "counter") (count 1) (width_bits 24) (ids "the counter") (authority architecture) (source "nRF52833 product specification v1.6 §6.20.3")
    (comment "COUNTER reads it.")
    (reset (value "0x00000000") (authority architecture) (source "nRF52833 product specification v1.6 §6.20.3") (statement "The table has 0 as the value after a reset.")))
  (register_family (id "running") (count 1) (width_bits 1) (ids "whether the counter runs") (authority architecture) (source "nRF52833 product specification v1.6 §6.20.8")
    (comment "START and STOP change it, and no register shows it.")
    (reset (value "0") (authority architecture) (source "nRF52833 product specification v1.6 §6.20.8") (statement "A counter has to be started.")))
  (register_family (id "phase") (count 1) (width_bits 12) (ids "steps until the counter goes on") (authority architecture) (source "nRF52833 product specification v1.6 §6.20.3")
    (comment "The section calls it an internal register.")
    (reset (value "0") (authority architecture) (source "nRF52833 product specification v1.6 §6.20.3") (statement "As the prescaler.")))
  (register_family (id "tasks") (count 4) (width_bits 2) (ids "tasks that wait for an edge") (authority architecture) (source "nRF52833 product specification v1.6 §6.20.8")
    (comment "A task needs a falling and a rising edge.")
    (reset (value "none") (authority architecture) (source "nRF52833 product specification v1.6 §6.20.8") (statement "No task has been started.")))
  (register_family (id "compares") (count 4) (width_bits 24) (ids "CC") (authority architecture) (source "nRF52833 product specification v1.6 §6.20.10.15")
    (comment "The values to wait for.")
    (reset (value "0x00000000") (authority architecture) (source "nRF52833 product specification v1.6 §6.20.10.15") (statement "The table has 0 as the value after a reset.")))
  (register_family (id "known") (count 4) (width_bits 24) (ids "the values that count in this step") (authority architecture) (source "nRF52833 product specification v1.6 §6.20.7")
    (comment "A new value counts later.")
    (reset (value "0x00000000") (authority architecture) (source "nRF52833 product specification v1.6 §6.20.7") (statement "As CC.")))
  (register_family (id "settings") (count 1) (width_bits 12) (ids "PRESCALER") (authority architecture) (source "nRF52833 product specification v1.6 §6.20.10.14")
    (comment "Steps of the clock for one of the counter, less one.")
    (reset (value "0x00000000") (authority architecture) (source "nRF52833 product specification v1.6 §6.20.10.14") (statement "The table has 0 as the value after a reset.")))
  (register_family (id "signals") (count 3) (width_bits 32) (ids "EVENTS, INTENSET and EVTEN") (authority architecture) (source "nRF52833 product specification v1.6 §6.20.10.5 to §6.20.10.12")
    (comment "The events, and where they go.")
    (reset (value "0x00000000") (authority architecture) (source "nRF52833 product specification v1.6 §6.20.10.5 to §6.20.10.12") (statement "The tables have 0 as the value after a reset.")))
  (hidden_state_census
    (question "Does a counter keep anything that no register shows?")
    (answer "Yes: whether it runs, the part of a period that has passed, and the tasks and the values that wait for the slow clock.")
    (candidates
      (checked (candidate "whether the counter runs") (present true) (why "No register says so.")))
    (candidates
      (checked (candidate "tasks that wait for an edge") (present true) (why "COUNTER shows the old value until then.")))
    (candidates
      (checked (candidate "values of CC that do not count yet") (present true) (why "The register reads the new value at once.")))
    (consequence "A program that has written CLEAR and reads COUNTER at once can still find the old value.")))
