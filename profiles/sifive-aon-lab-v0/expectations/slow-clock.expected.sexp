;; expectations/slow-clock.expected.sexp — reads of `sifive-aon-lab-v0`, derived from the manual by hand (MCU-FE310.2,
;; 2026-12-28). A step's insn is the stimulus and its writes are the reads that follow. The sources: trim 16 gives 150 kHz; the pad psdlfaltclksel is not tied low, and there is no clock at the other pad.
;; `lfclk` is the frequency in Hz.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-aon-lab-v0/expectations/slow-clock.expected.sexp schema/expectations.sexp

(expectations
  (program "the slow clock")
  (step (n 1) (insn "power is applied")
    (writes (write (reg "lfrosccfg") (value "0xc0100004")) (write (reg "lfclkmux") (value "0x80000000")) (write (reg "lfclk") (value "30000")))
    (derivation "Trim 16, divided by 5: the 30 kHz of the text. The pad that selects is not low.")
    (source "§6.7, Table 14; §6.8, Table 15"))
  (step (n 2) (insn "0x40100000 is written to lfrosccfg")
    (writes (write (reg "lfrosccfg") (value "0xc0100000")) (write (reg "lfclk") (value "150000")))
    (derivation "Divided by 1.")
    (source "§6.7")))
