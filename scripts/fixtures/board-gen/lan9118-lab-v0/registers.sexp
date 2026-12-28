(registers (profile_id "lan9118-lab-v0")
  (note "A frozen part for the controls.")
  (register (id "rx_data") (at 0x0) (width_bits 32) (access_bits 16) (access_bits 32) (access read) (each (of "place") (first 0) (apart 0x4) (count 8)) (requirement "REQ-D-NIC-RXDATA-PORT"))
  (register (id "e2p_data") (at 0xb4) (width_bits 32) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-NIC-MAP")))
