;; state.sexp — the state of `nrf52833-mwu-lab-v0` (MCU-NRF52833.2, 2026-12-31).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-mwu-lab-v0/state.sexp schema/state.sexp

(state (profile_id "nrf52833-mwu-lab-v0")
  (note "The registers, and what has been seen in the last two cycles.")
  (register_family (id "events") (count 12) (width_bits 1) (ids "the events") (authority architecture) (source "nRF52833 product specification v1.6 §6.12.1.1 to §6.12.1.4")
    (comment "Whether an event has happened since a program cleared its register.")
    (reset (value "0") (authority architecture) (source "nRF52833 product specification v1.6 §6.12.1.1 to §6.12.1.4") (statement "The tables have 0.")))
  (register_family (id "enabled") (count 2) (width_bits 12) (ids "INTEN and NMIEN") (authority architecture) (source "nRF52833 product specification v1.6 §6.12.1.5; §6.12.1.8")
    (comment "The events that request the one and the other interrupt.")
    (reset (value "0") (authority architecture) (source "nRF52833 product specification v1.6 §6.12.1.5; §6.12.1.8") (statement "The tables have 0.")))
  (register_family (id "watched") (count 1) (width_bits 12) (ids "REGIONEN") (authority architecture) (source "nRF52833 product specification v1.6 §6.12.1.13")
    (comment "What is watched.")
    (reset (value "0") (authority architecture) (source "nRF52833 product specification v1.6 §6.12.1.13") (statement "The table has 0.")))
  (register_family (id "regions") (count 4) (width_bits 64) (ids "START and END") (authority architecture) (source "nRF52833 product specification v1.6 §6.12.1.16; §6.12.1.17")
    (comment "The ends of the four regions.")
    (reset (value "0") (authority architecture) (source "nRF52833 product specification v1.6 §6.12.1.16; §6.12.1.17") (statement "The tables have 0.")))
  (register_family (id "chosen") (count 2) (width_bits 32) (ids "SUBS") (authority architecture) (source "nRF52833 product specification v1.6 §6.12.1.20")
    (comment "The parts of the fixed regions that count.")
    (reset (value "0") (authority architecture) (source "nRF52833 product specification v1.6 §6.12.1.20") (statement "The table has 0.")))
  (register_family (id "sources") (count 4) (width_bits 32) (ids "SUBSTATWA and SUBSTATRA") (authority architecture) (source "nRF52833 product specification v1.6 §6.12.1.11; §6.12.1.12")
    (comment "The parts that have made an event.")
    (reset (value "0") (authority architecture) (source "nRF52833 product specification v1.6 §6.12.1.11; §6.12.1.12") (statement "The tables have 0.")))
  (register_family (id "coming") (count 2) (width_bits 140) (ids "what makes an event in the next two cycles") (authority architecture) (source "nRF52833 product specification v1.6 §6.12")
    (comment "No register shows it.")
    (reset (value "0") (authority architecture) (source "nRF52833 product specification v1.6 §6.12") (statement "No access has been seen.")))
  (hidden_state_census
    (question "Does the unit keep anything that no register shows?")
    (answer "Yes, one thing.")
    (candidates
      (checked (candidate "the accesses of the last two cycles") (present true) (why "Their events are still on the way.")))
    (candidates
      (checked (candidate "the address of an access") (present false) (why "Only its region is kept, and in a fixed one its part. A program finds the address by itself.")))
    (consequence "A program sees which region was touched, and in the space of the devices which 4 KiB. It does not see which address.")))
