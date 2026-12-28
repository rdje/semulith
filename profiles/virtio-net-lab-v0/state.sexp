;; state.sexp — the state of `virtio-net-lab-v0` (P7-COMPUTER.4, 2026-12-24).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/virtio-net-lab-v0/state.sexp schema/state.sexp

(state (profile_id "virtio-net-lab-v0")
  (note "What a driver can set, and what the device remembers. The rings and the requests are in the machine's memory, not here.")
  (register_family (id "status") (count 1) (width_bits 8) (ids "Status") (authority architecture) (source "VIRTIO 1.2 §2.1")
    (comment "The flags of the start-up, and the one by which the device asks for a reset.")
    (reset (value "0") (authority architecture) (source "VIRTIO 1.2 §2.4.1, §4.2.2.1") (statement "A reset clears it (REQ-D-VNET-RESET).")))
  (register_family (id "interrupt-status") (count 1) (width_bits 2) (ids "InterruptStatus") (authority architecture) (source "VIRTIO 1.2 §4.2.2")
    (comment "A buffer was used; the configuration changed.")
    (reset (value "0") (authority architecture) (source "VIRTIO 1.2 §2.4.1, §4.2.2.1") (statement "A reset clears it (REQ-D-VNET-RESET).")))
  (register_family (id "selectors") (count 3) (width_bits 32) (ids "DeviceFeaturesSel DriverFeaturesSel QueueSel") (authority architecture) (source "VIRTIO 1.2 §4.2.2")
    (comment "Written by the driver before the register that they select.")
    (reset (value "unspecified") (authority architecture) (source "VIRTIO 1.2 §2.4.1, §4.2.2.1") (statement "The specification does not say (REQ-D-VNET-RESET-REST).")))
  (register_family (id "driver-features") (count 2) (width_bits 32) (ids "DriverFeatures[0..1]") (authority architecture) (source "VIRTIO 1.2 §4.2.2")
    (comment "What the driver accepts. All features that exist are in the first two words. The model also keeps which words above them hold something: such a driver is refused until it takes that back.")
    (reset (value "unspecified") (authority architecture) (source "VIRTIO 1.2 §2.4.1, §4.2.2.1") (statement "The specification does not say (REQ-D-VNET-RESET-REST).")))
  (register_family (id "queue-ready") (count 2) (width_bits 1) (ids "QueueReady[0..1]") (authority architecture) (source "VIRTIO 1.2 §4.2.2")
    (comment "Whether the device may use the queue.")
    (reset (value "0") (authority architecture) (source "VIRTIO 1.2 §2.4.1, §4.2.2.1") (statement "A reset clears it (REQ-D-VNET-RESET).")))
  (register_family (id "queue-size") (count 2) (width_bits 32) (ids "QueueNum[0..1]") (authority architecture) (source "VIRTIO 1.2 §4.2.2")
    (comment "The size that the driver uses.")
    (reset (value "unspecified") (authority architecture) (source "VIRTIO 1.2 §2.4.1, §4.2.2.1") (statement "The specification does not say (REQ-D-VNET-RESET-REST).")))
  (register_family (id "queue-addresses") (count 6) (width_bits 64) (ids "QueueDesc[0..1] QueueDriver[0..1] QueueDevice[0..1]") (authority architecture) (source "VIRTIO 1.2 §4.2.2")
    (comment "Each is written in two halves.")
    (reset (value "unspecified") (authority architecture) (source "VIRTIO 1.2 §2.4.1, §4.2.2.1") (statement "The specification does not say (REQ-D-VNET-RESET-REST).")))
  (hidden_state_census
    (question "What must a model hold beside the registers to give every later read of the device and of the machine's memory, and every later packet?")
    (answer "Its place in each queue, and whether it was notified of the second.")
    (candidates
      (checked (candidate "the places in the queues") (present true) (why "The driver's index says how far it has filled a ring, and only the device knows how far it has read.")))
    (candidates
      (checked (candidate "a second place in each, for the used ring") (present false) (why "It is needed by a device that works on several packets at once. This one gives each chain back before it takes the next, so both are the same number.")))
    (candidates
      (checked (candidate "whether the driver has notified it of queue 1") (present true) (why "A packet is sent after the notification, not within it (REQ-D-VNET-TIME).")))
    (candidates
      (checked (candidate "whether the driver has notified it of queue 0") (present false) (why "The device looks at that queue when a packet arrives, notified or not. The model keeps the bit, since its registers are those of every VIRTIO device, and nothing depends on it.")))
    (candidates
      (checked (candidate "packets that have arrived and wait for a buffer") (present false) (why "What becomes of them is not specified (REQ-D-VNET-RECEIVE-EMPTY). This card loses them, so it holds none.")))
    (candidates
      (checked (candidate "the interrupt line") (present false) (why "It is on while a bit of InterruptStatus is set (REQ-D-VNET-INTERRUPT).")))
    (candidates
      (checked (candidate "SHMSel") (present false) (why "No shared memory region exists, so every selection reads the same (REQ-D-VNET-SHARED-MEMORY).")))
    (consequence "The model's state is the registers above, two numbers and two bits.")))
