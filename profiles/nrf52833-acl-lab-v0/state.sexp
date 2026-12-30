;; state.sexp — the state of `nrf52833-acl-lab-v0` (MCU-NRF52833.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-acl-lab-v0/state.sexp schema/state.sexp

(state (profile_id "nrf52833-acl-lab-v0")
  (note "The registers of the eight regions, and how long each one still waits.")
  (register_family (id "starts") (count 8) (width_bits 33) (ids "ADDR") (authority architecture) (source "nRF52833 product specification v1.6 §6.3.1.1")
    (comment "The address, and whether it has been written.")
    (reset (value "0x00000000, not written") (authority architecture) (source "nRF52833 product specification v1.6 §6.3.1.1") (statement "The table has 0.")))
  (register_family (id "sizes") (count 8) (width_bits 32) (ids "SIZE") (authority architecture) (source "nRF52833 product specification v1.6 §6.3.1.2")
    (comment "The number of bytes.")
    (reset (value "0x00000000") (authority architecture) (source "nRF52833 product specification v1.6 §6.3.1.2") (statement "The table has 0.")))
  (register_family (id "permissions") (count 8) (width_bits 2) (ids "PERM") (authority architecture) (source "nRF52833 product specification v1.6 §6.3.1.3")
    (comment "What is forbidden.")
    (reset (value "0x00000000") (authority architecture) (source "nRF52833 product specification v1.6 §6.3.1.3") (statement "The table has 0.")))
  (register_family (id "waits") (count 8) (width_bits 2) (ids "the cycles until a region counts") (authority architecture) (source "nRF52833 product specification v1.6 §6.3")
    (comment "No register shows them.")
    (reset (value "0") (authority architecture) (source "nRF52833 product specification v1.6 §6.3") (statement "No region has been written.")))
  (hidden_state_census
    (question "Do the lists keep anything that no register shows?")
    (answer "Yes, two things.")
    (candidates
      (checked (candidate "whether ADDR has been written") (present true) (why "It reads 0 before the first write, and after a write of 0.")))
    (candidates
      (checked (candidate "the two cycles until a region counts") (present true) (why "An access that comes earlier passes.")))
    (consequence "Two lists with the same registers can differ in what they allow: one of them has a region that begins with the first page, and the other one has none.")))
