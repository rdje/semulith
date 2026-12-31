;; expectations/devices.expected.sexp — reads of `nrf52833-mwu-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. `line` is the interrupt of the unit, and `nmi` says whether it requests the NMI: 0 or 1.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-mwu-lab-v0/expectations/devices.expected.sexp schema/expectations.sexp

(expectations
  (program "a device is watched, with the interrupt that no program can mask")
  (step (n 1) (insn "0x4 is written to SUBS of the first fixed region, 0x03000000 to REGIONEN and 0x02000000 to NMIENSET; the processor stores a word at 0x40002544 and loads one at 0x40003000; two cycles")
    (writes (write (reg "pregion_wa0") (value "0x00000001")) (write (reg "pregion_ra0") (value "0x00000000")) (write (reg "substatwa0") (value "0x00000004")) (write (reg "substatra0") (value "0x00000000")) (write (reg "nmi") (value "0")))
    (derivation "0x40002544 is in part 2. Part 3 is not chosen, and a write requests nothing here.")
    (source "§6.12; §6.12, Table 54"))
  (step (n 2) (insn "the processor loads a word at 0x40002108; two cycles")
    (writes (write (reg "pregion_ra0") (value "0x00000001")) (write (reg "substatra0") (value "0x00000004")) (write (reg "nmi") (value "1")) (write (reg "line") (value "0")))
    (derivation "A read of part 2 requests the NMI, and not the other interrupt.")
    (source "§6.12; §6.12.1.8"))
  (step (n 3) (insn "0x4 is written to SUBSTATRA and 0 to EVENTS_PREGION[0].RA")
    (writes (write (reg "pregion_ra0") (value "0x00000000")) (write (reg "substatra0") (value "0x00000000")) (write (reg "substatwa0") (value "0x00000004")) (write (reg "pregion_wa0") (value "0x00000001")) (write (reg "nmi") (value "0")))
    (derivation "The write is still kept.")
    (source "§6.12.1.4; §6.12.1.12"))
  (step (n 4) (insn "0x1 is written to SUBS of the second fixed region and 0x04000000 to REGIONENSET; the processor stores a word at 0x40020510; two cycles")
    (writes (write (reg "pregion_wa1") (value "0x00000001")) (write (reg "substatwa1") (value "0x00000001")) (write (reg "substatwa0") (value "0x00000004")) (write (reg "regionen") (value "0x07000000")) (write (reg "nmi") (value "0")))
    (derivation "The unit has its own registers in part 0 of the second region.")
    (source "§6.12; §6.12, Table 54")))
