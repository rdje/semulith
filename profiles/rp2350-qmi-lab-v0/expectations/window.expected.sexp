;; expectations/window.expected.sexp — reads of `rp2350-qmi-lab-v0`, derived from the data sheet by hand (MCU-RP2350.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. `word` is what the access gives, and `cycles` how many cycles its clocks take. The memory has the bytes 0x11, 0x22, 0x33 and 0x44 at 0x100, and at 0x104 the bytes 4 to 7.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-qmi-lab-v0/expectations/window.expected.sexp schema/expectations.sexp

(expectations
  (program "the same memory, read through its window")
  (step (n 1) (insn "four bytes are read at 0x100")
    (writes (write (reg "word") (value "0x44332211")) (write (reg "cycles") (value "256")) (write (reg "selected") (value "1")))
    (derivation "After a reset: 8 bits of command, 24 of address and 32 of data over one line, and four cycles for each. The pin stays low, for COOLDOWN is 1.")
    (source "§12.14.2; Table 1297"))
  (step (n 2) (insn "four bytes are read at 0x104")
    (writes (write (reg "word") (value "0x07060504")) (write (reg "cycles") (value "128")) (write (reg "selected") (value "1")))
    (derivation "They follow, so the data alone go over the lines.")
    (source "§12.14.2.1"))
  (step (n 3) (insn "66 cycles")
    (writes (write (reg "selected") (value "0")))
    (derivation "64 cycles and half a clock.")
    (source "Table 1297"))
  (step (n 4) (insn "4 is written to M0_TIMING, 0x492a8 to M0_RFMT and 0xa0eb to M0_RCMD, and four bytes are read at 0x100")
    (writes (write (reg "word") (value "0x44332211")) (write (reg "cycles") (value "112")) (write (reg "selected") (value "0")))
    (derivation "The command EBh: 8 clocks for it on one line, and on four lines 6 for the address, 2 for the suffix, 4 of a pause, and 8 for the data. With a COOLDOWN of 0 the pin rises at once.")
    (source "§12.14.2; Table 1298"))
  (step (n 5) (insn "0x482a8 is written to M0_RFMT, and two bytes are read at 0x102")
    (writes (write (reg "word") (value "0x00004433")) (write (reg "cycles") (value "64")))
    (derivation "The suffix 0xa0 has told the memory that the next read has no command. 16 clocks are left.")
    (source "§12.14.2.1, Figure 134"))
  (step (n 6) (insn "0x100492a8 is written to M0_RFMT")
    (writes (write (reg "m0_rfmt") (value "0x100492a8")))
    (derivation "The double rate. Which memory can do it is not the affair of this block.")
    (source "Table 1298")))
