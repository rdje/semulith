;; sources.sexp — the pinned source of `rp2040-sys-lab-v0` (MCU-RP2040.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-sys-lab-v0/sources.sexp schema/sources.sexp

(comment "One source: sections 2.20 (Sysinfo), 2.21 (Syscfg) and 2.22 (TBMAN) of Raspberry Pi's data sheet of the RP2040, read whole, with §2.1, which says how every register of the"
         "chip is reached. It came through the materials corpus (chipdoc), not over HTTP, so its `http_status` is 0. The digest was checked"
         "against the file on 2026-12-30. The table of registers was compared with the maker's register description, RP2040.svd."
         ""
         "Terms: CC BY-ND 4.0. Nothing of it is redistributed: the dossier states facts in its own words, by locator, with short attributed"
         "quotations where a wording matters.")

(sources (publication "Raspberry Pi RP2040 Datasheet, build 3184e62, sections 2.20 (Sysinfo), 2.21 (Syscfg) and 2.22 (TBMAN)")
  (not_this_publication "the data sheet of the RP2350, and that of the board Raspberry Pi Pico")
  (revision "build-version 3184e62-clean, 2025-02-20")
  (base_url "chipdoc corpus: raspberry-pi/mcu/rp2040/current/RP-008371-DS-1_2025-02-20_RP2040_Datasheet.pdf")
  (retrieved "2026-12-30")
  (work_dir ".materials")
  (comment "repo-volume, untracked; scripts/materials.py owns the cache")
  (source (id "RP2040-DS") (file "raspberry-pi/rp2040-ds.pdf")
    (title "RP2040 Datasheet") (chapter_version "3184e62")
    (sha256 "be56fbb75ba0ae9e26558a73c93ac3e75c2ad4e6878d3b6703de2a76d886ea8c")
    (bytes 5301205) (http_status 0)
    (supplies "§2.20 to §2.22, three small blocks: the identity of the chip, the masks of the NMI, the switches of pins, debug ports and memories, and eleven registers. §2.1.2 and §2.1.4: how a register of the chip is written bit by bit, and what a narrow access does. It does NOT supply: the values that the registers of the identity read.")))
