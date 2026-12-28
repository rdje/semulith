;; expectations/lock.expected.sexp — reads of `sifive-otp-lab-v0`, derived from the manual by hand (MCU-FE310.2,
;; 2026-12-28). A step's insn is the stimulus and its writes are the reads that follow. A memory whose first word is 0x12345678.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-otp-lab-v0/expectations/lock.expected.sexp schema/expectations.sexp

(expectations
  (program "a program that asks for the lock during a read")
  (step (n 1) (insn "a read of 32 bits at 0 in the window; 5 cycles; 1 is written to otp_lock")
    (writes (write (reg "value") (value "305419896")) (write (reg "otp_lock") (value "0x00000000")))
    (derivation "The read takes 6 cycles.")
    (source "§12.2; §12.4"))
  (step (n 2) (insn "1 cycle; 1 is written to otp_lock")
    (writes (write (reg "otp_lock") (value "0x00000001")))
    (derivation "Now it is over.")
    (source "§12.2, Listing 1"))
  (step (n 3) (insn "a read of 32 bits at 0 in the window")
    (writes (write (reg "value") (value "0")))
    (derivation "It gives 0 at once.")
    (source "§12.2"))
  (step (n 4) (insn "0 is written to otp_lock; a read of 16 bits at 2 in the window")
    (writes (write (reg "value") (value "4660")) (write (reg "otp_lock") (value "0x00000000")))
    (derivation "0x1234.")
    (source "§12.2")))
