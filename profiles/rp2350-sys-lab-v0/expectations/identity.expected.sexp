;; expectations/identity.expected.sexp — reads of `rp2350-sys-lab-v0`, derived from the data sheet by hand (MCU-RP2350.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. The chip has 60 pins, as on the Pico 2. Nothing is written.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-sys-lab-v0/expectations/identity.expected.sexp schema/expectations.sexp

(expectations
  (program "what a program reads to know its chip")
  (step (n 1) (insn "a reset")
    (writes (write (reg "chip_id") (value "0x30004927")) (write (reg "package_sel") (value "0x00000001")) (write (reg "platform") (value "0x00000001")) (write (reg "gitref_rp2350") (value "0x00000000")) (write (reg "tbman_platform") (value "0x00000001")))
    (derivation "The first, the third and the fourth are choices of the laboratory (REQ-D-SYS2-CHIP-VALUE, REQ-D-SYS2-PLATFORM-VALUE, REQ-D-SYS2-GIT-VALUE). The others are in the tables.")
    (source "Table 1307; Table 1308; §12.15.1.1; Table 1310; Table 1319")))
