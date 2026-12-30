;; bits.expected.sexp — SBI and CBI change one bit, and no other notices.
;; Worked out by hand from Microchip's manuals, before the program ran (MCU-AVR.1, 2026-12-29). `writes` has everything that a step changes.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/avre-plus-lab-v0/guests/bits.expected.sexp schema/expectations.sexp

(expectations
  (program "guests/bits.s")
  (entry "0x0")
  (instructions 6)
  (step (n 1) (insn "in r16, 0x12")
    (writes (write (reg "r16") (value "0x81")) (write (reg "access") (value "1")) (write (reg "cycles") (value "1")))
    (derivation "Two marks, which a 1 clears.")
    (source "§6.60, C §8.5"))
  (step (n 2) (insn "sbi 0x12, 0")
    (writes (write (reg "data 0x0032") (value "0x80")) (write (reg "access") (value "2")) (write (reg "cycles") (value "2")))
    (derivation "A 1 for bit 0 alone: the other mark stays.")
    (source "§6.95, C §8.5"))
  (step (n 3) (insn "cbi 0x12, 7")
    (writes (write (reg "access") (value "2")) (write (reg "cycles") (value "2")))
    (derivation "A 0 for bit 7 clears no mark.")
    (source "§6.33, C §8.5"))
  (step (n 4) (insn "ldi r17, 0x80")
    (writes (write (reg "r17") (value "0x80")) (write (reg "cycles") (value "1")))
    (derivation "A byte for the whole register.")
    (source "§6.69"))
  (step (n 5) (insn "out 0x12, r17")
    (writes (write (reg "data 0x0032") (value "0x00")) (write (reg "access") (value "1")) (write (reg "cycles") (value "1")))
    (derivation "The 1 in bit 7 clears the second mark.")
    (source "§6.84"))
  (step (n 6) (insn "in r18, 0x12")
    (writes (write (reg "r18") (value "0x00")) (write (reg "access") (value "1")) (write (reg "cycles") (value "1")))
    (derivation "Both are gone.")
    (source "§6.60")))
