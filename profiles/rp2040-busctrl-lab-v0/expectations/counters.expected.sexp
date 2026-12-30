;; expectations/counters.expected.sexp — reads of `rp2040-busctrl-lab-v0`, derived from the data sheet by hand (MCU-RP2040.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. Counter 0 counts every access to SRAM3, event 9, and counter 1 those that were delayed, event 8.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-busctrl-lab-v0/expectations/counters.expected.sexp schema/expectations.sexp

(expectations
  (program "the events of one memory")
  (step (n 1) (insn "9 is written to PERFSEL0 and 8 to PERFSEL1, and processor 0 reads SRAM3 three times")
    (writes (write (reg "perfctr0") (value "0x00000003")) (write (reg "perfctr1") (value "0x00000000")))
    (derivation "Nobody was in the way.")
    (source "§2.1.1.2; Table 8"))
  (step (n 2) (insn "both processors want it, and then the one that has waited")
    (writes (write (reg "perfctr0") (value "0x00000005")) (write (reg "perfctr1") (value "0x00000001")))
    (derivation "Two accesses, of which one was delayed.")
    (source "§2.1.1.2"))
  (step (n 3) (insn "processor 0 reads SRAM2")
    (writes (write (reg "perfctr0") (value "0x00000005")))
    (derivation "That is another port.")
    (source "Table 8"))
  (step (n 4) (insn "0 is written to PERFCTR0")
    (writes (write (reg "perfctr0") (value "0x00000000")) (write (reg "perfctr1") (value "0x00000001")))
    (derivation "Any value clears a counter.")
    (source "§2.1.1.2")))
