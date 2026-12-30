;; state.sexp — the state of `nrf52833-gpio-lab-v0` (MCU-NRF52833.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-gpio-lab-v0/state.sexp schema/state.sexp

(state (profile_id "nrf52833-gpio-lab-v0")
  (note "The registers, and for each pin what another device has decided.")
  (register_family (id "out") (count 1) (width_bits 32) (ids "OUT") (authority architecture) (source "nRF52833 product specification v1.6 §6.8.2.1")
    (comment "The level of each output.")
    (reset (value "0x00000000") (authority architecture) (source "nRF52833 product specification v1.6 §6.8.2.1") (statement "The table has 0 as the value after a reset.")))
  (register_family (id "dir") (count 1) (width_bits 32) (ids "DIR") (authority architecture) (source "nRF52833 product specification v1.6 §6.8.2.5")
    (comment "The outputs. PIN_CNF has the same bits.")
    (reset (value "0x00000000") (authority architecture) (source "nRF52833 product specification v1.6 §6.8.2.5") (statement "The table has 0 as the value after a reset.")))
  (register_family (id "pin_cnf") (count 32) (width_bits 32) (ids "PIN_CNF") (authority architecture) (source "nRF52833 product specification v1.6 §6.8.2.10")
    (comment "The settings of each pin.")
    (reset (value "0x00000002") (authority architecture) (source "nRF52833 product specification v1.6 §6.8.2.10") (statement "The table has 0x00000002 as the value after a reset.")))
  (register_family (id "latch") (count 1) (width_bits 32) (ids "LATCH") (authority architecture) (source "nRF52833 product specification v1.6 §6.8.2.8")
    (comment "A bit for each pin that has seen its level.")
    (reset (value "0x00000000") (authority architecture) (source "nRF52833 product specification v1.6 §6.8.2.8") (statement "The table has 0 as the value after a reset.")))
  (register_family (id "detectmode") (count 1) (width_bits 1) (ids "DETECTMODE") (authority architecture) (source "nRF52833 product specification v1.6 §6.8.2.9")
    (comment "Where DETECT comes from.")
    (reset (value "0") (authority architecture) (source "nRF52833 product specification v1.6 §6.8.2.9") (statement "The table has 0 as the value after a reset.")))
  (register_family (id "taken") (count 32) (width_bits 3) (ids "what other devices decide for a pin") (authority architecture) (source "nRF52833 product specification v1.6 §6.8.1")
    (comment "A direction, a level, and the use of its input.")
    (reset (value "none") (authority architecture) (source "nRF52833 product specification v1.6 §6.8.1") (statement "No device has a pin after a reset.")))
  (hidden_state_census
    (question "Does a port keep anything that no register shows?")
    (answer "Yes: which pins belong to another device. The registers of that device show it.")
    (candidates
      (checked (candidate "pins that are taken") (present true) (why "The port has no register for them. The device that takes a pin has one.")))
    (candidates
      (checked (candidate "the signal DETECT") (present false) (why "It follows from the pins, or from LATCH.")))
    (consequence "A pin that does not do what OUT says has been taken by another device.")))
