;; expectations/cache.expected.sexp — reads of `nrf52833-nvmc-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. Each step names the addresses from which the processor fetches.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-nvmc-lab-v0/expectations/cache.expected.sexp schema/expectations.sexp

(expectations
  (program "the cache counts")
  (step (n 1) (insn "0x101 is written to ICACHECNF; 0x100")
    (writes (write (reg "icachecnf") (value "0x00000101")) (write (reg "ihit") (value "0x00000000")) (write (reg "imiss") (value "0x00000001")))
    (derivation "The cache was empty.")
    (source "§4.3.9"))
  (step (n 2) (insn "0x100, 0x100")
    (writes (write (reg "ihit") (value "0x00000002")) (write (reg "imiss") (value "0x00000001")))
    (derivation "Now it is there.")
    (source "§4.3.9"))
  (step (n 3) (insn "1 is written to CONFIG; 0x100, 0x100")
    (writes (write (reg "ihit") (value "0x00000002")) (write (reg "imiss") (value "0x00000003")))
    (derivation "The cache is empty and stays so.")
    (source "§4.3.10.3"))
  (step (n 4) (insn "0 is written to CONFIG and to IMISS; 0x100, 0x100")
    (writes (write (reg "ihit") (value "0x00000003")) (write (reg "imiss") (value "0x00000001")))
    (derivation "The first one brings it, and the second one finds it.")
    (source "§4.3.9; §4.3.10.13")))
