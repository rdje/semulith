;; state.sexp — the state of `sifive-spi-lab-v0` (MCU-FE310.2, 2026-12-28).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-spi-lab-v0/state.sexp schema/state.sexp

(state (profile_id "sifive-spi-lab-v0")
  (note "Fifteen registers, two queues, the settings that are in force, and the transfer that is under way.")
  (register_family (id "registers") (count 15) (width_bits 32) (ids "sckdiv to ie, without txdata and rxdata") (authority architecture) (source "FE310-G002 manual v1p7 §19.3")
    (comment "Each has fewer bits than 32.")
    (reset (value "see REQ-D-SPI-RESET") (authority architecture) (source "FE310-G002 manual v1p7 §19.3") (statement "Their tables")))
  (register_family (id "transmit_queue") (count 1) (width_bits 8) (ids "txdata") (authority architecture) (source "FE310-G002 manual v1p7 §19.13")
    (comment "As many frames as the block is made for (REQ-D-SPI-DEPTH).")
    (reset (value "none") (authority architecture) (source "FE310-G002 manual v1p7 §19.13") (statement "The manual gives none (REQ-D-SPI-QUEUES-RESET)")))
  (register_family (id "receive_queue") (count 1) (width_bits 8) (ids "rxdata") (authority architecture) (source "FE310-G002 manual v1p7 §19.14")
    (comment "As many frames as the block is made for (REQ-D-SPI-DEPTH).")
    (reset (value "none") (authority architecture) (source "FE310-G002 manual v1p7 §19.14") (statement "The manual gives none (REQ-D-SPI-QUEUES-RESET)")))
  (hidden_state_census
    (question "What must a model hold beside the registers and the queues?")
    (answer "The settings in force, and where a transfer is.")
    (candidates
      (checked (candidate "the settings in force") (present true) (why "A transfer ends with the settings with which it began, and a program can write new ones before.")))
    (candidates
      (checked (candidate "the transfer under way") (present true) (why "Its frame, its part (delay, bits, delay), and the cycles that are left.")))
    (candidates
      (checked (candidate "the time until the next frame may begin") (present true) (why "intercs and interxfr run after a frame.")))
    (candidates
      (checked (candidate "whether a pin is asserted") (present true) (why "In mode 2 it depends on the frames before.")))
    (candidates
      (checked (candidate "where a long read command would go on") (present true) (why "The next read of the window needs no command if it begins there.")))
    (consequence "The model holds them beside the registers.")))
