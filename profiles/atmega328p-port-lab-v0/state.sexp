;; state.sexp — the state of `atmega328p-port-lab-v0` (MCU-AVR.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-port-lab-v0/state.sexp schema/state.sexp

(state (profile_id "atmega328p-port-lab-v0")
  (note "The two registers that a program writes, how the pins have them, and what the synchronizer has seen.")
  (register_family (id "registers") (count 2) (width_bits 8) (ids "DDRx and PORTx") (authority architecture) (source "ATmega328P data sheet DS40002061A §14.2.1")
    (comment "What a program has written.")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §14.2.1") (statement "As §14.4.2 to §14.4.10 print it (REQ-D-PORT-RESET).")))
  (register_family (id "shown") (count 2) (width_bits 8) (ids "DDRx and PORTx at the pins") (authority architecture) (source "ATmega328P data sheet DS40002061A §14.2.4, Figure 14-4")
    (comment "The two registers as the pins have them. A store shows there when its cycle ends (REQ-D-PORT-SYNC).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §14.2.4, Figure 14-4") (statement "No pin is driven or pulled (REQ-D-PORT-RESET).")))
  (register_family (id "seen") (count 1) (width_bits 8) (ids "PINx") (authority architecture) (source "ATmega328P data sheet DS40002061A §14.2.4")
    (comment "What the synchronizer has seen of the pins.")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §14.2.4") (statement "The data sheet gives no value, and this one is the choice of the laboratory (REQ-D-PORT-PIN-RESET).")))
  (hidden_state_census
    (question "What must a model hold beside the registers to know what PINx reads?")
    (answer "What the synchronizer has seen, and how the pins stand in the cycle of a store.")
    (candidates
      (checked (candidate "what the synchronizer has seen") (present true) (why "PINx is one cycle behind the pins (REQ-D-PORT-SYNC).")))
    (candidates
      (checked (candidate "the registers as the pins have them") (present true) (why "A store changes the pins only at the end of its cycle (REQ-D-PORT-SYNC).")))
    (candidates
      (checked (candidate "PUD, and what the devices of the chip decide") (present false) (why "They belong to other registers. The chip tells the port.")))
    (consequence "The model's state is the two registers, a second pair for the pins, and one byte for PINx.")))
