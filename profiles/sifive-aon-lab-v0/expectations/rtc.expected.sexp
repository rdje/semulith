;; expectations/rtc.expected.sexp — reads of `sifive-aon-lab-v0`, derived from the manual by hand (MCU-FE310.2,
;; 2026-12-28). A step's insn is the stimulus and its writes are the reads that follow. The count is 48 bits.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-aon-lab-v0/expectations/rtc.expected.sexp schema/expectations.sexp

(expectations
  (program "the real-time counter over the border of its two halves, and scaled")
  (step (n 1) (insn "power is applied; 0xfffffffe is written to rtccountlo, 0x00012345 to rtccounthi and 0xffffffff to rtccmp0; 5 cycles")
    (writes (write (reg "rtccountlo") (value "0xfffffffe")) (write (reg "rtccounthi") (value "0x00002345")) (write (reg "rtccfg") (value "0x00000000")))
    (derivation "The upper half has 16 bits. It does not count: rtcenalways is 0.")
    (source "§16.1; §16.2"))
  (step (n 2) (insn "0x1000 is written to rtccfg; 2 cycles")
    (writes (write (reg "rtccountlo") (value "0x00000000")) (write (reg "rtccounthi") (value "0x00002346")) (write (reg "rtcs") (value "0x00000000")) (write (reg "rtccfg") (value "0x00001000")))
    (derivation "A carry. Without a scale rtcs is the low half.")
    (source "§16.1; §16.2"))
  (step (n 3) (insn "0x100f is written to rtccfg and 0x468c0001 to rtccmp0; 32767 cycles")
    (writes (write (reg "rtccountlo") (value "0x00007fff")) (write (reg "rtcs") (value "0x468c0000")) (write (reg "rtccfg") (value "0x0000100f")))
    (derivation "0x234600000000 / 2^15 = 0x468c0000.")
    (source "§16.2; §16.3"))
  (step (n 4) (insn "1 cycle")
    (writes (write (reg "rtccountlo") (value "0x00008000")) (write (reg "rtcs") (value "0x468c0001")) (write (reg "rtccfg") (value "0x1000100f")))
    (derivation "rtcs has reached the compare value.")
    (source "§16.3"))
  (step (n 5) (insn "0x468c0002 is written to rtccmp0")
    (writes (write (reg "rtccfg") (value "0x0000100f")))
    (derivation "A greater value clears the pending bit.")
    (source "§16.3")))
