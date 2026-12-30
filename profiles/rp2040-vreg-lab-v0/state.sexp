;; state.sexp — the state of `rp2040-vreg-lab-v0` (MCU-RP2040.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-vreg-lab-v0/state.sexp schema/state.sexp

(state (profile_id "rp2040-vreg-lab-v0")
  (note "What the two registers of controls hold, where the last reset came from, the voltages that there are, and how much of each delay has passed.")
  (register_family (id "controls") (count 2) (width_bits 8) (ids "VREG and BOD") (authority architecture) (source "RP2040 data sheet 3184e62 Table 189; Table 190")
    (comment "What a program has written.")
    (reset (value "0xb1 and 0x91") (authority architecture) (source "RP2040 data sheet 3184e62 Table 189; Table 190") (statement "1.10 V, and a threshold of 0.860 V (REQ-D-VREG-RESET).")))
  (register_family (id "history") (count 1) (width_bits 32) (ids "CHIP_RESET") (authority architecture) (source "RP2040 data sheet 3184e62 Table 191")
    (comment "Where the last reset came from, and the flag of the debugger.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 Table 191") (statement "It is written when the chip starts (REQ-D-VREG-REASON).")))
  (register_family (id "voltages") (count 2) (width_bits 32) (ids "VREG.ROK") (authority architecture) (source "RP2040 data sheet 3184e62 §2.10.4; §2.12.2")
    (comment "That of the core and that at the output of the regulator, in millivolts.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 §2.10.4; §2.12.2") (statement "There is no supply yet.")))
  (register_family (id "regulated") (count 1) (width_bits 1) (ids "VREG.ROK") (authority architecture) (source "RP2040 data sheet 3184e62 §2.10.4")
    (comment "Whether the output is in regulation.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 §2.10.4") (statement "It has not reached its voltage yet (REQ-D-VREG-ROK-RISES).")))
  (register_family (id "causes") (count 3) (width_bits 1) (ids "none: no register shows them") (authority architecture) (source "RP2040 data sheet 3184e62 §2.12.2; §2.12.5; §2.12.6")
    (comment "Whether the supply has been good, the level of RUN, and whether the debugger holds the chip.")
    (reset (value "no supply, high, no") (authority architecture) (source "RP2040 data sheet 3184e62 §2.12.2; §2.12.5; §2.12.6") (statement "As the section on RUN says: it is tied high if it is not used.")))
  (register_family (id "holds") (count 1) (width_bits 32) (ids "none: no program runs then") (authority architecture) (source "RP2040 data sheet 3184e62 §2.12.7")
    (comment "What holds the chip in reset, or nothing.")
    (reset (value "the supply") (authority architecture) (source "RP2040 data sheet 3184e62 §2.12.7") (statement "It is not good yet (REQ-D-VREG-POWER).")))
  (register_family (id "delays") (count 3) (width_bits 64) (ids "none: no register shows them") (authority architecture) (source "RP2040 data sheet 3184e62 §2.12.2.1, Table 193; §2.12.3.3, Table 194")
    (comment "How long the voltage has been good or bad, how long the detection still sleeps, and how long a new threshold still waits, in nanoseconds.")
    (reset (value "0, 55000 and none") (authority architecture) (source "RP2040 data sheet 3184e62 §2.12.2.1, Table 193; §2.12.3.3, Table 194") (statement "The delays begin with their cause.")))
  (register_family (id "threshold") (count 2) (width_bits 32) (ids "none: BOD shows what was selected") (authority architecture) (source "RP2040 data sheet 3184e62 §2.12.3.2")
    (comment "The threshold that counts, and the one that waits.")
    (reset (value "860 mV and none") (authority architecture) (source "RP2040 data sheet 3184e62 §2.12.3.2") (statement "The value of BOD after a reset (REQ-D-VREG-RESET).")))
  (hidden_state_census
    (question "What must a model know that no register shows?")
    (answer "The voltages, and time.")
    (candidates
      (checked (candidate "the voltage of the core and of the output") (present true) (why "A board tells the model (REQ-D-VREG-POWER, REQ-D-VREG-ROK-RISES).")))
    (candidates
      (checked (candidate "how long a voltage lasts") (present true) (why "All causes of a reset by the supply have a delay (REQ-D-VREG-DELAYS).")))
    (candidates
      (checked (candidate "currents, and the capacitors of the board") (present false) (why "They decide how fast a voltage changes. The board that composes the block does that.")))
    (consequence "The model's state is three registers, two voltages, three causes and the delays.")))
