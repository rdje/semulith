;; expectations/reading.expected.sexp — reads of `spi-nor-lab-v0`, derived from the data sheet by hand (MCU-FE310.3,
;; 2026-12-29). A step's insn is the stimulus and its writes are the reads that follow. The memory holds 10 32 54 76 from 0x001000 on, and is erased elsewhere. `bytes` is what comes back after the pause, the first byte first.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/spi-nor-lab-v0/expectations/reading.expected.sexp schema/expectations.sexp

(expectations
  (program "four ways to read the same bytes")
  (step (n 1) (insn "03 00 10 00 over one line, and four bytes")
    (writes (write (reg "bytes") (value "0x10325476")))
    (derivation "The address comes first with its highest byte.")
    (source "§8.2.6"))
  (step (n 2) (insn "0B 00 10 01 over one line, 8 clocks, and two bytes")
    (writes (write (reg "bytes") (value "0x3254")))
    (derivation "A pause of 8 clocks.")
    (source "§8.2.7"))
  (step (n 3) (insn "3B 00 10 03 over one line, 8 clocks, and two bytes over two lines")
    (writes (write (reg "bytes") (value "0x76ff")))
    (derivation "The last of the four, and an erased one.")
    (source "§8.2.8"))
  (step (n 4) (insn "BB over one line, 00 10 02 F0 over two lines, and two bytes over two lines")
    (writes (write (reg "bytes") (value "0x5476")))
    (derivation "F0 are the mode bits.")
    (source "§8.2.10, Figure 22a"))
  (step (n 5) (insn "EB over one line, 00 10 00 F0 over four lines, 4 clocks, and one byte over four lines")
    (writes (write (reg "bytes") (value "0x10")))
    (derivation "F0 are the mode bits, and a pause of 4 clocks follows.")
    (source "§8.2.11, Figure 24a")))
