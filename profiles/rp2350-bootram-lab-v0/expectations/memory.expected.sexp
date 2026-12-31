;; expectations/memory.expected.sexp — reads of `rp2350-bootram-lab-v0`, derived from the data sheet by hand (MCU-RP2350.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. `word_0` and `word_3fc` are the first and the last word of the memory.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-bootram-lab-v0/expectations/memory.expected.sexp schema/expectations.sexp

(expectations
  (program "the memory and the bits that stay set")
  (step (n 1) (insn "0x12345678 is written to 0x000, and 0x9abcdef0 to 0x3fc")
    (writes (write (reg "word_0") (value "0x12345678")) (write (reg "word_3fc") (value "0x9abcdef0")))
    (derivation "It holds both.")
    (source "§4.3"))
  (step (n 2) (insn "0xf is written at 0x000 + 0x2000, and 0xf0000000 at 0x3fc + 0x3000")
    (writes (write (reg "word_0") (value "0x1234567f")) (write (reg "word_3fc") (value "0x0abcdef0")))
    (derivation "Four bits are set in the first word, and four are cleared in the last one.")
    (source "§4.3; §2.1.3"))
  (step (n 3) (insn "0x5 is written to WRITE_ONCE0, and then 0x2")
    (writes (write (reg "write_once0") (value "0x00000007")))
    (derivation "The second write adds a bit.")
    (source "Table 436"))
  (step (n 4) (insn "0x7 is written to WRITE_ONCE0 at + 0x3000, and 0 to it")
    (writes (write (reg "write_once0") (value "0x00000007")) (write (reg "write_once1") (value "0x00000000")))
    (derivation "Nothing but a reset clears one.")
    (source "Table 436"))
  (step (n 5) (insn "a reset")
    (writes (write (reg "write_once0") (value "0x00000000")) (write (reg "bootlock_stat") (value "0x000000ff")) (write (reg "word_0") (value "0x1234567f")))
    (derivation "The bits are cleared. That the memory stays is the choice of the laboratory (REQ-D-BOOTRAM-MEMORY-START).")
    (source "§4.3.1; Tables 436 and 437")))
