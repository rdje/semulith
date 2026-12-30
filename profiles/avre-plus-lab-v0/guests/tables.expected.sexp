;; tables.expected.sexp — Bytes from the program memory.
;; Worked out by hand from Microchip's manuals, before the program ran (MCU-AVR.1, 2026-12-29). `writes` has everything that a step changes.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/avre-plus-lab-v0/guests/tables.expected.sexp schema/expectations.sexp

(expectations
  (program "guests/tables.s")
  (entry "0x0")
  (instructions 6)
  (step (n 1) (insn "ldi r30, lo8(table)")
    (writes (write (reg "r30") (value "0xfe")) (write (reg "cycles") (value "1")))
    (derivation "Z gets the address of a table. For LPM it counts bytes.")
    (source "§6.72"))
  (step (n 2) (insn "ldi r31, hi8(table)")
    (writes (write (reg "r31") (value "0x01")) (write (reg "cycles") (value "1")))
    (derivation "Its upper half.")
    (source "§6.72"))
  (step (n 3) (insn "lpm")
    (writes (write (reg "r0") (value "0x34")) (write (reg "cycles") (value "3")))
    (derivation "An even address: the lower byte of the word. This form has r0.")
    (source "§6.72"))
  (step (n 4) (insn "lpm r16, Z+")
    (writes (write (reg "r16") (value "0x34")) (write (reg "r30") (value "0xff")) (write (reg "r31") (value "0x01")) (write (reg "cycles") (value "3")))
    (derivation "Z moves afterwards.")
    (source "§6.72"))
  (step (n 5) (insn "lpm r17, Z")
    (writes (write (reg "r17") (value "0x12")) (write (reg "cycles") (value "3")))
    (derivation "An odd address: the upper byte.")
    (source "§6.72"))
  (step (n 6) (insn "lpm r30, Z+")
    (writes (write (reg "r30") (value "0x00")) (write (reg "r31") (value "0x02")) (write (reg "undefined") (value "1")) (write (reg "cycles") (value "3")))
    (derivation "The manual calls the result undefined. In the order of its operation the byte goes to r30 first, and then Z becomes its old value + 1.")
    (source "§6.72")))
