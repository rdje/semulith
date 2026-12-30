;; state.sexp — the state of `rp2040-usb-lab-v0` (MCU-RP2040.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-usb-lab-v0/state.sexp schema/state.sexp

(state (profile_id "rp2040-usb-lab-v0")
  (note "The controls, the memory of 4096 bytes, how far the device is with its host, what has happened, and the packet that is on the wires.")
  (register_family (id "controls") (count 29) (width_bits 32) (ids "ADDR_ENDP to ADDR_ENDP15, MAIN_CTRL, SIE_CTRL, INT_EP_CTRL, EP_ABORT, EP_STALL_ARM, NAK_POLL, USB_MUXING, USB_PWR, USBPHY_DIRECT, USBPHY_DIRECT_OVERRIDE, USBPHY_TRIM, INTE and INTF") (authority architecture) (source "RP2040 data sheet 3184e62 §4.1.4, Table 397")
    (comment "What a program has written.")
    (reset (value "0, but NAK_POLL is 0x00100010 and USBPHY_TRIM 0x1f1f") (authority architecture) (source "RP2040 data sheet 3184e62 §4.1.4, Table 397") (statement "As the tables say (REQ-D-USB-RESET).")))
  (register_family (id "memory") (count 1024) (width_bits 32) (ids "the memory") (authority architecture) (source "RP2040 data sheet 3184e62 §4.1.2.7")
    (comment "The words that say what each endpoint is, those that hand over buffers, and the buffers.")
    (reset (value "ones when power is applied, and unchanged by a reset") (authority architecture) (source "RP2040 data sheet 3184e62 §4.1.2.7") (statement "The source does not say (REQ-D-USB-MEMORY-START).")))
  (register_family (id "events") (count 1) (width_bits 32) (ids "SIE_STATUS") (authority architecture) (source "RP2040 data sheet 3184e62 Table 404")
    (comment "What has happened and is not cleared yet.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 Table 404") (statement "As the table says (REQ-D-USB-RESET).")))
  (register_family (id "endpoints") (count 4) (width_bits 32) (ids "BUFF_STATUS, BUFF_CPU_SHOULD_HANDLE, EP_ABORT_DONE and EP_STATUS_STALL_NAK") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 406, 407, 409 and 412")
    (comment "What a program is told about each endpoint and direction.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 406, 407, 409 and 412") (statement "As the tables say (REQ-D-USB-RESET).")))
  (register_family (id "link") (count 1) (width_bits 32) (ids "CONNECTED, SUSPENDED and SOF_RD") (authority architecture) (source "RP2040 data sheet 3184e62 Table 404")
    (comment "How far the device is with its host.")
    (reset (value "not connected") (authority architecture) (source "RP2040 data sheet 3184e62 Table 404") (statement "There was no bus reset yet (REQ-D-USB-CONNECT).")))
  (hidden_state_census
    (question "What must a model hold beside the registers and the memory to answer every packet?")
    (answer "What the packet before it was, which buffer comes next, and how long the bus has been at rest.")
    (candidates
      (checked (candidate "what the controller waits for") (present true) (why "A setup packet, data and an acknowledgement each belong to the packet before (REQ-D-USB-IN-ACK).")))
    (candidates
      (checked (candidate "for each endpoint and direction whether the second buffer comes next") (present true) (why "'internal to the controller and not accessible by the processor' (REQ-D-USB-DOUBLE).")))
    (candidates
      (checked (candidate "for each of them whether both buffers are done") (present true) (why "The bit is set again when the program clears it (REQ-D-USB-BOTH-DONE).")))
    (candidates
      (checked (candidate "for how long the bus has been at rest, and for how long it is held low") (present true) (why "A bus that rests is suspended, and one that is held low is reset (REQ-D-USB-SUSPEND).")))
    (candidates
      (checked (candidate "the packet on the wires, and the cycles that are left of it") (present true) (why "A bit takes four cycles (REQ-D-USB-BIT).")))
    (consequence "The model's state is what the registers and the memory hold, and these.")))
