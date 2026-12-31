;; state.sexp — the state of `rp2350-qmi-lab-v0` (MCU-RP2350.2, 2026-12-31).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-qmi-lab-v0/state.sexp schema/state.sexp

(state (profile_id "rp2350-qmi-lab-v0")
  (note "The registers, the two queues, the piece on its way, and the transfer that waits for its next address.")
  (register_family (id "controls") (count 19) (width_bits 32) (ids "DIRECT_CSR, the registers of both windows, and ATRANS0 to ATRANS7") (authority architecture) (source "RP2350 data sheet d126e9e Tables 1294 to 1305")
    (comment "What a program has written.")
    (reset (value "as the tables say") (authority architecture) (source "RP2350 data sheet d126e9e Tables 1294 to 1305") (statement "As the tables say (REQ-D-QMI-RESET).")))
  (register_family (id "transmit_queue") (count 4) (width_bits 21) (ids "DIRECT_TX") (authority architecture) (source "RP2350 data sheet d126e9e Table 1295")
    (comment "The pieces that wait.")
    (reset (value "empty") (authority architecture) (source "RP2350 data sheet d126e9e Table 1295") (statement "Nothing was written yet (REQ-D-QMI-FLAGS-RESET).")))
  (register_family (id "receive_queue") (count 4) (width_bits 16) (ids "DIRECT_RX") (authority architecture) (source "RP2350 data sheet d126e9e Table 1296")
    (comment "What has come.")
    (reset (value "empty") (authority architecture) (source "RP2350 data sheet d126e9e Table 1296") (statement "Nothing has come yet (REQ-D-QMI-FLAGS-RESET).")))
  (register_family (id "piece") (count 1) (width_bits 64) (ids "BUSY") (authority architecture) (source "RP2350 data sheet d126e9e §12.14.5")
    (comment "The piece on its way, and how far it is; then half a clock.")
    (reset (value "none") (authority architecture) (source "RP2350 data sheet d126e9e §12.14.5") (statement "The direct mode is off (REQ-D-QMI-RESET).")))
  (register_family (id "transfer") (count 1) (width_bits 64) (ids "the select pins") (authority architecture) (source "RP2350 data sheet d126e9e §12.14.2.1")
    (comment "Where the last access of a window ended, how long its pin has been low, and how long it stays so.")
    (reset (value "none") (authority architecture) (source "RP2350 data sheet d126e9e §12.14.2.1") (statement "No access was there yet (REQ-D-QMI-CHAIN).")))
  (hidden_state_census
    (question "What must a model hold beside the registers to put every transfer on the lines?")
    (answer "Where the last access ended, and since when.")
    (candidates
      (checked (candidate "where the last access of a window ended, and in which direction it went") (present true) (why "The next one goes on there without a command (REQ-D-QMI-CHAIN).")))
    (candidates
      (checked (candidate "how long the select pin has been low, and when it rises") (present true) (why "Two fields limit it (REQ-D-QMI-CHAIN-TIME, REQ-D-QMI-LIMIT).")))
    (candidates
      (checked (candidate "how far the piece of the direct mode is") (present true) (why "BUSY and the queues follow it (REQ-D-QMI-BUSY).")))
    (candidates
      (checked (candidate "what the memory holds") (present false) (why "It is a part of its own behind the pins.")))
    (consequence "The model's state is what the registers hold, two queues, one piece and one transfer.")))
