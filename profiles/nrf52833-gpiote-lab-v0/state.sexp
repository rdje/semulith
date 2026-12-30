;; state.sexp — the state of `nrf52833-gpiote-lab-v0` (MCU-NRF52833.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-gpiote-lab-v0/state.sexp schema/state.sexp

(state (profile_id "nrf52833-gpiote-lab-v0")
  (note "The settings of eight channels, the level that each has given or seen, and the events.")
  (register_family (id "config") (count 8) (width_bits 32) (ids "CONFIG") (authority architecture) (source "nRF52833 product specification v1.6 §6.9.4.8")
    (comment "The mode, the pin, the polarity and the first level of each channel.")
    (reset (value "0x00000000") (authority architecture) (source "nRF52833 product specification v1.6 §6.9.4.8") (statement "The table has 0 as the value after a reset.")))
  (register_family (id "level") (count 8) (width_bits 1) (ids "the level of a pin in the task mode") (authority architecture) (source "nRF52833 product specification v1.6 §6.9.1")
    (comment "Tasks change it.")
    (reset (value "0") (authority architecture) (source "nRF52833 product specification v1.6 §6.9.1") (statement "No channel has a pin after a reset.")))
  (register_family (id "seen") (count 8) (width_bits 1) (ids "the level that a pin had") (authority architecture) (source "nRF52833 product specification v1.6 §6.9.4.8")
    (comment "An edge is a difference to it.")
    (reset (value "none") (authority architecture) (source "nRF52833 product specification v1.6 §6.9.4.8") (statement "No channel has seen a pin yet.")))
  (register_family (id "rank") (count 8) (width_bits 2) (ids "the task that counts in this cycle") (authority architecture) (source "nRF52833 product specification v1.6 §6.9.1, Table 44")
    (comment "A task that comes at the same time counts only if it is before this one in the table.")
    (reset (value "none") (authority architecture) (source "nRF52833 product specification v1.6 §6.9.1, Table 44") (statement "No task has come.")))
  (register_family (id "signals") (count 2) (width_bits 32) (ids "EVENTS and INTENSET") (authority architecture) (source "nRF52833 product specification v1.6 §6.9.4.4 to §6.9.4.7")
    (comment "The events, and which of them interrupt.")
    (reset (value "0x00000000") (authority architecture) (source "nRF52833 product specification v1.6 §6.9.4.4 to §6.9.4.7") (statement "The tables have 0 as the value after a reset.")))
  (hidden_state_census
    (question "Does the device keep anything that no register shows?")
    (answer "Yes: the level of each pin in the task mode, and the one that was last seen in the event mode.")
    (candidates
      (checked (candidate "the level that a task has given") (present true) (why "The register IN of the port of pins shows it if the input buffer is connected.")))
    (candidates
      (checked (candidate "the level that was last seen") (present true) (why "It is needed to notice an edge.")))
    (candidates
      (checked (candidate "the tasks of this cycle") (present true) (why "They are forgotten with the next one.")))
    (consequence "The register OUT of the port of pins does not show the level of a pin that a channel has.")))
