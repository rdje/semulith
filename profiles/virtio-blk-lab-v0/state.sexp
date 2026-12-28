;; state.sexp — the state of `virtio-blk-lab-v0` (P7-COMPUTER.2, 2026-12-24).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/virtio-blk-lab-v0/state.sexp schema/state.sexp

(state (profile_id "virtio-blk-lab-v0")
  (note "What a driver can set, and what the device remembers. The rings and the requests are in the machine's memory, not here.")
  (register_family (id "status") (count 1) (width_bits 8) (ids "Status") (authority architecture) (source "VIRTIO 1.2 §2.1")
    (comment "The flags of the start-up, and the one by which the device asks for a reset.")
    (reset (value "0") (authority architecture) (source "VIRTIO 1.2 §2.4.1, §4.2.2.1") (statement "A reset clears it (REQ-D-VBLK-RESET).")))
  (register_family (id "interrupt-status") (count 1) (width_bits 2) (ids "InterruptStatus") (authority architecture) (source "VIRTIO 1.2 §4.2.2")
    (comment "A buffer was used; the configuration changed.")
    (reset (value "0") (authority architecture) (source "VIRTIO 1.2 §2.4.1, §4.2.2.1") (statement "A reset clears it (REQ-D-VBLK-RESET).")))
  (register_family (id "selectors") (count 3) (width_bits 32) (ids "DeviceFeaturesSel DriverFeaturesSel QueueSel") (authority architecture) (source "VIRTIO 1.2 §4.2.2")
    (comment "Written by the driver before the register that they select.")
    (reset (value "unspecified") (authority architecture) (source "VIRTIO 1.2 §2.4.1, §4.2.2.1") (statement "The specification does not say (REQ-D-VBLK-RESET-REST).")))
  (register_family (id "driver-features") (count 2) (width_bits 32) (ids "DriverFeatures[0..1]") (authority architecture) (source "VIRTIO 1.2 §4.2.2")
    (comment "What the driver accepts. All features that exist are in the first two words. The model also keeps which words above them hold something: such a driver is refused until it takes that back.")
    (reset (value "unspecified") (authority architecture) (source "VIRTIO 1.2 §2.4.1, §4.2.2.1") (statement "The specification does not say (REQ-D-VBLK-RESET-REST).")))
  (register_family (id "queue-ready") (count 1) (width_bits 1) (ids "QueueReady") (authority architecture) (source "VIRTIO 1.2 §4.2.2")
    (comment "Whether the device may use the queue.")
    (reset (value "0") (authority architecture) (source "VIRTIO 1.2 §2.4.1, §4.2.2.1") (statement "A reset clears it (REQ-D-VBLK-RESET).")))
  (register_family (id "queue-size") (count 1) (width_bits 32) (ids "QueueNum") (authority architecture) (source "VIRTIO 1.2 §4.2.2")
    (comment "The size that the driver uses.")
    (reset (value "unspecified") (authority architecture) (source "VIRTIO 1.2 §2.4.1, §4.2.2.1") (statement "The specification does not say (REQ-D-VBLK-RESET-REST).")))
  (register_family (id "queue-addresses") (count 3) (width_bits 64) (ids "QueueDesc QueueDriver QueueDevice") (authority architecture) (source "VIRTIO 1.2 §4.2.2")
    (comment "Each is written in two halves.")
    (reset (value "unspecified") (authority architecture) (source "VIRTIO 1.2 §2.4.1, §4.2.2.1") (statement "The specification does not say (REQ-D-VBLK-RESET-REST).")))
  (hidden_state_census
    (question "What must a model hold beside the registers to give every later read of the device, of the machine's memory and of the disk?")
    (answer "The disk with what is stable on it and what is not, its place in the queue, and whether it was notified.")
    (candidates
      (checked (candidate "the sectors of the disk that are stable") (present true) (why "They are what the disk is for, and they outlast a reset and a loss of power.")))
    (candidates
      (checked (candidate "the sectors written since the last flush") (present true) (why "A read returns them, and a loss of power may lose them (REQ-D-VBLK-POWER-LOSS). No register shows which they are.")))
    (candidates
      (checked (candidate "the place in the queue") (present true) (why "The driver's index says how far it has filled the ring, and only the device knows how far it has read.")))
    (candidates
      (checked (candidate "a second place, for the used ring") (present false) (why "It is needed by a device that works on several requests at once. This one gives each back before it takes the next, so both are the same number.")))
    (candidates
      (checked (candidate "whether the driver has notified it") (present true) (why "A request is carried out after the notification, not within it (REQ-D-VBLK-TIME).")))
    (candidates
      (checked (candidate "the interrupt line") (present false) (why "It is on while a bit of InterruptStatus is set (REQ-D-VBLK-INTERRUPT).")))
    (candidates
      (checked (candidate "SHMSel") (present false) (why "No shared memory region exists, so every selection reads the same (REQ-D-VBLK-SHARED-MEMORY).")))
    (consequence "The model's state is the registers above, one number, one bit, and the disk in two parts.")))
