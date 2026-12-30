;; state.sexp — the state of `rp2040-ssi-lab-v0` (MCU-RP2040.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-ssi-lab-v0/state.sexp schema/state.sexp

(state (profile_id "rp2040-ssi-lab-v0")
  (note "The controls, the two queues, the transfer that is under way, and the causes of an interrupt that stay.")
  (register_family (id "controls") (count 14) (width_bits 32) (ids "CTRLR0, CTRLR1, SSIENR, MWCR, SER, BAUDR, TXFTLR, RXFTLR, IMR, DMACR, DMATDLR, DMARDLR, RX_SAMPLE_DLY, SPI_CTRLR0 and TXD_DRIVE_EDGE") (authority architecture) (source "RP2040 data sheet 3184e62 §4.10.13, Table 582")
    (comment "What a program has written.")
    (reset (value "0, but DMARDLR is 4 and SPI_CTRLR0 0x03000000") (authority architecture) (source "RP2040 data sheet 3184e62 §4.10.13, Table 582") (statement "As the text and the tables say (REQ-D-SSI-RESET).")))
  (register_family (id "causes") (count 1) (width_bits 3) (ids "RISR") (authority architecture) (source "RP2040 data sheet 3184e62 Table 596")
    (comment "Those three causes that stay.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 Table 596") (statement "As the table says (REQ-D-SSI-RESET).")))
  (register_family (id "transmit_queue") (count 16) (width_bits 32) (ids "a write to the data") (authority architecture) (source "RP2040 data sheet 3184e62 §4.10.5")
    (comment "The words that wait.")
    (reset (value "empty") (authority architecture) (source "RP2040 data sheet 3184e62 §4.10.5") (statement "A reset clears the queues (REQ-D-SSI-OFF).")))
  (register_family (id "receive_queue") (count 16) (width_bits 32) (ids "a read of the data") (authority architecture) (source "RP2040 data sheet 3184e62 §4.10.5")
    (comment "The frames that have come.")
    (reset (value "empty") (authority architecture) (source "RP2040 data sheet 3184e62 §4.10.5") (statement "A reset clears the queues (REQ-D-SSI-OFF).")))
  (register_family (id "transfer") (count 1) (width_bits 32) (ids "the lines") (authority architecture) (source "RP2040 data sheet 3184e62 §4.10.9.1.3")
    (comment "What goes over the lines now, and what comes next.")
    (reset (value "none") (authority architecture) (source "RP2040 data sheet 3184e62 §4.10.9.1.3") (statement "The block is off (REQ-D-SSI-RESET).")))
  (hidden_state_census
    (question "What must a model hold beside the registers to put every frame on the lines?")
    (answer "How far the transfer is, and how much of a clock has passed.")
    (candidates
      (checked (candidate "how many cycles of a clock of the line have passed") (present true) (why "A transfer begins with a clock, and ends with one (REQ-D-SSI-START).")))
    (candidates
      (checked (candidate "which part of a transfer is under way, and its clocks that are left") (present true) (why "Instruction, address, pause, and frames in one direction or in both (REQ-D-SSI-HEADER).")))
    (candidates
      (checked (candidate "how many frames are still to be received") (present true) (why "CTRLR1 says how many in all (REQ-D-SSI-RECEIVE-ONLY).")))
    (candidates
      (checked (candidate "whether the memory was told that it is selected") (present true) (why "The select pin rises when the block is turned off, and nothing else tells the memory (REQ-D-SSI-STOP-EARLY).")))
    (consequence "The model's state is what the registers hold, and these.")))
