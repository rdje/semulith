;; state.sexp — the state of `sifive-gpio-lab-v0` (MCU-FE310.2, 2026-12-28).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-gpio-lab-v0/state.sexp schema/state.sexp

(state (profile_id "sifive-gpio-lab-v0")
  (note "The registers, and the value of each pin behind its input gate, which the edges are taken from.")
  (register_family (id "registers") (count 16) (width_bits 32) (ids "the registers of Table 52 but input_val") (authority architecture) (source "FE310-G002 manual v1p7 Table 52")
    (comment "What a program has written, and the four pending registers.")
    (reset (value "0x00000000") (authority architecture) (source "FE310-G002 manual v1p7 Table 52") (statement "All of them (REQ-D-GPIO-RESET). low_ip is set at every pin soon after.")))
  (register_family (id "value") (count 1) (width_bits 32) (ids "the value of each pin, bit n for pin n") (authority architecture) (source "FE310-G002 manual v1p7 Figure 9")
    (comment "The flip-flop VALUE of the figure. input_val reads it, and an edge is a change of it.")
    (reset (value "0x00000000") (authority architecture) (source "FE310-G002 manual v1p7 Figure 9") (statement "No input is enabled.")))
  (hidden_state_census
    (question "What must a model hold beside the registers to give every read, every output and every interrupt?")
    (answer "The value of each pin as it was, for the edges.")
    (candidates
      (checked (candidate "the value of each pin at the last change") (present true) (why "A rise and a fall are differences between two values.")))
    (candidates
      (checked (candidate "the stages of the synchronizer") (present false) (why "The manual gives no time for them. In the model a level is seen at once (REQ-D-GPIO-SYNC).")))
    (candidates
      (checked (candidate "the interrupt lines") (present false) (why "They are functions of the pending bits and the enables.")))
    (candidates
      (checked (candidate "a time") (present false) (why "The manual counts none.")))
    (consequence "The model holds the value of each pin, and what comes from outside and from the devices of the chip.")))
