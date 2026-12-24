;; state.sexp — the state of `sifive-test-lab-v0` (P5-BOARD.15, 2026-12-24).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-test-lab-v0/state.sexp schema/state.sexp

(state (profile_id "sifive-test-lab-v0")
  (note "The device has one register to write and nothing to read: every read returns 0.")
  (special_registers
    (register (id "finisher") (width_bits 32) (holds "nothing: a write is a request to the machine, and a read returns 0") (authority execution-environment) (source "QEMU 9c88811b hw/misc/sifive_test.c, sifive_test_read") (reset "0x0") (reset_authority execution-environment)))
  (hidden_state_census
    (question "What must a model hold to give every read of the device and to pass its requests to the machine?")
    (answer "The request that a program has made, until the machine acts on it.")
    (candidates
      (checked (candidate "the request between the write and the machine's stop") (present true) (why "The sources hand it to the machine at once. A model that is asked by its board has to keep it that long (REQ-D-FINISH-STOP).")))
    (candidates
      (checked (candidate "the last value written") (present false) (why "No read returns it.")))
    (candidates
      (checked (candidate "the writes that did nothing") (present false) (why "The sources log them, and no program can see them. The model counts them for its user.")))
    (consequence "The model's state is one request, or none, and one count.")))
