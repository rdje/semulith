;; state.sexp — the state of `sifive-pwm-lab-v0` (MCU-FE310.2, 2026-12-28).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-pwm-lab-v0/state.sexp schema/state.sexp

(state (profile_id "sifive-pwm-lab-v0")
  (note "The settings, the count, four compare values, four pending bits, and one bit that holds them.")
  (register_family (id "settings") (count 1) (width_bits 32) (ids "pwmcfg without its pending bits") (authority architecture) (source "FE310-G002 manual v1p7 Table 93")
    (comment "Two enables, the scale, sticky, zerocmp, deglitch, and four center and four gang bits.")
    (reset (value "0") (authority architecture) (source "FE310-G002 manual v1p7 Table 93") (statement "The two enables; the others have no value in the manual (REQ-D-PWM-RESET-KEPT)")))
  (register_family (id "count") (count 1) (width_bits 31) (ids "pwmcount") (authority architecture) (source "FE310-G002 manual v1p7 §20.4")
    (comment "23 or 31 bits, by the width of the comparators.")
    (reset (value "none") (authority architecture) (source "FE310-G002 manual v1p7 §20.4") (statement "The manual gives none (REQ-D-PWM-RESET-KEPT)")))
  (register_family (id "compare") (count 4) (width_bits 16) (ids "pwmcmp0 to pwmcmp3") (authority architecture) (source "FE310-G002 manual v1p7 Tables 95 to 98")
    (comment "8 or 16 bits.")
    (reset (value "none") (authority architecture) (source "FE310-G002 manual v1p7 Tables 95 to 98") (statement "The manual gives none (REQ-D-PWM-RESET-KEPT)")))
  (register_family (id "pending") (count 4) (width_bits 1) (ids "pwmcmp0ip to pwmcmp3ip") (authority architecture) (source "FE310-G002 manual v1p7 Table 93; Figure 10")
    (comment "The outputs of the comparators, a cycle old, or held.")
    (reset (value "none") (authority architecture) (source "FE310-G002 manual v1p7 Table 93; Figure 10") (statement "The manual gives none (REQ-D-PWM-RESET-KEPT)")))
  (hidden_state_census
    (question "What must a model hold beside the registers?")
    (answer "One flip-flop of Figure 10, which says for a cycle whether pending bits are held.")
    (candidates
      (checked (candidate "the flip-flop behind pwmdeglitch and pwmsticky") (present true) (why "The figure has it between the settings and the four gates. It is why a pending bit falls in the second step of a cycle and not in the first.")))
    (candidates
      (checked (candidate "the outputs of the comparators") (present false) (why "They are functions of the count and of the settings.")))
    (candidates
      (checked (candidate "the outputs to the pins") (present false) (why "They are functions of the pending bits and the gang bits.")))
    (consequence "The model holds that one bit beside the registers.")))
