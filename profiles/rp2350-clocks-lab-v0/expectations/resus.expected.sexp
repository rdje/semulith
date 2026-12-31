;; expectations/resus.expected.sexp — reads of `rp2350-clocks-lab-v0`, derived from the data sheet by hand (MCU-RP2350.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. It begins with the reference clock at 12 MHz from the crystal, the system clock at 150 MHz from its PLL, and INTE set.
;; The names of clocks stand for their frequency in Hz, and 0 for a clock that stands.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-clocks-lab-v0/expectations/resus.expected.sexp schema/expectations.sexp

(expectations
  (program "a system clock that stops, and is revived")
  (step (n 1) (insn "0x106 is written to CLK_SYS_RESUS_CTRL")
    (writes (write (reg "clk_sys_resus_ctrl") (value "0x00000106")) (write (reg "clk_sys_resus_status") (value "0x00000000")) (write (reg "clk_sys") (value "150000000")) (write (reg "ints") (value "0x00000000")))
    (derivation "Enabled, with a time of 6 cycles of the reference clock.")
    (source "Table 577"))
  (step (n 2) (insn "the PLL of the system stops")
    (writes (write (reg "clk_sys") (value "0")) (write (reg "clk_ref") (value "12000000")))
    (derivation "The system clock stands.")
    (source "§8.1.5"))
  (step (n 3) (insn "5 cycles of the reference clock pass")
    (writes (write (reg "clk_sys_resus_status") (value "0x00000000")) (write (reg "clk_sys") (value "0")))
    (derivation "The time is not over.")
    (source "§8.1.5; Table 577"))
  (step (n 4) (insn "1 cycle passes")
    (writes (write (reg "clk_sys_resus_status") (value "0x00000001")) (write (reg "clk_sys") (value "12000000")) (write (reg "clk_sys_selected") (value "0x00000002")) (write (reg "ints") (value "0x00000001")))
    (derivation "No edge in 6 cycles: the reference clock drives the system clock. SELECTED still shows the choice in SRC, by the choice of the laboratory (REQ-D-CLOCKS2-RESUS-SELECTED).")
    (source "§8.1.5; Tables 578 and 596"))
  (step (n 5) (insn "1 is written to CLK_SYS_CTRL at + 0x3000, and 2 cycles pass")
    (writes (write (reg "clk_sys_selected") (value "0x00000001")) (write (reg "clk_sys") (value "12000000")) (write (reg "clk_sys_resus_status") (value "0x00000001")))
    (derivation "The program repairs its choice. The revival lasts until it is cleared.")
    (source "§8.1.5; Table 559"))
  (step (n 6) (insn "0x10000 is written to CLK_SYS_RESUS_CTRL at + 0x2000")
    (writes (write (reg "clk_sys_resus_ctrl") (value "0x00010106")) (write (reg "clk_sys_resus_status") (value "0x00000000")) (write (reg "clk_sys") (value "12000000")) (write (reg "ints") (value "0x00000000")))
    (derivation "CLEAR. The system clock runs from the reference clock because the program chose it.")
    (source "§8.1.5; Table 577"))
  (step (n 7) (insn "0x10000 is written to CLK_SYS_RESUS_CTRL at + 0x3000")
    (writes (write (reg "clk_sys_resus_ctrl") (value "0x00000106")) (write (reg "clk_sys_resus_status") (value "0x00000000")) (write (reg "clk_sys") (value "12000000")))
    (derivation "It is armed again.")
    (source "Table 577")))
