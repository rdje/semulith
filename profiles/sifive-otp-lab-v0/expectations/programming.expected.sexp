;; expectations/programming.expected.sexp — reads of `sifive-otp-lab-v0`, derived from the manual by hand (MCU-FE310.2,
;; 2026-12-28). A step's insn is the stimulus and its writes are the reads that follow. A memory that nobody has programmed, and a clock of 16 MHz: 20 us are 320 cycles, and 50 us are 800. `word` is the word 5 of the memory, read in the window at 0x14 after the step.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-otp-lab-v0/expectations/programming.expected.sexp schema/expectations.sexp

(expectations
  (program "two bits of a word, by the procedure")
  (step (n 1) (insn "a reset")
    (writes (write (reg "otp_rsctrl") (value "0x00000001")) (write (reg "otp_vrren") (value "0x00000001")) (write (reg "otp_lock") (value "0x00000000")) (write (reg "word") (value "0x00000000")))
    (derivation "It can be read at once, and every bit is 0.")
    (source "§5.1.2; §12; §12.4"))
  (step (n 2) (insn "6 cycles; 1 is written to otp_lock, 4 to otp_mrr, 0 to otp_mpp, 0 to otp_vppen; 320 cycles; 5 is written to otp_a, 0x00000100 to otp_d, 1 to otp_ck; 800 cycles; 0 is written to otp_ck")
    (writes (write (reg "otp_lock") (value "0x00000001")) (write (reg "otp_q") (value "0x00000100")))
    (derivation "Steps 1 to 5 of the procedure. The first 6 cycles are the read before.")
    (source "§12.6"))
  (step (n 3) (insn "the same for 0x00000001 in otp_d, without a new wait for the voltages")
    (writes (write (reg "otp_q") (value "0x00000101")))
    (derivation "Step 5 again: one bit at a time.")
    (source "§12.6"))
  (step (n 4) (insn "a read of the window")
    (writes (write (reg "value") (value "0")))
    (derivation "The lock is still taken.")
    (source "§12.2"))
  (step (n 5) (insn "0 is written to otp_lock")
    (writes (write (reg "otp_lock") (value "0x00000000")) (write (reg "word") (value "0x00000101")))
    (derivation "Step 9.")
    (source "§12.6"))
  (step (n 6) (insn "a reset")
    (writes (write (reg "otp_mrr") (value "0x00000000")) (write (reg "word") (value "0x00000101")))
    (derivation "The memory keeps its bits.")
    (source "§12")))
