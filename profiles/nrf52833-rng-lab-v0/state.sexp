;; state.sexp — the state of `nrf52833-rng-lab-v0` (MCU-NRF52833.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-rng-lab-v0/state.sexp schema/state.sexp

(state (profile_id "nrf52833-rng-lab-v0")
  (note "The place in the sequence, the time until the next number, the last number, and four single bits.")
  (register_family (id "sequence") (count 1) (width_bits 64) (ids "the sequence") (authority architecture) (source "nRF52833 product specification v1.6 not in the product specification")
    (comment "Where the numbers of the model come from.")
    (reset (value "the seed") (authority architecture) (source "nRF52833 product specification v1.6 not in the product specification") (statement "The board gives it.")))
  (register_family (id "left") (count 1) (width_bits 8) (ids "microseconds until the next number") (authority architecture) (source "nRF52833 product specification v1.6 §6.19.4.1")
    (comment "At most 248, for the first one with the correction.")
    (reset (value "none") (authority architecture) (source "nRF52833 product specification v1.6 §6.19.4.1") (statement "The generator stands.")))
  (register_family (id "value") (count 1) (width_bits 8) (ids "VALUE") (authority architecture) (source "nRF52833 product specification v1.6 §6.19.3.8")
    (comment "The last number.")
    (reset (value "0x00") (authority architecture) (source "nRF52833 product specification v1.6 §6.19.3.8") (statement "The table has 0 as the value after a reset.")))
  (register_family (id "corrects") (count 1) (width_bits 1) (ids "CONFIG") (authority architecture) (source "nRF52833 product specification v1.6 §6.19.3.7")
    (comment "Whether a bias is corrected.")
    (reset (value "0") (authority architecture) (source "nRF52833 product specification v1.6 §6.19.3.7") (statement "The table has 0 as the value after a reset.")))
  (register_family (id "signals") (count 3) (width_bits 1) (ids "EVENTS_VALRDY, SHORTS, INTENSET") (authority architecture) (source "nRF52833 product specification v1.6 §6.19.3.3 to §6.19.3.5")
    (comment "The event, the shortcut and the interrupt.")
    (reset (value "0") (authority architecture) (source "nRF52833 product specification v1.6 §6.19.3.3 to §6.19.3.5") (statement "The tables have 0 as the value after a reset.")))
  (hidden_state_census
    (question "Does the generator keep anything that no register shows?")
    (answer "Yes, two things.")
    (candidates
      (checked (candidate "the time until the next number") (present true) (why "The chip does not tell it either.")))
    (candidates
      (checked (candidate "the place in the sequence") (present true) (why "It belongs to the model alone. The chip has noise instead.")))
    (candidates
      (checked (candidate "whether it runs") (present true) (why "No register shows it; a program sees it by the events.")))
    (consequence "A program sees the numbers and their events, and nothing of how they are made.")))
