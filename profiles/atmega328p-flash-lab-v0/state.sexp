;; state.sexp — the state of `atmega328p-flash-lab-v0` (MCU-AVR.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-flash-lab-v0/state.sexp schema/state.sexp

(state (profile_id "atmega328p-flash-lab-v0")
  (note "The memory, a buffer of a page, the lock bits and fuses, and what is on its way.")
  (register_family (id "memory") (count 16384) (width_bits 16) (ids "the program memory") (authority architecture) (source "ATmega328P data sheet DS40002061A §27.7")
    (comment "The program (REQ-D-FLASH-MAP).")
    (reset (value "the program") (authority architecture) (source "ATmega328P data sheet DS40002061A §27.7") (statement "A board gives it. What is not given is 1.")))
  (register_family (id "buffer") (count 64) (width_bits 17) (ids "the temporary page buffer") (authority architecture) (source "ATmega328P data sheet DS40002061A §27.8.2")
    (comment "The words of the next page, and which of them have been written (REQ-D-FLASH-FILL-ONCE).")
    (reset (value "ones") (authority architecture) (source "ATmega328P data sheet DS40002061A §27.8.2") (statement "As after a reset (REQ-D-FLASH-BUFFER).")))
  (register_family (id "fuses") (count 4) (width_bits 8) (ids "the fuses and the lock bits") (authority architecture) (source "ATmega328P data sheet DS40002061A §28.1; §28.2")
    (comment "What a program may do, and where it begins (REQ-D-FLASH-LOCK-WRITE).")
    (reset (value "as the board gives them") (authority architecture) (source "ATmega328P data sheet DS40002061A §28.1; §28.2") (statement "They stay without a supply.")))
  (register_family (id "spmcsr") (count 1) (width_bits 8) (ids "SPMCSR") (authority architecture) (source "ATmega328P data sheet DS40002061A §27.9.1")
    (comment "The command, the interrupt, and whether the first section is blocked (REQ-D-FLASH-BLOCK).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §27.9.1") (statement "As the table prints it (REQ-D-FLASH-RESET).")))
  (register_family (id "window") (count 1) (width_bits 3) (ids "the timed sequence") (authority architecture) (source "ATmega328P data sheet DS40002061A §27.9.1")
    (comment "The cycles in which SPM has to follow (REQ-D-FLASH-WINDOW).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §27.9.1") (statement "No command has been written.")))
  (register_family (id "work") (count 1) (width_bits 26) (ids "the timer of the writes") (authority architecture) (source "ATmega328P data sheet DS40002061A §27.8.12")
    (comment "What is on its way, for which page, and how long still (REQ-D-FLASH-BUSY).")
    (reset (value "none") (authority architecture) (source "ATmega328P data sheet DS40002061A §27.8.12") (statement "SPMEN is 0.")))
  (hidden_state_census
    (question "What must a model hold so that a boot loader does with it what it does with the chip?")
    (answer "The memory, the buffer, the lock bits, and what is on its way.")
    (candidates
      (checked (candidate "which words of the buffer are written") (present true) (why "Each can be written only once (REQ-D-FLASH-FILL-ONCE).")))
    (candidates
      (checked (candidate "that the first section is blocked") (present true) (why "It stays so after the end of a write until the program opens it (REQ-D-FLASH-OPEN).")))
    (candidates
      (checked (candidate "the bits of a page that are written already") (present false) (why "Nobody can read the page before the end (REQ-D-FLASH-BLOCK).")))
    (candidates
      (checked (candidate "how often each page was written") (present false) (why "The data sheet has a number for the wear, and a program cannot read it.")))
    (consequence "The model's state is the memory, a page in a buffer, a register, four bytes of fuses and lock bits, and one write.")))
