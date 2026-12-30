;; registers.sexp — where the registers of `nrf52833-ficr-lab-v0` (MCU-NRF52833.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-ficr-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "nrf52833-ficr-lab-v0")
  (note "Offsets from 0x1000_0000. Every register has 32 bits and is reached by a word.")
  (register (id "codepagesize") (at 0x10) (width_bits 32) (access_bits 32) (access read) (requirement "REQ-D-FICR-PAGE"))
  (register (id "codesize") (at 0x14) (width_bits 32) (access_bits 32) (access read) (requirement "REQ-D-FICR-SIZE"))
  (register (id "deviceid") (at 0x60) (width_bits 32) (access_bits 32) (access read) (each (of "word") (first 0) (apart 0x4) (count 2)) (requirement "REQ-D-FICR-IDENTIFIER"))
  (register (id "er") (at 0x80) (width_bits 32) (access_bits 32) (access read) (each (of "word") (first 0) (apart 0x4) (count 4)) (requirement "REQ-D-FICR-ROOTS"))
  (register (id "ir") (at 0x90) (width_bits 32) (access_bits 32) (access read) (each (of "word") (first 0) (apart 0x4) (count 4)) (requirement "REQ-D-FICR-ROOTS"))
  (register (id "deviceaddrtype") (at 0xa0) (width_bits 32) (access_bits 32) (access read) (requirement "REQ-D-FICR-ADDRESS-TYPE"))
  (register (id "deviceaddr") (at 0xa4) (width_bits 32) (access_bits 32) (access read) (each (of "word") (first 0) (apart 0x4) (count 2)) (requirement "REQ-D-FICR-ADDRESS"))
  (register (id "part") (at 0x100) (width_bits 32) (access_bits 32) (access read) (requirement "REQ-D-FICR-PART"))
  (register (id "variant") (at 0x104) (width_bits 32) (access_bits 32) (access read) (requirement "REQ-D-FICR-VARIANT"))
  (register (id "package") (at 0x108) (width_bits 32) (access_bits 32) (access read) (requirement "REQ-D-FICR-PACKAGE"))
  (register (id "ram") (at 0x10c) (width_bits 32) (access_bits 32) (access read) (requirement "REQ-D-FICR-MEMORIES"))
  (register (id "flash") (at 0x110) (width_bits 32) (access_bits 32) (access read) (requirement "REQ-D-FICR-MEMORIES"))
  (register (id "prodtest") (at 0x350) (width_bits 32) (access_bits 32) (access read) (each (of "word") (first 0) (apart 0x4) (count 3)) (requirement "REQ-D-FICR-TESTED"))
  (register (id "a") (at 0x404) (width_bits 32) (access_bits 32) (access read) (each (of "segment") (first 0) (apart 0x4) (count 6)) (requirement "REQ-D-FICR-CORRECTION"))
  (register (id "b") (at 0x41c) (width_bits 32) (access_bits 32) (access read) (each (of "segment") (first 0) (apart 0x4) (count 6)) (requirement "REQ-D-FICR-CORRECTION"))
  (register (id "t") (at 0x434) (width_bits 32) (access_bits 32) (access read) (each (of "segment") (first 0) (apart 0x4) (count 5)) (requirement "REQ-D-FICR-CORRECTION"))
  (register (id "tagheader") (at 0x450) (width_bits 32) (access_bits 32) (access read) (each (of "word") (first 0) (apart 0x4) (count 4)) (requirement "REQ-D-FICR-TAG")))
