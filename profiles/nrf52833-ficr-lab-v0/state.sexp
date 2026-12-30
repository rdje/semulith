;; state.sexp — the state of `nrf52833-ficr-lab-v0` (MCU-NRF52833.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-ficr-lab-v0/state.sexp schema/state.sexp

(state (profile_id "nrf52833-ficr-lab-v0")
  (note "What the maker has written. It never changes.")
  (register_family (id "made") (count 1) (width_bits 1024) (ids "what the maker has written") (authority architecture) (source "nRF52833 product specification v1.6 §4.4")
    (comment "The model keeps it by its meaning. No program can change it.")
    (reset (value "given") (authority architecture) (source "nRF52833 product specification v1.6 §4.4") (statement "The one who builds the chip gives it.")))
  (hidden_state_census
    (question "Do the registers keep anything that no load shows?")
    (answer "No.")
    (candidates
      (checked (candidate "a write") (present false) (why "It is ignored.")))
    (consequence "Two chips with the same words are the same for a program.")))
