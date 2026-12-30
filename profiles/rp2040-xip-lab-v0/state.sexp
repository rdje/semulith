;; state.sexp — the state of `rp2040-xip-lab-v0` (MCU-RP2040.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-xip-lab-v0/state.sexp schema/state.sexp

(state (profile_id "rp2040-xip-lab-v0")
  (note "The lines of the cache with their addresses, what a flush, an access and the stream still have to do, the counters, and the queue.")
  (register_family (id "controls") (count 1) (width_bits 3) (ids "CTRL") (authority architecture) (source "RP2040 data sheet 3184e62 Table 155")
    (comment "Whether the cache is enabled or powered down, and what a wrong write does.")
    (reset (value "3") (authority architecture) (source "RP2040 data sheet 3184e62 Table 155") (statement "As the table says (REQ-D-XIP-RESET).")))
  (register_family (id "tags") (count 2048) (width_bits 12) (ids "the tag memory") (authority architecture) (source "RP2040 data sheet 3184e62 §2.6.3.1; §2.6.3.2")
    (comment "For each line whether it is valid, and the upper bits of its address.")
    (reset (value "not valid") (authority architecture) (source "RP2040 data sheet 3184e62 §2.6.3.1; §2.6.3.2") (statement "A flush follows each reset (REQ-D-XIP-RESET).")))
  (register_family (id "data") (count 16384) (width_bits 8) (ids "the data memory") (authority architecture) (source "RP2040 data sheet 3184e62 §2.6.3.1; Table 156")
    (comment "The lines, or an ordinary memory.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 §2.6.3.1; Table 156") (statement "The choice of the laboratory for a power-up (REQ-D-XIP-POWER-UP). A reset leaves it (REQ-D-XIP-RESET-DATA).")))
  (register_family (id "last-used") (count 1024) (width_bits 1) (ids "none") (authority architecture) (source "RP2040 data sheet 3184e62 §2.6.3.1")
    (comment "Which line of a set was used last.")
    (reset (value "the second one") (authority architecture) (source "RP2040 data sheet 3184e62 §2.6.3.1") (statement "No line is valid then, so nothing depends on it.")))
  (register_family (id "counters") (count 2) (width_bits 32) (ids "CTR_HIT and CTR_ACC") (authority architecture) (source "RP2040 data sheet 3184e62 §2.6.3.5")
    (comment "Reads that the cache has answered, and all reads.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 §2.6.3.5") (statement "As the tables say (REQ-D-XIP-RESET).")))
  (register_family (id "stream") (count 1) (width_bits 86) (ids "STREAM_ADDR and STREAM_CTR") (authority architecture) (source "RP2040 data sheet 3184e62 §2.6.3.4")
    (comment "Where the next word is, how many are to come, and the one that is under way.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 §2.6.3.4") (statement "As the tables say (REQ-D-XIP-RESET).")))
  (register_family (id "queue") (count 2) (width_bits 32) (ids "STREAM_FIFO") (authority architecture) (source "RP2040 data sheet 3184e62 Table 157")
    (comment "Words of the stream.")
    (reset (value "empty") (authority architecture) (source "RP2040 data sheet 3184e62 Table 157") (statement "As the table of STAT says (REQ-D-XIP-RESET).")))
  (hidden_state_census
    (question "What must a model hold beside the registers to answer each access, and to say how long the bus waits?")
    (answer "What is in the cache, and what is still under way.")
    (candidates
      (checked (candidate "the cycles that a flush still takes") (present true) (why "FLUSH_READY and every read of the flash memory wait for it (REQ-D-XIP-FLUSH-WAIT).")))
    (candidates
      (checked (candidate "the cycles that the last access still takes") (present true) (why "Another one waits for it (REQ-D-XIP-BUSY).")))
    (candidates
      (checked (candidate "the cycles since a write to the memory of the cache") (present true) (why "A read that follows at once waits for one (REQ-D-XIP-SRAM-TIME).")))
    (candidates
      (checked (candidate "the cycles until the stream may read again") (present true) (why "Seven follow a read of the flash memory (REQ-D-XIP-STREAM-PAUSE).")))
    (candidates
      (checked (candidate "the contents of the flash memory") (present false) (why "They are behind the interface, and the model asks for each word.")))
    (consequence "The model's state is the cache, the stream, and four times that run out.")))
