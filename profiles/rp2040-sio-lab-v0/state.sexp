;; state.sexp — the state of `rp2040-sio-lab-v0` (MCU-RP2040.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-sio-lab-v0/state.sexp schema/state.sexp

(state (profile_id "rp2040-sio-lab-v0")
  (note "What the processors have written, the locks, the words on their way, and for each processor a divider and two interpolators.")
  (register_family (id "pins") (count 4) (width_bits 30) (ids "GPIO_OUT, GPIO_OE, GPIO_HI_OUT, GPIO_HI_OE") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 20 to 35")
    (comment "The levels that are asked for, and which pins are driven. The two of the flash memory have 6 bits.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 20 to 35") (statement "No pin is driven (REQ-D-SIO-RESET).")))
  (register_family (id "locks") (count 32) (width_bits 1) (ids "SPINLOCK_ST") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 39 and 79")
    (comment "Whether each lock is taken.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 39 and 79") (statement "All are free (REQ-D-SIO-RESET).")))
  (register_family (id "mailboxes") (count 16) (width_bits 32) (ids "FIFO_WR, FIFO_RD") (authority architecture) (source "RP2040 data sheet 3184e62 §2.3.1.4; Tables 37 and 38")
    (comment "Up to eight words in each direction.")
    (reset (value "empty") (authority architecture) (source "RP2040 data sheet 3184e62 §2.3.1.4; Tables 37 and 38") (statement "Both are empty (REQ-D-SIO-RESET).")))
  (register_family (id "flags") (count 4) (width_bits 1) (ids "FIFO_ST") (authority architecture) (source "RP2040 data sheet 3184e62 Table 36")
    (comment "WOF and ROE of each processor.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 Table 36") (statement "None is set (REQ-D-SIO-RESET).")))
  (register_family (id "dividers") (count 2) (width_bits 135) (ids "DIV_UDIVIDEND to DIV_CSR") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 40 to 46")
    (comment "For each processor the operands, the results, the sign, the flag DIRTY, and the cycles until a calculation is complete.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 40 to 46") (statement "Ready, and not dirty (REQ-D-SIO-RESET).")))
  (register_family (id "interpolators") (count 4) (width_bits 203) (ids "INTERP0_ACCUM0 to INTERP1_BASE_1AND0") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 47 to 78")
    (comment "For each processor two of them, with two accumulators, three bases and two control words.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 47 to 78") (statement "Every register is 0 (REQ-D-SIO-RESET).")))
  (hidden_state_census
    (question "What must a model hold beside the registers to give every read of the block, and the pins and lines that it drives?")
    (answer "The levels at the pins, which processor asks, and how many cycles have passed.")
    (candidates
      (checked (candidate "which processor asks") (present true) (why "Seven kinds of registers answer each processor in its own way (REQ-D-SIO-CPUID, REQ-D-SIO-FIFO-WAY, REQ-D-SIO-OWN). Whoever composes the chip says it with each access.")))
    (candidates
      (checked (candidate "the cycles until a division is complete") (present true) (why "A program can read the flag READY in between (REQ-D-SIO-DIVIDE-TIME).")))
    (candidates
      (checked (candidate "who has a lock") (present false) (why "Any processor can release it (REQ-D-SIO-LOCK-RELEASE), so nobody can tell.")))
    (consequence "The model's state is what the processors have written, what is on its way, and the levels at the pins.")))
