;; state.sexp — the state of `avre-plus-lab-v0` (MCU-AVR.1, 2026-12-29).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/avre-plus-lab-v0/state.sexp schema/state.sexp

(state (profile_id "avre-plus-lab-v0")
  (note "The processor alone. The registers X, Y and Z are pairs of the 32 registers. The registers of the devices belong to the chip, but for the stack pointer and the status register, which have addresses among them.")
  (register_family (id "registers") (count 32) (width_bits 8) (ids "r0..r31") (authority architecture) (source "DS40002061A §7.4")
    (reset (value "not said by the manuals; 0 here") (authority laboratory) (source "DS40002061A §7.4") (statement "D-RESET-REGISTERS: the 32 registers are 0 when the processor begins, and a later reset leaves them.")))
  (special_registers (register (id "sp") (width_bits 16) (holds "the stack pointer: the address of the next byte that a PUSH writes") (authority architecture) (source "DS40002061A §7.5") (reset "0x08FF, the last byte of the data") (reset_authority architecture)))
  (special_registers (register (id "pc") (width_bits 14) (holds "the address of the instruction that runs, in words") (authority architecture) (source "DS40002061A §8.2") (reset "0; the chip can name another word") (reset_authority architecture)))
  (special_registers (register (id "sreg") (width_bits 8) (holds "the flags I, T, H, S, V, N, Z and C, from bit 7 down") (authority architecture) (source "DS40002061A §7.3.1") (reset "0") (reset_authority architecture)))
  (special_registers (register (id "hold") (width_bits 1) (holds "one instruction more before an interrupt") (authority architecture) (source "DS40002061A §7.7") (reset "0") (reset_authority architecture)))
  (special_registers (register (id "asleep") (width_bits 1) (holds "the processor sleeps") (authority architecture) (source "DS40002061A §10.1") (reset "0") (reset_authority architecture)))
  (special_registers (register (id "stopped") (width_bits 1) (holds "a debugger has the processor; never, without one") (authority architecture) (source "DS40002198B §6.13") (reset "0") (reset_authority laboratory)))
  (memory_spaces (space (id "data") (word_bits 8) (authority architecture) (source "DS40002061A §8.3")))
  (memory_spaces (space (id "program") (word_bits 16) (authority architecture) (source "DS40002061A §8.2")))
  (hidden_state_census
    (question "Is there any state, not listed above, that can influence a later step?")
    (answer "No. Two things that no instruction can read are listed above, and the rest does not exist in the model.")
    (candidates (checked (candidate "that the last instruction was SEI or RETI") (present true) (why "declared as `hold`: it decides whether an interrupt can begin")))
    (candidates (checked (candidate "that the processor sleeps") (present true) (why "declared as `asleep`: no instruction reads it")))
    (candidates (checked (candidate "an instruction that was read ahead") (present false) (why "D-FETCH: an instruction is read when it runs")))
    (candidates (checked (candidate "an instruction that was interrupted") (present false) (why "an interrupt begins only between two instructions (D-INTERRUPT)")))
    (candidates (checked (candidate "a store that has not reached memory") (present false) (why "every store ends within its step")))
    (candidates (checked (candidate "which interrupts wait") (present false) (why "the devices of the chip keep their own marks; the processor asks for the most urgent one when it could begin")))
    (candidates (checked (candidate "the counts of cycles and of undefined results") (present false) (why "they are there for the owner, and no step depends on them")))
    (consequence "Two runs of a guest from a reset are the same, step by step. A snapshot of the processor has to hold every row of this file.")))
