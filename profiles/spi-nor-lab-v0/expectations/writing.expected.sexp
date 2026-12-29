;; expectations/writing.expected.sexp — reads of `spi-nor-lab-v0`, derived from the data sheet by hand (MCU-FE310.3,
;; 2026-12-29). A step's insn is the stimulus and its writes are the reads that follow. The memory holds 10 32 54 76 from 0x001000 on. `status` is the answer to 05h, and `first` is the byte at 0x001000 as 03h reads it.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/spi-nor-lab-v0/expectations/writing.expected.sexp schema/expectations.sexp

(expectations
  (program "a block is erased, and a page is programmed")
  (step (n 1) (insn "power is applied")
    (writes (write (reg "status") (value "0x00")) (write (reg "first") (value "0x10")))
    (derivation "Writing is disabled, and nothing is in progress.")
    (source "§7.1.2; §8.2.3"))
  (step (n 2) (insn "06")
    (writes (write (reg "status") (value "0x02")))
    (derivation "WEL is bit 1.")
    (source "§8.2.1; §7.1.2"))
  (step (n 3) (insn "20 00 12 34")
    (writes (write (reg "status") (value "0x03")) (write (reg "first") (value "0xff")))
    (derivation "BUSY is bit 0. The read is ignored, and the lines are high.")
    (source "§8.2.15; §7.1.1; §8"))
  (step (n 4) (insn "45 ms")
    (writes (write (reg "status") (value "0x00")) (write (reg "first") (value "0xff")))
    (derivation "0x001234 and 0x001000 are in the same 4 KiB.")
    (source "§9.6; §8.2.15; §7.1.2"))
  (step (n 5) (insn "02 00 10 00 5A")
    (writes (write (reg "status") (value "0x00")) (write (reg "first") (value "0xff")))
    (derivation "Writing is not enabled.")
    (source "§8.2.13"))
  (step (n 6) (insn "06; 02 00 10 FF A1 B2; 0.4 ms")
    (writes (write (reg "status") (value "0x00")) (write (reg "first") (value "0xb2")))
    (derivation "A1 goes to the last byte of the page, and B2 to its first.")
    (source "§8.2.13; §9.6")))
