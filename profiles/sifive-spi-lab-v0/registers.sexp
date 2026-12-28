;; registers.sexp — where the registers of `sifive-spi-lab-v0` (MCU-FE310.2, 2026-12-28) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-spi-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "sifive-spi-lab-v0")
  (note "The words of Table 65 that are not reserved. fctrl and ffmt are there only in a block with a flash (REQ-D-SPI-INSTANCES). A write to rxdata is ignored (REQ-D-SPI-RXDATA-WRITE).")
  (register (id "sckdiv") (at 0x0) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-SPI-MAP"))
  (register (id "sckmode") (at 0x4) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-SPI-MAP"))
  (register (id "csid") (at 0x10) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-SPI-MAP"))
  (register (id "csdef") (at 0x14) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-SPI-MAP"))
  (register (id "csmode") (at 0x18) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-SPI-MAP"))
  (register (id "delay0") (at 0x28) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-SPI-MAP"))
  (register (id "delay1") (at 0x2c) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-SPI-MAP"))
  (register (id "extradel") (at 0x38) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-SPI-MAP"))
  (register (id "sampledel") (at 0x3c) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-SPI-MAP"))
  (register (id "fmt") (at 0x40) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-SPI-MAP"))
  (register (id "txdata") (at 0x48) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-SPI-MAP"))
  (register (id "rxdata") (at 0x4c) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-SPI-MAP"))
  (register (id "txmark") (at 0x50) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-SPI-MAP"))
  (register (id "rxmark") (at 0x54) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-SPI-MAP"))
  (register (id "fctrl") (at 0x60) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-SPI-MAP"))
  (register (id "ffmt") (at 0x64) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-SPI-MAP"))
  (register (id "ie") (at 0x70) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-SPI-MAP"))
  (register (id "ip") (at 0x74) (width_bits 32) (access_bits 32) (access read) (requirement "REQ-D-SPI-INTERRUPT")))
