;; state.sexp — the state of `riscv-plic-lab-v0` (P7-COMPUTER.2, 2026-12-24).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/riscv-plic-lab-v0/state.sexp schema/state.sexp

(state (profile_id "riscv-plic-lab-v0")
  (note "The greatest block that the map has room for. A board states how much of it there is (REQ-D-PLIC-SOURCES, REQ-D-PLIC-CONTEXTS).")
  (register_family (id "priority") (count 1023) (width_bits 32) (ids "priority[1..1023]") (authority architecture) (source "RISC-V PLIC 1.0.0 §4")
    (comment "One for each source. Which bits can be written is the implementation's choice.")
    (reset (value "unspecified") (authority architecture) (source "RISC-V PLIC 1.0.0") (statement "The specification says nothing of a reset (REQ-D-PLIC-RESET).")))
  (register_family (id "pending") (count 1023) (width_bits 1) (ids "pending[1..1023]") (authority architecture) (source "RISC-V PLIC 1.0.0 §5")
    (comment "One for each source, 32 to a word. A claim clears one.")
    (reset (value "unspecified") (authority architecture) (source "RISC-V PLIC 1.0.0") (statement "The specification says nothing of a reset (REQ-D-PLIC-RESET).")))
  (register_family (id "enable") (count 15872) (width_bits 1023) (ids "enable[0..15871]") (authority architecture) (source "RISC-V PLIC 1.0.0 §6")
    (comment "For each context one bit for each source.")
    (reset (value "unspecified") (authority architecture) (source "RISC-V PLIC 1.0.0") (statement "The specification says nothing of a reset (REQ-D-PLIC-RESET).")))
  (register_family (id "threshold") (count 15872) (width_bits 32) (ids "threshold[0..15871]") (authority architecture) (source "RISC-V PLIC 1.0.0 §7")
    (comment "One for each context. Which bits can be written is the implementation's choice.")
    (reset (value "unspecified") (authority architecture) (source "RISC-V PLIC 1.0.0") (statement "The specification says nothing of a reset (REQ-D-PLIC-RESET).")))
  (hidden_state_census
    (question "What must a model hold beside the registers to give every read of the block and the notification of each context?")
    (answer "For each source, whether its gateway waits for a completion, and the level of its line.")
    (candidates
      (checked (candidate "whether a gateway waits for a completion") (present true) (why "After a claim the pending bit is clear and the level may still be on. Only this keeps a second request back, and no register shows it.")))
    (candidates
      (checked (candidate "the level of each source's line") (present true) (why "A completion asks for it: a level that is still on makes a new request. No register shows the line itself.")))
    (candidates
      (checked (candidate "which context claimed a source") (present false) (why "The block does not check it: a completion counts from any context for which the source is enabled.")))
    (candidates
      (checked (candidate "the notification of each context") (present false) (why "It is a function of the pending bits, the enable bits, the priorities and the threshold.")))
    (candidates
      (checked (candidate "the edges counted by a gateway") (present false) (why "An implementation may ignore them (REQ-D-PLIC-REQUEST-EDGE), and a board with level-sensitive sources has none.")))
    (consequence "The model's state is the registers and two bits for each source.")))
