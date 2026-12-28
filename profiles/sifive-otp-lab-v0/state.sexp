;; state.sexp — the state of `sifive-otp-lab-v0` (MCU-FE310.2, 2026-12-28).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-otp-lab-v0/state.sexp schema/state.sexp

(state (profile_id "sifive-otp-lab-v0")
  (note "The memory, thirteen registers, and three times: of a read, of the voltages and of a pulse.")
  (register_family (id "memory") (count 2048) (width_bits 32) (ids "words") (authority architecture) (source "FE310-G002 manual v1p7 §12.1; §4, Table 4")
    (comment "8 KiB. Counted in words of 32 bits (REQ-D-OTP-WORD).")
    (reset (value "none") (authority architecture) (source "FE310-G002 manual v1p7 §12.1; §4, Table 4") (statement "A reset leaves it (REQ-D-OTP-MEMORY-KEPT)")))
  (register_family (id "registers") (count 13) (width_bits 32) (ids "otp_lock to otp_d, and otp_rsctrl") (authority architecture) (source "FE310-G002 manual v1p7 §12.1, Table 34")
    (comment "otp_q is a view of the memory.")
    (reset (value "otp_vrren 1, otp_rsctrl 1") (authority architecture) (source "FE310-G002 manual v1p7 §12.1, Table 34") (statement "The others have no value in the manual (REQ-D-OTP-RESET-KEPT)")))
  (hidden_state_census
    (question "What must a model hold beside the memory and the registers?")
    (answer "Three times.")
    (candidates
      (checked (candidate "the rest of a read under way") (present true) (why "The lock is not given while a read is in progress.")))
    (candidates
      (checked (candidate "the time since a voltage changed") (present true) (why "The procedure waits 20 us.")))
    (candidates
      (checked (candidate "the length of the pulse") (present true) (why "A bit needs 50 us.")))
    (candidates
      (checked (candidate "how well a bit is programmed") (present false) (why "Real bits can fail the check with a margin. The manual gives no numbers for it (REQ-D-OTP-MARGIN).")))
    (consequence "The model holds the three times beside the registers.")))
