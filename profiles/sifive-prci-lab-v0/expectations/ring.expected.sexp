;; expectations/ring.expected.sexp — reads of `sifive-prci-lab-v0`, derived from the manual by hand (MCU-FE310.2,
;; 2026-12-28). A step's insn is the stimulus and its writes are the reads that follow. The sources: trim 16 gives 69 MHz, and each step of the trim 1 MHz; the crystal has 16 MHz.
;; `hfclk` is the frequency in Hz.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-prci-lab-v0/expectations/ring.expected.sexp schema/expectations.sexp

(expectations
  (program "the divider and the trim of the ring oscillator")
  (step (n 1) (insn "0x40100000 is written to hfrosccfg")
    (writes (write (reg "hfrosccfg") (value "0xc0100000")) (write (reg "hfclk") (value "69000000")))
    (derivation "Divided by 1.")
    (source "§6.3"))
  (step (n 2) (insn "0x4013003f is written to hfrosccfg")
    (writes (write (reg "hfrosccfg") (value "0xc013003f")) (write (reg "hfclk") (value "1125000")))
    (derivation "Trim 19 gives 72 MHz here, and divided by 64 the 1.125 MHz of the text.")
    (source "§6.3"))
  (step (n 3) (insn "0x00050000 is written to pllcfg")
    (writes (write (reg "pllcfg") (value "0x00050000")) (write (reg "hfclk") (value "1125000")))
    (derivation "The PLL bypassed, from the ring behind its divider, and selected; plloutdiv lets it pass.")
    (source "§6.5, Figure 2")))
