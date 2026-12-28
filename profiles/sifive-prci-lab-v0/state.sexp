;; state.sexp — the state of `sifive-prci-lab-v0` (MCU-FE310.2, 2026-12-28).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-prci-lab-v0/state.sexp schema/state.sexp

(state (profile_id "sifive-prci-lab-v0")
  (note "Four registers of settings. The frequencies of the ring and of the crystal are the board's.")
  (register_family (id "settings") (count 4) (width_bits 32) (ids "hfrosccfg, hfxosccfg, pllcfg, plloutdiv") (authority architecture) (source "FE310-G002 manual v1p7 Tables 9, 10, 11 and 13")
    (comment "What a program has written, without the bits that can only be read.")
    (reset (value "0x40100004, 0x40000000, 0x00060df1, 0x00000100") (authority architecture) (source "FE310-G002 manual v1p7 Tables 9, 10, 11 and 13") (statement "Both oscillators on, the PLL off (REQ-D-PRCI-RESET).")))
  (hidden_state_census
    (question "What must a model hold beside the registers to give every read of the block and the clock that it makes?")
    (answer "Nothing, as long as oscillators are ready and the PLL is locked at once.")
    (candidates
      (checked (candidate "the time since an oscillator or the PLL was switched on") (present false) (why "The manual gives no time for an oscillator, and for the PLL only a greatest one. The model has no delay (REQ-D-PRCI-READY-DELAY, REQ-D-PRCI-LOCK-DELAY).")))
    (candidates
      (checked (candidate "the bits that say ready or locked") (present false) (why "They are functions of the settings and of the sources.")))
    (candidates
      (checked (candidate "the frequency of hfclk") (present false) (why "It is a function of the settings and of the sources.")))
    (consequence "The model's state is the four registers.")))
