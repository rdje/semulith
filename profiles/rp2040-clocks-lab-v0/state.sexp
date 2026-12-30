;; state.sexp — the state of `rp2040-clocks-lab-v0` (MCU-RP2040.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-clocks-lab-v0/state.sexp schema/state.sexp

(state (profile_id "rp2040-clocks-lab-v0")
  (note "What a program has written, the switches between two sources that are under way, the revival, and one measurement.")
  (register_family (id "clocks") (count 20) (width_bits 32) (ids "CLK_GPOUT0_CTRL to CLK_RTC_DIV") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 208 to 235")
    (comment "The source, the switches and the divisor of each clock.")
    (reset (value "0x00000000, 0x00000100") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 208 to 235") (statement "The first source, off, and a divisor of 1 (REQ-D-CLOCKS-RESET).")))
  (register_family (id "switches") (count 2) (width_bits 32) (ids "CLK_REF_SELECTED, CLK_SYS_SELECTED") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 222 and 225")
    (comment "The source at the output, and the cycles until the next one is there.")
    (reset (value "0, 0") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 222 and 225") (statement "The first source, and no switch (REQ-D-CLOCKS-RESET).")))
  (register_family (id "revival") (count 3) (width_bits 32) (ids "CLK_SYS_RESUS_CTRL, CLK_SYS_RESUS_STATUS") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 237 and 238")
    (comment "Its settings, whether there was one, and how long the system clock has been silent.")
    (reset (value "0x000000ff, 0, 0") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 237 and 238") (statement "Off (REQ-D-CLOCKS-RESET).")))
  (register_family (id "counter") (count 12) (width_bits 32) (ids "FC0_REF_KHZ to FC0_RESULT") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 239 to 246")
    (comment "The settings of the counter, and the measurement.")
    (reset (value "0, 0, 0x01ffffff, 1, 8, 0, and no measurement") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 239 to 246") (statement "As the tables say (REQ-D-CLOCKS-RESET).")))
  (register_family (id "enables") (count 5) (width_bits 32) (ids "WAKE_EN0 to ENABLED1") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 247 to 252")
    (comment "The switches of the parts, and whether the system sleeps.")
    (reset (value "0xffffffff, 0x00007fff, 0xffffffff, 0x00007fff, 0") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 247 to 252") (statement "Every part has its clock, and the system is awake (REQ-D-CLOCKS-RESET).")))
  (register_family (id "interrupt") (count 2) (width_bits 1) (ids "INTE, INTF") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 254 and 255")
    (comment "Whether the interrupt goes through, and whether it is forced.")
    (reset (value "0, 0") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 254 and 255") (statement "Neither (REQ-D-CLOCKS-RESET).")))
  (hidden_state_census
    (question "What must a model hold beside the registers to give every read of the block, and the frequency of every clock?")
    (answer "How fast the seven sources are, and how many cycles of the reference clock have passed.")
    (candidates
      (checked (candidate "the frequencies of the sources") (present true) (why "They come from the oscillators, the PLLs and two pins. Whoever composes the chip gives them.")))
    (candidates
      (checked (candidate "whether the system sleeps") (present true) (why "The processors and the DMA decide it (REQ-D-CLOCKS-SLEEP).")))
    (candidates
      (checked (candidate "the edges of each clock") (present false) (why "Every rule can be told from frequencies and from cycles of the reference clock.")))
    (consequence "The model's state is what the registers hold, the frequencies of its sources, and what is under way.")))
