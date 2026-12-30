;; state.sexp — the state of `nrf52833-ppi-lab-v0` (MCU-NRF52833.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-ppi-lab-v0/state.sexp schema/state.sexp

(state (profile_id "nrf52833-ppi-lab-v0")
  (note "The end points, the groups, the channels that are enabled, and the events that wait for the next period.")
  (register_family (id "ends") (count 40) (width_bits 32) (ids "EEP and TEP of the channels 0 to 19") (authority architecture) (source "nRF52833 product specification v1.6 §6.15.2.6; §6.15.2.7")
    (comment "The addresses of an event and of a task.")
    (reset (value "0x00000000") (authority architecture) (source "nRF52833 product specification v1.6 §6.15.2.6; §6.15.2.7") (statement "The tables have 0 as the value after a reset.")))
  (register_family (id "forks") (count 32) (width_bits 32) (ids "FORK.TEP of all channels") (authority architecture) (source "nRF52833 product specification v1.6 §6.15.2.9")
    (comment "The addresses of the second tasks.")
    (reset (value "0x00000000") (authority architecture) (source "nRF52833 product specification v1.6 §6.15.2.9") (statement "The table has 0 as the value after a reset.")))
  (register_family (id "groups") (count 6) (width_bits 32) (ids "CHG") (authority architecture) (source "nRF52833 product specification v1.6 §6.15.2.8")
    (comment "A bit for each channel of a group.")
    (reset (value "0x00000000") (authority architecture) (source "nRF52833 product specification v1.6 §6.15.2.8") (statement "The table has 0 as the value after a reset.")))
  (register_family (id "enabled") (count 1) (width_bits 32) (ids "CHEN") (authority architecture) (source "nRF52833 product specification v1.6 §6.15.2.3")
    (comment "A bit for each channel.")
    (reset (value "0x00000000") (authority architecture) (source "nRF52833 product specification v1.6 §6.15.2.3") (statement "The table has 0 as the value after a reset.")))
  (register_family (id "waiting") (count 1) (width_bits 32) (ids "the channels whose event has come") (authority architecture) (source "nRF52833 product specification v1.6 §6.15")
    (comment "For one period of the clock, until their tasks start. No register shows it.")
    (reset (value "0x00000000") (authority architecture) (source "nRF52833 product specification v1.6 §6.15") (statement "No event has come yet.")))
  (hidden_state_census
    (question "Does the interconnect keep anything that no register shows?")
    (answer "Yes, for one period of its clock: which events have come.")
    (candidates
      (checked (candidate "events on their way") (present true) (why "The task starts one period later.")))
    (candidates
      (checked (candidate "the channels that a group has enabled in this period") (present true) (why "A group that disables one of them at the same time has no effect on it.")))
    (consequence "Both are gone after one period of 16 MHz, which is four cycles of the processor.")))
