;; sources.sexp — the pinned sources of `cortex-m0plus-lab-v0` (MCU-RP2040.1, 2026-12-29).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/cortex-m0plus-lab-v0/sources.sexp schema/sources.sexp

(comment "Three documents, from the general to the particular: the architecture, one processor of it, and the chip that has it."
         "They came through the materials corpus (chipdoc), not over HTTP, so their http_status is 0. The digests were checked"
         "against the files on 2026-12-29."
         ""
         "Terms: Arm reserves all rights in the first two. The third is under CC BY-ND 4.0. Nothing of them is redistributed: the"
         "dossier states facts in its own words, by locator, with short attributed quotations where a wording matters.")

(sources (publication "Arm DDI 0419E (Armv6-M), Arm DDI 0484C (Cortex-M0+ r0p1), and the RP2040 Datasheet of 2025-02-20")
  (not_this_publication "the manuals of Armv7-M and Armv8-M, which number their sections alike and say other things; the Cortex-M0 manual; the generic user guide of the Cortex-M0+")
  (revision "DDI 0419E of July 2018")
  (base_url "chipdoc corpus: arm/architecture/m-profile/armv6-m, arm/processors/cortex-m/cortex-m0plus, raspberry-pi/mcu/rp2040")
  (retrieved "2026-12-29")
  (work_dir ".materials")
  (comment "repo-volume, untracked; scripts/materials.py owns the cache")
  (source (id "ARM-ARMV6M-DDI0419E") (file "mcu/armv6-m-arm.pdf")
    (title "Armv6-M Architecture Reference Manual, DDI 0419E")
    (sha256 "7a61a708b40748219991145090ad7dd8ee41474ff89f4e45219a32f5ea93632f")
    (bytes 2265970) (http_status 0)
    (supplies "the architecture: every instruction with its encodings and its operation, the registers, the two stacks, exceptions and priorities, the interrupt controller, the timer, the protected regions, and the address map of the processor's own registers"))
  (source (id "ARM-CORTEX-M0P-DDI0484C") (file "mcu/cortex-m0plus-trm.pdf")
    (title "Cortex-M0+ Technical Reference Manual, revision r0p1, DDI 0484C")
    (sha256 "fe0ca5812590905e0628888871591704b09f3b4702317133938fc6fe1497a718")
    (bytes 427153) (http_status 0)
    (supplies "the processor: which options it can have, the cycles of each instruction, the time until an interrupt is served, and the number by which it names itself"))
  (source (id "RP2040-DS") (file "raspberry-pi/rp2040-ds.pdf")
    (title "RP2040 Datasheet, RP-008371-DS-1")
    (sha256 "be56fbb75ba0ae9e26558a73c93ac3e75c2ad4e6878d3b6703de2a76d886ea8c")
    (bytes 5301205) (http_status 0)
    (supplies "the options of the two processors in this chip: 26 interrupts, eight protected regions, a multiplication in one cycle, little-endian, a movable vector table")))
