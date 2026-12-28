;; expectations/reset.expected.sexp — reads of `sifive-prci-lab-v0`, derived from the manual by hand (MCU-FE310.2,
;; 2026-12-28). A step's insn is the stimulus and its writes are the reads that follow. The sources: trim 16 gives 69 MHz, and each step of the trim 1 MHz; the crystal has 16 MHz.
;; `hfclk` is the frequency in Hz.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-prci-lab-v0/expectations/reset.expected.sexp schema/expectations.sexp

(expectations
  (program "the block after a reset")
  (step (n 1) (insn "a reset")
    (writes (write (reg "hfrosccfg") (value "0xc0100004")) (write (reg "hfxosccfg") (value "0xc0000000")) (write (reg "pllcfg") (value "0x00060df1")) (write (reg "plloutdiv") (value "0x00000100")) (write (reg "hfclk") (value "13800000")))
    (derivation "Divider 4 in bits 0 to 5, trim 16 from bit 16 on, on and ready. The crystal oscillator: on and ready. Bits 18 and 17, pllq 3 from bit 10 on, pllf 31 from bit 4 on, pllr 1. 69 MHz divided by 5, as the text says.")
    (source "§6.3 to §6.6, Tables 9, 10, 11 and 13"))
  (step (n 2) (insn "0xffffffff is written to all four registers")
    (writes (write (reg "hfrosccfg") (value "0xc01f003f")) (write (reg "hfxosccfg") (value "0xc0000000")) (write (reg "pllcfg") (value "0x00070ff7")) (write (reg "plloutdiv") (value "0x00003f3f")) (write (reg "hfclk") (value "16000000")))
    (derivation "The fields that can be written. The PLL is bypassed and selected: the crystal, undivided.")
    (source "Tables 9, 10, 11 and 13; §6.5"))
  (step (n 3) (insn "a reset")
    (writes (write (reg "hfrosccfg") (value "0xc0100004")) (write (reg "hfxosccfg") (value "0xc0000000")) (write (reg "pllcfg") (value "0x00060df1")) (write (reg "plloutdiv") (value "0x00000100")) (write (reg "hfclk") (value "13800000")))
    (derivation "As before.")
    (source "§6.3 to §6.6")))
