;; expectations/parts.expected.sexp — reads of `nrf52833-nvmc-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. `word` is the word at 0x7f000, which has bits that are 0 at first. Times are in milliseconds, 16,000 cycles each.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-nvmc-lab-v0/expectations/parts.expected.sexp schema/expectations.sexp

(expectations
  (program "an erase in parts")
  (step (n 1) (insn "2 is written to CONFIG, 0x2c to ERASEPAGEPARTIALCFG and 0x7f000 to ERASEPAGEPARTIAL; 47 ms")
    (writes (write (reg "erasepagepartialcfg") (value "0x0000002c")) (write (reg "ready") (value "0x00000000")))
    (derivation "0x2c is 44, and 44 * 1.09 = 47.96.")
    (source "§4.3.8; §4.3.11.1"))
  (step (n 2) (insn "a millisecond")
    (writes (write (reg "ready") (value "0x00000001")))
    (derivation "The part is over.")
    (source "§4.3.8"))
  (step (n 3) (insn "0x7f000 is written to ERASEPAGEPARTIAL; 48 ms")
    (writes (write (reg "ready") (value "0x00000001")) (write (reg "word") (value "0xffffffff")))
    (derivation "44 + 44 = 88 is at least 87.5: the page is erased.")
    (source "§4.3.8")))
