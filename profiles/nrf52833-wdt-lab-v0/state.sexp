;; state.sexp — the state of `nrf52833-wdt-lab-v0` (MCU-NRF52833.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-wdt-lab-v0/state.sexp schema/state.sexp

(state (profile_id "nrf52833-wdt-lab-v0")
  (note "A counter, the requests that are missing, three settings, and the steps that are left once the counter has come to its end.")
  (register_family (id "counter") (count 1) (width_bits 32) (ids "the counter") (authority architecture) (source "nRF52833 product specification v1.6 §6.34")
    (comment "It goes down, and no register shows it.")
    (reset (value "0x00000000") (authority architecture) (source "nRF52833 product specification v1.6 §6.34") (statement "It is loaded at the start.")))
  (register_family (id "running") (count 1) (width_bits 1) (ids "RUNSTATUS") (authority architecture) (source "nRF52833 product specification v1.6 §6.34.4.5")
    (comment "Whether the watchdog runs.")
    (reset (value "0") (authority architecture) (source "nRF52833 product specification v1.6 §6.34.4.5") (statement "The table has 0 as the value after a reset.")))
  (register_family (id "missing") (count 1) (width_bits 8) (ids "REQSTATUS") (authority architecture) (source "nRF52833 product specification v1.6 §6.34.4.6")
    (comment "The requests that are missing.")
    (reset (value "0x01") (authority architecture) (source "nRF52833 product specification v1.6 §6.34.4.6") (statement "The table has 1 as the value after a reset.")))
  (register_family (id "settings") (count 3) (width_bits 32) (ids "CRV, RREN and CONFIG") (authority architecture) (source "nRF52833 product specification v1.6 §6.34.4.7 to §6.34.4.9")
    (comment "The beginning of the counter, the registers for requests, the pauses.")
    (reset (value "CRV 0xffffffff, the others 1") (authority architecture) (source "nRF52833 product specification v1.6 §6.34.4.7 to §6.34.4.9") (statement "The tables have these values.")))
  (register_family (id "end") (count 1) (width_bits 2) (ids "steps until the chip is reset") (authority architecture) (source "nRF52833 product specification v1.6 §6.34.3")
    (comment "Two after an event that may interrupt.")
    (reset (value "none") (authority architecture) (source "nRF52833 product specification v1.6 §6.34.3") (statement "The counter has not come to its end.")))
  (register_family (id "signals") (count 2) (width_bits 1) (ids "the event and its interrupt") (authority architecture) (source "nRF52833 product specification v1.6 §6.34.4.2 to §6.34.4.4")
    (comment "EVENTS_TIMEOUT and INTENSET.")
    (reset (value "0") (authority architecture) (source "nRF52833 product specification v1.6 §6.34.4.2 to §6.34.4.4") (statement "The tables have 0 as the value after a reset.")))
  (hidden_state_census
    (question "Does the watchdog keep anything that no register shows?")
    (answer "Yes, the counter itself.")
    (candidates
      (checked (candidate "the counter") (present true) (why "A program cannot read how much time is left.")))
    (candidates
      (checked (candidate "the steps between the event and the reset") (present true) (why "The register of the event tells only that they have begun.")))
    (candidates
      (checked (candidate "which requests have been made") (present false) (why "REQSTATUS shows them.")))
    (consequence "A program can see which requests are missing, but not how much time is left for them.")))
