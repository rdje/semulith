;; expectations/identity.expected.sexp — reads of `rp2040-sys-lab-v0`, derived from the data sheet by hand (MCU-RP2040.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. Nothing is written.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-sys-lab-v0/expectations/identity.expected.sexp schema/expectations.sexp

(expectations
  (program "what a program reads to know its chip")
  (step (n 1) (insn "a reset")
    (writes (write (reg "chip_id") (value "0x20002927")) (write (reg "platform") (value "0x00000001")) (write (reg "gitref_rp2040") (value "0x00000000")) (write (reg "tbman_platform") (value "0x00000001")))
    (derivation "The first three are choices of the laboratory (REQ-D-SYS-CHIP-VALUE, REQ-D-SYS-PLATFORM-VALUE, REQ-D-SYS-GIT-VALUE). The last one is in the table.")
    (source "Table 350; §2.20.1; Table 352; Table 362")))
