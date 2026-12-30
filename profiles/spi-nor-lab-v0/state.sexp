;; state.sexp — the state of `spi-nor-lab-v0` (MCU-FE310.3, 2026-12-29).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/spi-nor-lab-v0/state.sexp schema/state.sexp

(state (profile_id "spi-nor-lab-v0")
  (note "The bytes, whether writing is enabled, and the time until a write or a reset is over.")
  (register_family (id "memory") (count 4194304) (width_bits 8) (ids "bytes") (authority architecture) (source "W25Q128JV data sheet, revision F §1")
    (comment "4 MiB, the size of the memory on the HiFive1 Rev B (REQ-D-NOR-SIZE).")
    (reset (value "none") (authority architecture) (source "W25Q128JV data sheet, revision F §1") (statement "A reset leaves them (REQ-D-NOR-KEPT)")))
  (register_family (id "latch") (count 1) (width_bits 1) (ids "WEL") (authority architecture) (source "W25Q128JV data sheet, revision F §7.1.2")
    (comment "Bit 1 of the status.")
    (reset (value "0") (authority architecture) (source "W25Q128JV data sheet, revision F §7.1.2") (statement "Writing is disabled when power is applied and after a reset (REQ-D-NOR-RESET)")))
  (hidden_state_census
    (question "What must a model hold beside the bytes and the latch?")
    (answer "One time, and the command that is under way.")
    (candidates
      (checked (candidate "the time until a write or a reset is over") (present true) (why "Until then commands are ignored.")))
    (candidates
      (checked (candidate "that 66h was the last command") (present true) (why "Only then does 99h reset the memory.")))
    (candidates
      (checked (candidate "the command under way: its code, its address, what is left of its pause, and the bytes to be programmed") (present true) (why "It arrives in frames, and a write begins when the select pin rises.")))
    (candidates
      (checked (candidate "how worn a block is") (present false) (why "A real memory bears about 100,000 erasures of a block (§2). The model counts none.")))
    (candidates
      (checked (candidate "that the next read has no command") (present true) (why "The mode bits of the last one said so.")))
    (consequence "The model holds these beside the memory.")))
