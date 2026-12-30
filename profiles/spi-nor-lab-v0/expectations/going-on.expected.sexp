;; expectations/going-on.expected.sexp — reads of `spi-nor-lab-v0`, derived from the data sheet by hand (MCU-FE310.3,
;; 2026-12-29). A step's insn is the stimulus and its writes are the reads that follow. A memory that can go on reading holds 10 32 54 76 from 0x001000 on. `bytes` is what comes back after the pause, the first byte first.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/spi-nor-lab-v0/expectations/going-on.expected.sexp schema/expectations.sexp

(expectations
  (program "reads without their command")
  (step (n 1) (insn "EB over one line, 00 10 00 A0 over four lines, 4 clocks, and one byte over four lines")
    (writes (write (reg "bytes") (value "0x10")))
    (derivation "A0 are the mode bits, and the next read has no command.")
    (source "§8.2.11, Figure 24a; RP2040 §4.10.3"))
  (step (n 2) (insn "00 10 02 A0 over four lines, 4 clocks, and two bytes over four lines")
    (writes (write (reg "bytes") (value "0x5476")))
    (derivation "The first eight bits are the highest of the address.")
    (source "RP2040 §4.10.3"))
  (step (n 3) (insn "32 clocks with every line high; FF FF over one line; 03 00 10 01 over one line, and one byte")
    (writes (write (reg "bytes") (value "0x32")))
    (derivation "The memory waits for a command again, and it ignores FF.")
    (source "RP2040 §2.8.1.2; §8.2.6")))
