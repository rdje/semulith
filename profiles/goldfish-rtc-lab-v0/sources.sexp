;; sources.sexp — the pinned sources of `goldfish-rtc-lab-v0` (BOARD-COMPOSE.7, 2026-12-28).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/goldfish-rtc-lab-v0/sources.sexp schema/sources.sexp

(comment "Two files of QEMU, at the commit whose hw/riscv/virt.c places the device, and the description that the emulator's authors gave of an"
         "older form of it. No chip has this block, so the authority of this unit is an execution environment, QEMU, and not an"
         "architecture. Where the description and QEMU's code differ the code counts: a program meets the code."
         "They came through the materials corpus (chipdoc), not over HTTP, so their `http_status` is 0. The digests were checked on 2026-12-28."
         ""
         "Terms: QEMU's files are GPL-2.0-or-later, as their heads say. Nothing of any of the three is redistributed. The dossier states in"
         "its own words what the device does, by the name of the function that does it, and the model is written from the dossier.")

(sources (publication "QEMU, the goldfish real-time clock: hw/rtc/goldfish_rtc.c and its header, with the Android emulator's description")
  (not_this_publication "the goldfish timer of the same emulator, and the clocks of real parts")
  (revision "11.1.50, commit 9c88811b81a935a172c5c873b2ada2d9b38a5f74")
  (base_url "chipdoc corpus: qemu/riscv-virt/current/")
  (retrieved "2026-12-28")
  (work_dir ".materials")
  (comment "repo-volume, untracked; scripts/materials.py owns the cache")
  (source (id "QEMU-GOLDFISH-RTC-C") (file "qemu/riscv-virt/goldfish_rtc.c")
    (title "QEMU goldfish real-time clock (hw/rtc/goldfish_rtc.c)") (chapter_version "9c88811b")
    (sha256 "8fc161a83f55f87fd212b2ef550cc81a4dbed99f2ec7232375ad3a73a08a2aad")
    (bytes 8740) (http_status 0)
    (supplies "The eight registers of the clock, what a read and a write of each does, when an alarm rings, what a reset sets back, and the size of access the block takes. It does NOT supply: how finely the time moves, how soon after its time an alarm rings, what an access of another size does, or an address."))
  (source (id "QEMU-GOLDFISH-RTC-H") (file "qemu/riscv-virt/goldfish_rtc.h")
    (title "QEMU goldfish real-time clock interface (include/hw/rtc/goldfish_rtc.h)") (chapter_version "9c88811b")
    (sha256 "13d6e5f773a77db1f4acfb9f310c335ef644fa985a0300831ec79bdbb6eab52b")
    (bytes 1445) (http_status 0)
    (supplies "What the block holds: the state that a snapshot of the machine keeps. It does NOT supply: an initial value of anything."))
  (source (id "ANDROID-GOLDFISH-HARDWARE") (file "qemu/riscv-virt/GOLDFISH-VIRTUAL-HARDWARE.TXT")
    (title "The Android emulator's virtual hardware (GOLDFISH-VIRTUAL-HARDWARE.TXT)") (chapter_version "3e410888")
    (sha256 "4deba0b61a2c91476a82c6d71fa5f958310cefd061a0ccf61c324d9800d56f58")
    (bytes 35171) (http_status 0)
    (supplies "Why the halves of the time are read in an order. It describes an older form of the clock, with four registers and an alarm that does nothing, so QEMU's code goes before it. It does NOT supply: the four registers that QEMU has beside those five, or an alarm that rings.")))
