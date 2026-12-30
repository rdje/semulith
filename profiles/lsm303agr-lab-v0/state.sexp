;; state.sexp — the state of `lsm303agr-lab-v0` (MCU-NRF52833.4, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/lsm303agr-lab-v0/state.sexp schema/state.sexp

(state (profile_id "lsm303agr-lab-v0")
  (note "The settings, the last set of each half, the buffer, what is new, the time until the next set, and the transfer on the two wires.")
  (register_family (id "settings") (count 34) (width_bits 8) (ids "what a program has written") (authority architecture) (source "LSM303AGR data sheet Rev 11 §7")
    (comment "The registers of the type R/W.")
    (reset (value "CTRL_REG1_A 0x07, CFG_REG_A_M 0x03, INT_CTRL_REG_M 0xe0, the others 0") (authority architecture) (source "LSM303AGR data sheet Rev 11 §7") (statement "Table 26 has the values.")))
  (register_family (id "sets") (count 38) (width_bits 48) (ids "the last set of each half, a value of it that waits, and 32 sets in the buffer") (authority architecture) (source "LSM303AGR data sheet Rev 11 §4.4; §8.14; §8.47")
    (comment "Three values of 16 bits each.")
    (reset (value "0, and the buffer is empty") (authority architecture) (source "LSM303AGR data sheet Rev 11 §4.4; §8.14; §8.47") (statement "Nothing was measured.")))
  (register_family (id "news") (count 8) (width_bits 8) (ids "what is new, what was lost, which bytes were read, and what the generators have found") (authority architecture) (source "LSM303AGR data sheet Rev 11 §8.13; §8.24; §8.43")
    (comment "Both halves have it.")
    (reset (value "0") (authority architecture) (source "LSM303AGR data sheet Rev 11 §8.13; §8.24; §8.43") (statement "Nothing was measured.")))
  (register_family (id "time") (count 2) (width_bits 64) (ids "how long until the next set of each half") (authority architecture) (source "LSM303AGR data sheet Rev 11 §4.1.1; §4.2.1")
    (comment "The model counts picoseconds.")
    (reset (value "none") (authority architecture) (source "LSM303AGR data sheet Rev 11 §4.1.1; §4.2.1") (statement "Both halves are off.")))
  (register_family (id "transfer") (count 1) (width_bits 32) (ids "where a transfer on the two wires is, and which register it is at") (authority architecture) (source "LSM303AGR data sheet Rev 11 §6.1.1")
    (comment "The bits of the byte that comes or goes, and the place.")
    (reset (value "at rest") (authority architecture) (source "LSM303AGR data sheet Rev 11 §6.1.1") (statement "No START condition has been seen.")))
  (hidden_state_census
    (question "Do the registers show everything that the sensor keeps?")
    (answer "No.")
    (candidates
      (checked (candidate "the time until the next set") (present true) (why "No register shows it.")))
    (candidates
      (checked (candidate "a value that waits") (present true) (why "With BDU it follows when both bytes of the one before are read.")))
    (candidates
      (checked (candidate "the direction before") (present true) (why "The recognition of movement compares with it.")))
    (candidates
      (checked (candidate "the transfer") (present true) (why "The wires show only the last level.")))
    (consequence "Two sensors with the same registers can give their next set at different times.")))
