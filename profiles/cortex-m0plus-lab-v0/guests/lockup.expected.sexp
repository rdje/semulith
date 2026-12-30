;; lockup.expected.sexp — A fault within the handler of a fault.
;; Worked out by hand from Arm's manuals, before the program ran (MCU-RP2040.1, 2026-12-29). `writes` has everything that a step changes.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/cortex-m0plus-lab-v0/guests/lockup.expected.sexp schema/expectations.sexp

(expectations
  (program "guests/lockup.s")
  (entry "0xc0")
  (instructions 2)
  (step (n 1) (insn "udf #1")
    (writes (write (reg "mem 0x20003ff4") (value "0xffffffff")) (write (reg "mem 0x20003ff8") (value "0x000000c0")) (write (reg "mem 0x20003ffc") (value "0x01000000")) (write (reg "msp") (value "0x20003fe0")) (write (reg "lr") (value "0xfffffff9")) (write (reg "ipsr") (value "3")) (write (reg "pc") (value "0x000000c2")))
    (derivation "A HardFault.")
    (source "§A6.7.72, §B1.5.14"))
  (step (n 2) (insn "udf #2")
    (writes (write (reg "pc") (value "0xfffffffe")) (write (reg "state") (value "locked up")))
    (derivation "A second one within its handler: the processor stops, until a reset or an NMI. It seems to stand at 0xFFFFFFFE.")
    (source "§B1.5.15")))
