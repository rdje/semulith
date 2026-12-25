;; state.sexp — the state of `tl16c550c-lab-v0` (P5-BOARD.15, 2026-12-24).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/tl16c550c-lab-v0/state.sexp schema/state.sexp

(state (profile_id "tl16c550c-lab-v0")
  (note "The twelve registers of SLLS177I Table 7-3, the two 16-byte FIFOs, and the state behind them that a register read can show. A reset value that the data sheet does not give is recorded as unspecified.")
  (special_registers
    (register (id "rbr") (width_bits 8) (holds "read, DLAB clear: the oldest character received") (authority architecture) (source "SLLS177I §7.7.12; Table 7-3") (reset "unspecified: a master reset has no effect on it, and no power-on value is given (REQ-D-16550-RESET-KEEPS)") (reset_authority architecture)))
  (special_registers
    (register (id "thr") (width_bits 8) (holds "write, DLAB clear: the next character to send") (authority architecture) (source "SLLS177I §7.7.14; Table 7-3") (reset "unspecified: a master reset has no effect on it, and no power-on value is given (REQ-D-16550-RESET-KEEPS)") (reset_authority architecture)))
  (special_registers
    (register (id "ier") (width_bits 8) (holds "ERBI, ETBEI, ELSI and EDSSI in bits 0 to 3; bits 4 to 7 are always 0") (authority architecture) (source "SLLS177I §7.7.5") (reset "0x00") (reset_authority architecture)))
  (special_registers
    (register (id "iir") (width_bits 8) (holds "read: bit 0 clear while an interrupt is pending, its kind in bits 3 to 1, the FIFO enable twice in bits 7 and 6") (authority architecture) (source "SLLS177I §7.7.6, Table 7-5") (reset "0x01") (reset_authority architecture)))
  (special_registers
    (register (id "fcr") (width_bits 8) (holds "write: the FIFO enable, the two self-clearing resets, the DMA mode and the trigger level") (authority architecture) (source "SLLS177I §7.7.2, Table 7-4") (reset "0x00") (reset_authority architecture)))
  (special_registers
    (register (id "lcr") (width_bits 8) (holds "the format of a character, the break control and, in bit 7, the divisor latch access bit") (authority architecture) (source "SLLS177I §7.7.7") (reset "0x00") (reset_authority architecture)))
  (special_registers
    (register (id "mcr") (width_bits 8) (holds "DTR, RTS, OUT1, OUT2, the loop-back and the autoflow enable; bits 6 and 7 are always 0") (authority architecture) (source "SLLS177I §7.7.9") (reset "0x00") (reset_authority architecture)))
  (special_registers
    (register (id "lsr") (width_bits 8) (holds "data ready, four errors, the two transmitter-empty bits and the FIFO error") (authority architecture) (source "SLLS177I §7.7.8") (reset "0x60") (reset_authority architecture)))
  (special_registers
    (register (id "msr") (width_bits 8) (holds "four changes in bits 0 to 3, four input levels in bits 4 to 7") (authority architecture) (source "SLLS177I §7.7.10") (reset "bits 0 to 3 are 0; bits 4 to 7 are the inputs") (reset_authority architecture)))
  (special_registers
    (register (id "scr") (width_bits 8) (holds "a byte for the program's own use") (authority architecture) (source "SLLS177I §7.7.13") (reset "unspecified: a master reset has no effect on it, and no power-on value is given (REQ-D-16550-RESET-KEEPS)") (reset_authority architecture)))
  (special_registers
    (register (id "dll") (width_bits 8) (holds "DLAB set: the divisor's low byte") (authority architecture) (source "SLLS177I §7.7.11") (reset "unspecified: a master reset has no effect on it, and no power-on value is given (REQ-D-16550-RESET-KEEPS)") (reset_authority architecture)))
  (special_registers
    (register (id "dlm") (width_bits 8) (holds "DLAB set: the divisor's high byte") (authority architecture) (source "SLLS177I §7.7.11") (reset "unspecified: a master reset has no effect on it, and no power-on value is given (REQ-D-16550-RESET-KEEPS)") (reset_authority architecture)))
  (register_family (id "tx_fifo") (count 16) (width_bits 8) (ids "tx_fifo[0..15]") (authority architecture) (source "SLLS177I §7.7.14, §7.7.2")
    (comment "THRE says that it is empty; no register says how full it is.")
    (reset (value "empty") (authority architecture) (source "SLLS177I Table 7-2") (statement "Master reset, a set FCR bit 2 and a change of FCR bit 0 each clear the transmitter FIFO.")))
  (register_family (id "rx_fifo") (count 16) (width_bits 11) (ids "rx_fifo[0..15]") (authority architecture) (source "SLLS177I §7.7.12, §7.7.8")
    (comment "each place holds a character and its three error marks (PE, FE, BI), shown by LSR when the character is the oldest.")
    (reset (value "empty") (authority architecture) (source "SLLS177I Table 7-2") (statement "Master reset, a set FCR bit 1 and a change of FCR bit 0 each clear the receiver FIFO.")))
  (hidden_state_census
    (question "What must a model hold beside the twelve registers to give every register read of the TL16C550C, and what does the part hold that no read can show?")
    (answer "The two FIFOs with their error marks and occupancies, the shift register's occupancy, and five marks: overrun, transmitter interrupt pending, time-out, the modem inputs as last seen, and a line that has not marked since a break. The baud counter shows in no register either; it decides when a character ends.")
    (candidates
      (checked (candidate "the two FIFOs, with their occupancies") (present true) (why "RBR returns the characters in order; THRE, DR and the trigger level depend on how many there are.")))
    (candidates
      (checked (candidate "the error marks beside each received character") (present true) (why "LSR bits 2 to 4 show those of the oldest character, and bit 7 says whether any is left.")))
    (candidates
      (checked (candidate "the overrun mark") (present true) (why "LSR bit 1, set at once and cleared by a read of LSR.")))
    (candidates
      (checked (candidate "the transmitter shift register: the character, and how far it has come") (present true) (why "TEMT is clear while it holds a character, in loop-back that character arrives in the receiver, and the next one begins when it has left. A start bit that is due counts here too.")))
    (candidates
      (checked (candidate "the pending mark of the transmitter interrupt, and the time until it is set") (present true) (why "A read of IIR clears it while THRE stays set, so THRE cannot stand for it. It is set some time after THRE.")))
    (candidates
      (checked (candidate "whether two characters have been in the transmitter FIFO at once, and whether FCR bit 0 has changed") (present true) (why "Both decide how long the transmitter interrupt waits, and are asked when the FIFO becomes empty.")))
    (candidates
      (checked (candidate "the time-out count and its mark") (present true) (why "IIR reports the time-out. The count begins anew with each arrival and each read.")))
    (candidates
      (checked (candidate "whether auto-RTS holds RTS inactive") (present true) (why "Between its level and an empty FIFO the output depends on what came before: the same characters wait, and RTS differs.")))
    (candidates
      (checked (candidate "the four modem inputs as last seen") (present true) (why "MSR bits 0 to 3 are changes since the last read, so the earlier levels have to be kept.")))
    (candidates
      (checked (candidate "the baud counter") (present true) (why "No register reads it. The time a character takes hangs on it, and a load of either latch begins it anew.")))
    (candidates
      (checked (candidate "the receiver's sampling state") (present true) (why "The bits sampled so far, the time since the start bit, and whether the line has spaced all the time. After a break it waits until the line has marked.")))
    (consequence "The model's state is this list. A register that needs more changes the census first.")))
