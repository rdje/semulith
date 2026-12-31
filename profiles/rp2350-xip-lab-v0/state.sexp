;; state.sexp — the state of `rp2350-xip-lab-v0` (MCU-RP2350.2, 2026-12-31).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-xip-lab-v0/state.sexp schema/state.sexp

(state (profile_id "rp2350-xip-lab-v0")
  (note "The lines of the cache with their states and addresses, what an access and the stream still have to do, the counters, and the queue.")
  (register_family (id "controls") (count 1) (width_bits 12) (ids "CTRL") (authority architecture) (source "RP2350 data sheet d126e9e Table 440")
    (comment "Who uses the cache and the windows, and which memory may be written.")
    (reset (value "0x83") (authority architecture) (source "RP2350 data sheet d126e9e Table 440") (statement "As the table says (REQ-D-XIP2-RESET).")))
  (register_family (id "lines") (count 2048) (width_bits 15) (ids "the tag memory") (authority architecture) (source "RP2350 data sheet d126e9e §4.4.1.2; §4.4.1.1")
    (comment "For each line whether it is invalid, clean, dirty or pinned, and the upper bits of its address.")
    (reset (value "invalid") (authority architecture) (source "RP2350 data sheet d126e9e §4.4.1.2; §4.4.1.1") (statement "The choice of the laboratory for a power-up (REQ-D-XIP2-POWER-UP). A reset leaves them (REQ-D-XIP2-RESET-KEEPS).")))
  (register_family (id "data") (count 16384) (width_bits 8) (ids "the data memory") (authority architecture) (source "RP2350 data sheet d126e9e §4.4.1; §4.4.1.1")
    (comment "What the lines hold.")
    (reset (value "0") (authority architecture) (source "RP2350 data sheet d126e9e §4.4.1; §4.4.1.1") (statement "As for the lines.")))
  (register_family (id "chance") (count 1) (width_bits 32) (ids "none") (authority architecture) (source "RP2350 data sheet d126e9e §4.4.1.3")
    (comment "Which line gives way next.")
    (reset (value "0x9e3779b9") (authority architecture) (source "RP2350 data sheet d126e9e §4.4.1.3") (statement "The laboratory's choice (REQ-D-XIP2-EVICT-ORDER).")))
  (register_family (id "counters") (count 2) (width_bits 32) (ids "CTR_HIT and CTR_ACC") (authority architecture) (source "RP2350 data sheet d126e9e §4.4.4")
    (comment "Accesses that the cache has done, and all.")
    (reset (value "0") (authority architecture) (source "RP2350 data sheet d126e9e §4.4.4") (statement "As the tables say (REQ-D-XIP2-RESET).")))
  (register_family (id "stream") (count 1) (width_bits 86) (ids "STREAM_ADDR and STREAM_CTR") (authority architecture) (source "RP2350 data sheet d126e9e §4.4.3")
    (comment "Where the next word is, how many are to come, and the one that is under way.")
    (reset (value "0") (authority architecture) (source "RP2350 data sheet d126e9e §4.4.3") (statement "As the tables say (REQ-D-XIP2-RESET).")))
  (register_family (id "queue") (count 2) (width_bits 32) (ids "STREAM_FIFO") (authority architecture) (source "RP2350 data sheet d126e9e Table 441")
    (comment "Words of the stream.")
    (reset (value "empty") (authority architecture) (source "RP2350 data sheet d126e9e Table 441") (statement "As the table of STAT says (REQ-D-XIP2-RESET).")))
  (hidden_state_census
    (question "What must a model hold beside the registers to answer each access, and to say how long the bus waits?")
    (answer "What is in the cache, and what is still under way.")
    (candidates
      (checked (candidate "the cycles that the last access still takes") (present true) (why "Another one that needs a memory waits for it (REQ-D-XIP2-BUSY).")))
    (candidates
      (checked (candidate "the cycles until the stream may read again") (present true) (why "Nine follow an access of a memory (REQ-D-XIP2-STREAM-PAUSE).")))
    (candidates
      (checked (candidate "which side asks") (present true) (why "Four switches are there for each side (REQ-D-XIP2-ENABLE). Whoever composes the chip says it with each access.")))
    (candidates
      (checked (candidate "the contents of the memories") (present false) (why "They are behind the flash interface, and the model asks for each line.")))
    (consequence "The model's state is the cache, the stream, and two times that run out.")))
