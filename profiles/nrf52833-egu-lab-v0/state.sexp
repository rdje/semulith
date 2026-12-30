;; state.sexp — the state of `nrf52833-egu-lab-v0` (MCU-NRF52833.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-egu-lab-v0/state.sexp schema/state.sexp

(state (profile_id "nrf52833-egu-lab-v0")
  (note "Sixteen events and the sixteen bits that let them interrupt.")
  (register_family (id "events") (count 16) (width_bits 1) (ids "EVENTS_TRIGGERED0 to EVENTS_TRIGGERED15") (authority architecture) (source "nRF52833 product specification v1.6 §6.7.1.2")
    (comment "Whether an event has happened since a program cleared its register.")
    (reset (value "0") (authority architecture) (source "nRF52833 product specification v1.6 §6.7.1.2") (statement "The table has 0 as the value after a reset.")))
  (register_family (id "enabled") (count 1) (width_bits 16) (ids "INTEN") (authority architecture) (source "nRF52833 product specification v1.6 §6.7.1.3")
    (comment "The events that interrupt.")
    (reset (value "0x0000") (authority architecture) (source "nRF52833 product specification v1.6 §6.7.1.3") (statement "The table has 0 as the value after a reset.")))
  (hidden_state_census
    (question "Does a generator keep anything that no register shows?")
    (answer "No. A task is over with the write that starts it.")
    (candidates
      (checked (candidate "a task that has not made its event yet") (present false) (why "The section names no time between the two.")))
    (candidates
      (checked (candidate "which program has asked") (present false) (why "The registers do not tell.")))
    (consequence "The state is what the registers show.")))
