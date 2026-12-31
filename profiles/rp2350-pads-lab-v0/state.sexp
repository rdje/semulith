;; state.sexp — the state of `rp2350-pads-lab-v0` (MCU-RP2350.2, 2026-12-31).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-pads-lab-v0/state.sexp schema/state.sexp

(state (profile_id "rp2350-pads-lab-v0")
  (note "The register of each pad, what its latch holds, the voltage of each bank, the level of each pad, and what drives it from both sides.")
  (register_family (id "pads") (count 56) (width_bits 9) (ids "GPIO0 to GPIO_QSPI_SS") (authority architecture) (source "RP2350 data sheet d126e9e Tables 853 to 902 and 905 to 910")
    (comment "What is set for each pad.")
    (reset (value "0x116, 0x05a, 0x156, 0x15a") (authority architecture) (source "RP2350 data sheet d126e9e Tables 853 to 902 and 905 to 910") (statement "As the tables say for each (REQ-D-PADS2-RESET).")))
  (register_family (id "latches") (count 56) (width_bits 11) (ids "GPIO0 to GPIO_QSPI_SS") (authority architecture) (source "RP2350 data sheet d126e9e §9.7")
    (comment "What reaches each pad: its settings, and whether the function of the pin drives it, and to which level.")
    (reset (value "the settings after the reset") (authority architecture) (source "RP2350 data sheet d126e9e §9.7") (statement "No function drives a pad then (REQ-D-PADS2-ISO-START).")))
  (register_family (id "voltages") (count 2) (width_bits 1) (ids "VOLTAGE_SELECT") (authority architecture) (source "RP2350 data sheet d126e9e Tables 852 and 904")
    (comment "Whether the inputs of the bank are set for 1.8 V.")
    (reset (value "0") (authority architecture) (source "RP2350 data sheet d126e9e Tables 852 and 904") (statement "They are not (REQ-D-PADS2-RESET).")))
  (register_family (id "levels") (count 56) (width_bits 1) (ids "GPIO0 to GPIO_QSPI_SS") (authority architecture) (source "RP2350 data sheet d126e9e §9.6.1")
    (comment "The level of each pad. With both pulls it stays when nothing drives the pad any more.")
    (reset (value "0, or 1 where a pull-up is on") (authority architecture) (source "RP2350 data sheet d126e9e §9.6.1") (statement "A power-up of the model has nothing connected.")))
  (hidden_state_census
    (question "What must a model hold beside the registers to give the level of each pad, and what the chip sees?")
    (answer "What the function of each pin does, and what is connected outside.")
    (candidates
      (checked (candidate "the last level of a pad") (present true) (why "With both pulls it stays (REQ-D-PADS2-KEEPER).")))
    (candidates
      (checked (candidate "what drives a pad from both sides") (present true) (why "A change of the register can let either through (REQ-D-PADS2-OUTPUT-DISABLE).")))
    (candidates
      (checked (candidate "what a latch holds") (present true) (why "It is neither in the register any more nor in the function of the pin (REQ-D-PADS2-ISOLATED).")))
    (candidates
      (checked (candidate "the voltage at a pad") (present false) (why "The model has low and high levels. Which voltage counts as which is told by VOLTAGE_SELECT (REQ-D-PADS2-VOLTAGE).")))
    (consequence "The model's state is what the registers hold, the latches, the levels, and what drives each pad.")))
