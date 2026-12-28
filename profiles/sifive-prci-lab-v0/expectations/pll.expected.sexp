;; expectations/pll.expected.sexp — reads of `sifive-prci-lab-v0`, derived from the manual by hand (MCU-FE310.2,
;; 2026-12-28). A step's insn is the stimulus and its writes are the reads that follow. The sources: trim 16 gives 69 MHz, and each step of the trim 1 MHz; the crystal has 16 MHz.
;; `hfclk` is the frequency in Hz.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-prci-lab-v0/expectations/pll.expected.sexp schema/expectations.sexp

(expectations
  (program "from the ring to the PLL and back, as a start of the HiFive1 does it")
  (step (n 1) (insn "a reset; 0x00020671 is written to pllcfg")
    (writes (write (reg "pllcfg") (value "0x80020671")) (write (reg "hfclk") (value "13800000")))
    (derivation "pllr 1, pllf 39 (0x27 from bit 4 on), pllq 1, from the crystal, not bypassed: 16 / 2 = 8 MHz, times 80 is 640 MHz, by 2 is 320 MHz. It locks. The ring still drives the core.")
    (source "§6.5, Table 12"))
  (step (n 2) (insn "0x00030671 is written to pllcfg")
    (writes (write (reg "pllcfg") (value "0x80030671")) (write (reg "hfclk") (value "320000000")))
    (derivation "Selected.")
    (source "§6.5"))
  (step (n 3) (insn "0x0000000 is written to plloutdiv")
    (writes (write (reg "plloutdiv") (value "0x00000000")) (write (reg "hfclk") (value "160000000")))
    (derivation "Not undivided, and the ratio is 2 × (0 + 1).")
    (source "§6.6"))
  (step (n 4) (insn "0x00000003 is written to plloutdiv")
    (writes (write (reg "plloutdiv") (value "0x00000003")) (write (reg "hfclk") (value "40000000")))
    (derivation "2 × (3 + 1) = 8.")
    (source "§6.6"))
  (step (n 5) (insn "0x00070df1 is written to pllcfg")
    (writes (write (reg "pllcfg") (value "0x00070df1")) (write (reg "hfclk") (value "2000000")))
    (derivation "Bypassed: the crystal itself, still divided by 8. A PLL that is off has not locked.")
    (source "§6.5; §6.6"))
  (step (n 6) (insn "0x00000000 is written to pllcfg")
    (writes (write (reg "pllcfg") (value "0x00000000")) (write (reg "hfclk") (value "13800000")))
    (derivation "pllq 0 is not supported, so this PLL does not lock. The ring drives the core again.")
    (source "§6.5")))
