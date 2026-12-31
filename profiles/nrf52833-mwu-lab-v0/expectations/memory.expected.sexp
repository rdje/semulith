;; expectations/memory.expected.sexp — reads of `nrf52833-mwu-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. `line` is the interrupt of the unit, 0 or 1. Times are in cycles of the processor.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-mwu-lab-v0/expectations/memory.expected.sexp schema/expectations.sexp

(expectations
  (program "a region of the memory is watched")
  (step (n 1) (insn "a reset")
    (writes (write (reg "regionen") (value "0x00000000")) (write (reg "start1") (value "0x00000000")) (write (reg "end1") (value "0x00000000")) (write (reg "region_wa1") (value "0x00000000")) (write (reg "line") (value "0")))
    (derivation "Nothing is watched.")
    (source "§6.12.1.1; §6.12.1.13 to §6.12.1.17"))
  (step (n 2) (insn "0x20001000 is written to START and 0x200010ff to END of region 1, 0x4 to REGIONENSET, and 0x4 to INTENSET; the processor stores a word at 0x200010fc; a cycle")
    (writes (write (reg "regionen") (value "0x00000004")) (write (reg "region_wa1") (value "0x00000000")) (write (reg "line") (value "0")))
    (derivation "It takes two cycles.")
    (source "§6.12"))
  (step (n 3) (insn "a cycle")
    (writes (write (reg "region_wa1") (value "0x00000001")) (write (reg "region_ra1") (value "0x00000000")) (write (reg "line") (value "1")))
    (derivation "The last word of the region was written.")
    (source "§6.12; §6.1.8"))
  (step (n 4) (insn "0 is written to EVENTS_REGION[1].WA; the processor loads a word at 0x20001000; two cycles")
    (writes (write (reg "region_wa1") (value "0x00000000")) (write (reg "region_ra1") (value "0x00000000")) (write (reg "line") (value "0")))
    (derivation "Loads are not watched.")
    (source "§6.12"))
  (step (n 5) (insn "0x8 is written to REGIONENSET and 0x4 to REGIONENCLR; the processor loads a byte at 0x200010ff and stores a word at 0x20001000; two cycles")
    (writes (write (reg "regionenclr") (value "0x00000008")) (write (reg "region_ra1") (value "0x00000001")) (write (reg "region_wa1") (value "0x00000000")) (write (reg "line") (value "0")))
    (derivation "Now loads are watched, and stores are not. END belongs to the region.")
    (source "§6.12"))
  (step (n 6) (insn "0 is written to EVENTS_REGION[1].RA; the processor loads a word at 0x20001100; two cycles")
    (writes (write (reg "region_ra1") (value "0x00000000")))
    (derivation "This is the first byte behind the region.")
    (source "§6.12")))
