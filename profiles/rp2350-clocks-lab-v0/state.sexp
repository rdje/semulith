;; state.sexp — the state of `rp2350-clocks-lab-v0` (MCU-RP2350.2, 2026-12-31).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-clocks-lab-v0/state.sexp schema/state.sexp

(state (profile_id "rp2350-clocks-lab-v0")
  (note "What a program has written, the switches between two sources that are under way, the revival, and one measurement.")
  (register_family (id "clocks") (count 20) (width_bits 32) (ids "CLK_GPOUT0_CTRL to CLK_ADC_DIV") (authority architecture) (source "RP2350 data sheet d126e9e Tables 544 to 572")
    (comment "The source, the switches and the divisor of each clock.")
    (reset (value "0x00000000, 0x00010000") (authority architecture) (source "RP2350 data sheet d126e9e Tables 544 to 572") (statement "The first source, off, and a divisor of 1. CLK_SYS_CTRL is 0x41 (REQ-D-CLOCKS2-RESET).")))
  (register_family (id "switches") (count 2) (width_bits 32) (ids "CLK_REF_SELECTED, CLK_SYS_SELECTED") (authority architecture) (source "RP2350 data sheet d126e9e Tables 558 and 561")
    (comment "The source at the output, and the cycles until the next one is there.")
    (reset (value "0, 1") (authority architecture) (source "RP2350 data sheet d126e9e Tables 558 and 561") (statement "The first source of the reference clock, the second one of the system clock, and no switch (REQ-D-CLOCKS2-RESET).")))
  (register_family (id "tests") (count 3) (width_bits 2) (ids "DFTCLK_XOSC_CTRL to DFTCLK_LPOSC_CTRL") (authority architecture) (source "RP2350 data sheet d126e9e Tables 574 to 576")
    (comment "What a program has written there.")
    (reset (value "0, 0, 0") (authority architecture) (source "RP2350 data sheet d126e9e Tables 574 to 576") (statement "No source (REQ-D-CLOCKS2-RESET).")))
  (register_family (id "revival") (count 3) (width_bits 32) (ids "CLK_SYS_RESUS_CTRL, CLK_SYS_RESUS_STATUS") (authority architecture) (source "RP2350 data sheet d126e9e Tables 577 and 578")
    (comment "Its settings, whether there was one, and how long the system clock has been silent.")
    (reset (value "0x000000ff, 0, 0") (authority architecture) (source "RP2350 data sheet d126e9e Tables 577 and 578") (statement "Off (REQ-D-CLOCKS2-RESET).")))
  (register_family (id "counter") (count 12) (width_bits 32) (ids "FC0_REF_KHZ to FC0_RESULT") (authority architecture) (source "RP2350 data sheet d126e9e Tables 579 to 586")
    (comment "The settings of the counter, and the measurement.")
    (reset (value "0, 0, 0x01ffffff, 1, 8, 0, and no measurement") (authority architecture) (source "RP2350 data sheet d126e9e Tables 579 to 586") (statement "As the tables say (REQ-D-CLOCKS2-RESET).")))
  (register_family (id "enables") (count 5) (width_bits 32) (ids "WAKE_EN0 to ENABLED1") (authority architecture) (source "RP2350 data sheet d126e9e Tables 587 to 592")
    (comment "The switches of the parts, and whether the system sleeps.")
    (reset (value "0xffffffff, 0x7fffffff, 0xffffffff, 0x7fffffff, 0") (authority architecture) (source "RP2350 data sheet d126e9e Tables 587 to 592") (statement "Every part has its clock, and the system is awake (REQ-D-CLOCKS2-RESET).")))
  (register_family (id "interrupt") (count 2) (width_bits 1) (ids "INTE, INTF") (authority architecture) (source "RP2350 data sheet d126e9e Tables 594 and 595")
    (comment "Whether the interrupt goes through, and whether it is forced.")
    (reset (value "0, 0") (authority architecture) (source "RP2350 data sheet d126e9e Tables 594 and 595") (statement "Neither (REQ-D-CLOCKS2-RESET).")))
  (hidden_state_census
    (question "What must a model hold beside the registers to give every read of the block, and the frequency of every clock?")
    (answer "How fast the eight sources are, and how many cycles of the reference clock have passed.")
    (candidates
      (checked (candidate "the frequencies of the sources") (present true) (why "They come from the oscillators, the PLLs and two pins. Whoever composes the chip gives them.")))
    (candidates
      (checked (candidate "whether the system sleeps") (present true) (why "The processors and the DMA decide it (REQ-D-CLOCKS2-SLEEP).")))
    (candidates
      (checked (candidate "the edges of each clock") (present false) (why "Every rule can be told from frequencies and from cycles of the reference clock.")))
    (consequence "The model's state is what the registers hold, the frequencies of its sources, and what is under way.")))
