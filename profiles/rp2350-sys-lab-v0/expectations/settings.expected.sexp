;; expectations/settings.expected.sexp — reads of `rp2350-sys-lab-v0`, derived from the data sheet by hand (MCU-RP2350.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. `attached` is 1 while a program has the debug port, and `down` is the memories that are powered down, as a decimal number. `mixed` is 1 while the low-power oscillator takes part in the random numbers.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-sys-lab-v0/expectations/settings.expected.sexp schema/expectations.sexp

(expectations
  (program "the switches, one after another")
  (step (n 1) (insn "a reset")
    (writes (write (reg "proc_config") (value "0x00000000")) (write (reg "dbgforce") (value "0x00000006")) (write (reg "attached") (value "0")) (write (reg "mixed") (value "1")))
    (derivation "The pads have the debug port, and all three auxiliary switches are 0.")
    (source "Table 1312; Table 1315; Table 1317"))
  (step (n 2) (insn "processor 1 is halted")
    (writes (write (reg "proc_config") (value "0x00000002")))
    (derivation "A bit shows it.")
    (source "Table 1312"))
  (step (n 3) (insn "0x401 is written to MEMPOWERDOWN")
    (writes (write (reg "mempowerdown") (value "0x00000401")) (write (reg "down") (value "1025")))
    (derivation "The first memory and that of the USB controller.")
    (source "§6.5.4; Table 1316"))
  (step (n 4) (insn "0x8 is written to DBGFORCE at + 0x2000")
    (writes (write (reg "dbgforce") (value "0x0000000e")) (write (reg "attached") (value "1")))
    (derivation "A program has the port. It drives both lines high, as after a reset.")
    (source "§3.5.5; Table 1315"))
  (step (n 5) (insn "2 is written to AUXCTRL")
    (writes (write (reg "auxctrl") (value "0x00000002")) (write (reg "mixed") (value "0")))
    (derivation "The random numbers have one source less.")
    (source "Table 1317"))
  (step (n 6) (insn "all ones are written to PROC_IN_SYNC_BYPASS_HI")
    (writes (write (reg "proc_in_sync_bypass_hi") (value "0xff00ffff")))
    (derivation "Sixteen pins, two of USB and six of the flash memory. That the eight bits between read 0 is the choice of the laboratory (REQ-D-SYS2-RESERVED-BITS).")
    (source "Table 1314")))
