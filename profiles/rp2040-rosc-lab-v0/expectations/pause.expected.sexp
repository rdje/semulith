;; expectations/pause.expected.sexp — reads of `rp2040-rosc-lab-v0`, derived from the data sheet by hand (MCU-RP2040.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. The ring has 104 MHz. Each step stores one word, lets the clock run, or is an interrupt.
;; `output` is the frequency of the clock in Hz, and 0 where it stands.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-rosc-lab-v0/expectations/pause.expected.sexp schema/expectations.sexp

(expectations
  (program "the counter, a pause, a stop and a reset")
  (step (n 1) (insn "0x1C8 is written to COUNT")
    (writes (write (reg "count") (value "0x000000c8")))
    (derivation "Eight bits: 200.")
    (source "Table 273"))
  (step (n 2) (insn "100 cycles pass")
    (writes (write (reg "count") (value "0x00000064")))
    (derivation "100 are left. The cycles are those of the divided clock, by the choice of the laboratory (REQ-D-ROSC-COUNT-RATE).")
    (source "§2.17.6"))
  (step (n 3) (insn "0x636F6D61 is written to DORMANT")
    (writes (write (reg "dormant") (value "0x636f6d61")) (write (reg "status") (value "0x00001000")) (write (reg "output") (value "0")))
    (derivation "It stands. It stays enabled, by the choice of the laboratory (REQ-D-ROSC-ENABLED-PAUSED).")
    (source "Table 268 and 271"))
  (step (n 4) (insn "the time of 100 cycles passes")
    (writes (write (reg "count") (value "0x00000064")))
    (derivation "There is no clock (REQ-D-ROSC-COUNT-STOPPED).")
    (source "§2.17.6; §2.17.7"))
  (step (n 5) (insn "an interrupt")
    (writes (write (reg "dormant") (value "0x77616b65")) (write (reg "status") (value "0x80011000")) (write (reg "output") (value "6500000")) (write (reg "count") (value "0x00000064")))
    (derivation "It runs again at the same frequency.")
    (source "§2.17.2; §2.17.7"))
  (step (n 6) (insn "0x00D1EFA4 is written to CTRL")
    (writes (write (reg "ctrl") (value "0x00d1efa4")) (write (reg "status") (value "0x00000000")) (write (reg "output") (value "0")))
    (derivation "It is off.")
    (source "Table 265 and 271"))
  (step (n 7) (insn "the power-on state machine resets the block")
    (writes (write (reg "ctrl") (value "0x00fabaa0")) (write (reg "status") (value "0x80011000")) (write (reg "output") (value "6500000")) (write (reg "count") (value "0x00000000")))
    (derivation "As after the power-up.")
    (source "Tables 265 to 273")))
