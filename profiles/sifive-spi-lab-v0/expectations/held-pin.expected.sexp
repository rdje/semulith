;; expectations/held-pin.expected.sexp — reads of `sifive-spi-lab-v0`, derived from the manual by hand (MCU-FE310.2,
;; 2026-12-28). A step's insn is the stimulus and its writes are the reads that follow. A block with four pins, without a flash. `sent` is what the last frame drove, with the first bit in bit 7. The device answers 0x01 with its first bit in bit 7, so its last bit is a 1.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-spi-lab-v0/expectations/held-pin.expected.sexp schema/expectations.sexp

(expectations
  (program "two frames, the lowest bit first, while the pin is held")
  (step (n 1) (insn "0 is written to sckdiv, 2 to csid, 2 to csmode, 0x00080004 to fmt, 0x01 and 0x80 to txdata; 18 cycles")
    (writes (write (reg "levels") (value "11")) (write (reg "sent") (value "0x80")) (write (reg "rxdata") (value "0x00000080")))
    (derivation "Half a period is 1 cycle. 3 cycles to the first edge, 15 to the last.")
    (source "§19.4; §19.9; §19.12"))
  (step (n 2) (insn "15 cycles")
    (writes (write (reg "sent") (value "0x80")))
    (derivation "Half a period of rest, and then 15 cycles for the second frame: one cycle before its last edge.")
    (source "§19.8; §19.9"))
  (step (n 3) (insn "1 cycle")
    (writes (write (reg "levels") (value "11")) (write (reg "sent") (value "0x01")))
    (derivation "It is over, and the pin stays.")
    (source "§19.8, Table 73"))
  (step (n 4) (insn "0 is written to csid; 1 cycle")
    (writes (write (reg "levels") (value "15")))
    (derivation "Another pin ends the hold.")
    (source "§19.8")))
