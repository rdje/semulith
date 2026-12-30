;; state.sexp — the state of `rp2040-pads-lab-v0` (MCU-RP2040.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-pads-lab-v0/state.sexp schema/state.sexp

(state (profile_id "rp2040-pads-lab-v0")
  (note "The register of each pad, the voltage of each bank, the level of each pad, and what drives it from both sides.")
  (register_family (id "pads") (count 38) (width_bits 8) (ids "GPIO0 to GPIO_QSPI_SS") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 341 to 343 and 346")
    (comment "What is set for each pad.")
    (reset (value "0x56, 0xda, 0x5a, 0x52") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 341 to 343 and 346") (statement "As the tables say for each (REQ-D-PADS-RESET).")))
  (register_family (id "voltages") (count 2) (width_bits 1) (ids "VOLTAGE_SELECT") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 340 and 345")
    (comment "Whether the inputs of the bank are set for 1.8 V.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 340 and 345") (statement "They are not (REQ-D-PADS-RESET).")))
  (register_family (id "levels") (count 38) (width_bits 1) (ids "GPIO0 to GPIO_QSPI_SS") (authority architecture) (source "RP2040 data sheet 3184e62 §2.19.4.1")
    (comment "The level of each pad. With both pulls it stays when nothing drives the pad any more.")
    (reset (value "0, or 1 where a pull-up is on") (authority architecture) (source "RP2040 data sheet 3184e62 §2.19.4.1") (statement "A power-up of the model has nothing connected.")))
  (hidden_state_census
    (question "What must a model hold beside the registers to give the level of each pad, and what the chip sees?")
    (answer "What the function of each pin does, and what is connected outside.")
    (candidates
      (checked (candidate "the last level of a pad") (present true) (why "With both pulls it stays (REQ-D-PADS-KEEPER).")))
    (candidates
      (checked (candidate "what drives a pad from both sides") (present true) (why "A change of the register can let either through (REQ-D-PADS-OUTPUT-DISABLE).")))
    (candidates
      (checked (candidate "the voltage at a pad") (present false) (why "The model has low and high levels. Which voltage counts as which is told by VOLTAGE_SELECT (REQ-D-PADS-VOLTAGE).")))
    (consequence "The model's state is what the registers hold, the levels, and what drives each pad.")))
