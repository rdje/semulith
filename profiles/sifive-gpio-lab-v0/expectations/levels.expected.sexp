;; expectations/levels.expected.sexp — reads of `sifive-gpio-lab-v0`, derived from the manual by hand (MCU-FE310.2,
;; 2026-12-28). A step's insn is the stimulus and its writes are the reads that follow. Nothing is connected to the pins unless a step says so. `pins` are the levels that the chip drives, and `driven` the pins it drives.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-gpio-lab-v0/expectations/levels.expected.sexp schema/expectations.sexp

(expectations
  (program "a pin as an output, as an input, pulled up and inverted")
  (step (n 1) (insn "a reset")
    (writes (write (reg "input_val") (value "0x00000000")) (write (reg "output_en") (value "0x00000000")) (write (reg "rise_ip") (value "0x00000000")) (write (reg "high_ip") (value "0x00000000")) (write (reg "low_ip") (value "0xffffffff")) (write (reg "driven") (value "0x00000000")) (write (reg "interrupts") (value "0x00000000")))
    (derivation "All registers are 0. No input is enabled, so every value is 0, and a value of 0 sets low_ip.")
    (source "§17.2, Table 52; Figure 9"))
  (step (n 2) (insn "0x00280000 is written to output_val")
    (writes (write (reg "output_val") (value "0x00280000")) (write (reg "driven") (value "0x00000000")) (write (reg "pins") (value "0x00000000")))
    (derivation "It reads what was written, and no pin is an output.")
    (source "§17.3"))
  (step (n 3) (insn "0x00680000 is written to output_en")
    (writes (write (reg "driven") (value "0x00680000")) (write (reg "pins") (value "0x00280000")) (write (reg "input_val") (value "0x00000000")))
    (derivation "Pins 19, 21 and 22 are driven, 19 and 21 high. None is let in.")
    (source "§17.3"))
  (step (n 4) (insn "0x00200000 is written to out_xor")
    (writes (write (reg "output_val") (value "0x00280000")) (write (reg "pins") (value "0x00080000")))
    (derivation "Pin 21 is inverted. The register keeps its value.")
    (source "§17.7"))
  (step (n 5) (insn "0x00080001 is written to input_en")
    (writes (write (reg "input_val") (value "0x00080000")) (write (reg "rise_ip") (value "0x00080000")) (write (reg "high_ip") (value "0x00080000")))
    (derivation "Pin 19 is let in, and has the level that the chip itself drives. Pin 0 floats: 0 is the choice of the laboratory.")
    (source "§17.3; Figure 9"))
  (step (n 6) (insn "0x00000001 is written to pue")
    (writes (write (reg "input_val") (value "0x00080001")) (write (reg "rise_ip") (value "0x00080001")) (write (reg "high_ip") (value "0x00080001")))
    (derivation "Pin 0 is pulled up.")
    (source "§17.5")))
