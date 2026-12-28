;; expectations/read-times.expected.sexp — reads of `sifive-otp-lab-v0`, derived from the manual by hand (MCU-FE310.2,
;; 2026-12-28). A step's insn is the stimulus and its writes are the reads that follow. A memory that nobody has programmed. `cycles` is the length of a read.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-otp-lab-v0/expectations/read-times.expected.sexp schema/expectations.sexp

(expectations
  (program "the cycles that a read takes")
  (step (n 1) (insn "a reset")
    (writes (write (reg "cycles") (value "6")))
    (derivation "Three phases of 2 cycles.")
    (source "§12.4, Table 35"))
  (step (n 2) (insn "0x0000000b is written to otp_rsctrl")
    (writes (write (reg "cycles") (value "40")))
    (derivation "scale is 3 and tas is set: 24 + 8 + 8.")
    (source "§12.4, Table 35"))
  (step (n 3) (insn "0x00000014 is written to otp_rsctrl")
    (writes (write (reg "cycles") (value "80")))
    (derivation "scale is 4 and trp is set: 16 + 48 + 16.")
    (source "§12.4, Table 35"))
  (step (n 4) (insn "0x0000003f is written to otp_rsctrl")
    (writes (write (reg "cycles") (value "1152")))
    (derivation "scale is 7 and all are set: three times 384.")
    (source "§12.4, Table 35")))
