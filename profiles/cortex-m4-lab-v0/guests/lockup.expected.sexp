;; lockup.expected.sexp — A fault within the handler of a fault.
;; Worked out from Arm's manuals, before the program ran (ARM-ALL.2, 2026-12-30). `writes` has everything that a step changes.
;; An instruction stands here without `.w`, and with its condition behind it.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/cortex-m4-lab-v0/guests/lockup.expected.sexp schema/expectations.sexp

(expectations
  (program "guests/lockup.s")
  (entry "0x100")
  (instructions 2)
  (step (n 1) (insn "udf #1")
    (writes (write (reg "mem 0x20003ff4") (value "0xffffffff")) (write (reg "mem 0x20003ff8") (value "0x00000100")) (write (reg "mem 0x20003ffc") (value "0x01000000")) (write (reg "msp") (value "0x20003fe0")) (write (reg "lr") (value "0xfffffff9")) (write (reg "ipsr") (value "3")) (write (reg "pc") (value "0x00000104")))
    (derivation "A HardFault.")
    (source "§A7.7.194, §B1.5.14"))
  (step (n 2) (insn "udf #2")
    (writes (write (reg "pc") (value "0x00000104")) (write (reg "state") (value "locked up")))
    (derivation "A second one within its handler: the processor stops, until a reset or an NMI.")
    (source "§B1.5.15")))
