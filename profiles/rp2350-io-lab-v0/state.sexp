;; state.sexp — the state of `rp2350-io-lab-v0` (MCU-RP2350.2, 2026-12-31).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-io-lab-v0/state.sexp schema/state.sexp

(state (profile_id "rp2350-io-lab-v0")
  (note "For each pin its control, its two edges, what its function does, and the level at its pad; for each of three that are interrupted, what is enabled and forced.")
  (register_family (id "controls") (count 56) (width_bits 32) (ids "GPIO0_CTRL to GPIO_QSPI_SD3_CTRL") (authority architecture) (source "RP2350 data sheet d126e9e Tables 651 and 820")
    (comment "The function of each pin, and the changes of its four signals.")
    (reset (value "0x0000001f") (authority architecture) (source "RP2350 data sheet d126e9e Tables 651 and 820") (statement "No function, and no change (REQ-D-IO2-RESET).")))
  (register_family (id "edges") (count 56) (width_bits 2) (ids "INTR0 to INTR5, INTR") (authority architecture) (source "RP2350 data sheet d126e9e Tables 758 to 763 and 841")
    (comment "Whether the pin became low, and whether it became high, since a program cleared it.")
    (reset (value "0") (authority architecture) (source "RP2350 data sheet d126e9e Tables 758 to 763 and 841") (statement "Neither (REQ-D-IO2-RESET).")))
  (register_family (id "masks") (count 6) (width_bits 224) (ids "PROC0_INTE0 to DORMANT_WAKE_INTF") (authority architecture) (source "RP2350 data sheet d126e9e Tables 764 to 849")
    (comment "What is enabled and what is forced, for each of the three that are interrupted, in both banks.")
    (reset (value "0") (authority architecture) (source "RP2350 data sheet d126e9e Tables 764 to 849") (statement "Nothing (REQ-D-IO2-RESET).")))
  (register_family (id "signals") (count 56) (width_bits 3) (ids "GPIO0_STATUS to GPIO_QSPI_SD3_STATUS") (authority architecture) (source "RP2350 data sheet d126e9e Tables 650 and 819")
    (comment "The level at the pad, and the level and the enable that the function gives.")
    (reset (value "0") (authority architecture) (source "RP2350 data sheet d126e9e Tables 650 and 819") (statement "They come from outside the block. A power-up of the model has low levels and drives no pin.")))
  (hidden_state_census
    (question "What must a model hold beside the registers to give every read of the block, what each pad gets, what each device sees, and the six lines?")
    (answer "The level at each pad, and what the function of each pin does.")
    (candidates
      (checked (candidate "the levels at the pads") (present true) (why "They come from the pads (REQ-D-IO2-INPUT).")))
    (candidates
      (checked (candidate "the levels and enables that the devices give") (present true) (why "A change of the control lets them through in another way (REQ-D-IO2-OUTPUT).")))
    (candidates
      (checked (candidate "when a level changed") (present false) (why "An edge is kept without its time (REQ-D-IO2-EDGE).")))
    (consequence "The model's state is what the registers hold, the edges, and three signals of each pin.")))
