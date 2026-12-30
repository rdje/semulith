;; state.sexp — the state of `nrf52833-temp-lab-v0` (MCU-NRF52833.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-temp-lab-v0/state.sexp schema/state.sexp

(state (profile_id "nrf52833-temp-lab-v0")
  (note "The temperature of the chip, the time until the result, the last result, and seventeen registers for a correction.")
  (register_family (id "quarters") (count 1) (width_bits 32) (ids "how warm the chip is") (authority architecture) (source "nRF52833 product specification v1.6 not in the product specification")
    (comment "The world outside gives it.")
    (reset (value "any") (authority architecture) (source "nRF52833 product specification v1.6 not in the product specification") (statement "The board gives it.")))
  (register_family (id "left") (count 1) (width_bits 6) (ids "microseconds until the result") (authority architecture) (source "nRF52833 product specification v1.6 §6.26.2.1")
    (comment "At most 36.")
    (reset (value "none") (authority architecture) (source "nRF52833 product specification v1.6 §6.26.2.1") (statement "No measurement goes on.")))
  (register_family (id "result") (count 1) (width_bits 32) (ids "TEMP") (authority architecture) (source "nRF52833 product specification v1.6 §6.26.1.6")
    (comment "The last result.")
    (reset (value "0x00000000") (authority architecture) (source "nRF52833 product specification v1.6 §6.26.1.6") (statement "The table has 0 as the value after a reset.")))
  (register_family (id "curve") (count 17) (width_bits 14) (ids "A0 to A5, B0 to B5, T0 to T4") (authority architecture) (source "nRF52833 product specification v1.6 §6.26.1.7 to §6.26.1.23")
    (comment "The registers of the correction.")
    (reset (value "the values of CURVE-RESET") (authority architecture) (source "nRF52833 product specification v1.6 §6.26.1.7 to §6.26.1.23") (statement "The tables have them.")))
  (register_family (id "signals") (count 2) (width_bits 1) (ids "EVENTS_DATARDY and INTENSET") (authority architecture) (source "nRF52833 product specification v1.6 §6.26.1.3 to §6.26.1.5")
    (comment "The event and its interrupt.")
    (reset (value "0") (authority architecture) (source "nRF52833 product specification v1.6 §6.26.1.3 to §6.26.1.5") (statement "The tables have 0 as the value after a reset.")))
  (hidden_state_census
    (question "Does the sensor keep anything that no register shows?")
    (answer "Yes, two things.")
    (candidates
      (checked (candidate "the time until the result") (present true) (why "A program sees only its end.")))
    (candidates
      (checked (candidate "the temperature itself") (present true) (why "It is not a state of the sensor but of the world around it.")))
    (consequence "A program sees a temperature only by a measurement.")))
