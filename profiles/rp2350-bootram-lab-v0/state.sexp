;; state.sexp — the state of `rp2350-bootram-lab-v0` (MCU-RP2350.2, 2026-12-31).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-bootram-lab-v0/state.sexp schema/state.sexp

(state (profile_id "rp2350-bootram-lab-v0")
  (note "The memory, the bits that stay set, and which locks are free.")
  (register_family (id "memory") (count 256) (width_bits 32) (ids "the memory") (authority architecture) (source "RP2350 data sheet d126e9e §4.3")
    (comment "What was written.")
    (reset (value "0 when power is applied, and unchanged by a reset") (authority architecture) (source "RP2350 data sheet d126e9e §4.3") (statement "The source does not say (REQ-D-BOOTRAM-MEMORY-START).")))
  (register_family (id "once") (count 2) (width_bits 32) (ids "WRITE_ONCE0, WRITE_ONCE1") (authority architecture) (source "RP2350 data sheet d126e9e Table 436")
    (comment "The bits that were set since the last reset.")
    (reset (value "0") (authority architecture) (source "RP2350 data sheet d126e9e Table 436") (statement "As the table says (REQ-D-BOOTRAM-RESET).")))
  (register_family (id "free") (count 1) (width_bits 8) (ids "BOOTLOCK_STAT") (authority architecture) (source "RP2350 data sheet d126e9e Table 437")
    (comment "A bit for each lock that is free.")
    (reset (value "0xff") (authority architecture) (source "RP2350 data sheet d126e9e Table 437") (statement "All are (REQ-D-BOOTRAM-RESET).")))
  (hidden_state_census
    (question "What must a model hold beside the memory and the registers to give every read?")
    (answer "Nothing.")
    (candidates
      (checked (candidate "who has a lock") (present false) (why "Any processor can release it (REQ-D-BOOTRAM-LOCK-RELEASE), so nobody can tell.")))
    (consequence "The model's state is what the memory and the registers hold.")))
