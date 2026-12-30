;; sources.sexp — the pinned source of `lsm303agr-lab-v0` (MCU-NRF52833.4, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/lsm303agr-lab-v0/sources.sexp schema/sources.sexp

(comment "One source: STMicroelectronics' data sheet of the LSM303AGR, chapters 1 to 8, read whole. It came through the materials corpus"
         "(chipdoc), not over HTTP, so its `http_status` is 0. The digest was checked against the file on 2026-12-30. Tables 14, 15, 93 and 94"
         "were read from the picture of their page, because the text of the file has their columns mixed up."
         ""
         "Terms: STMicroelectronics reserves all rights. Nothing of it is redistributed: the dossier states facts in its own words, by"
         "locator, with short attributed quotations where a wording matters.")

(sources (publication "STMicroelectronics LSM303AGR data sheet DocID027765 Rev 11, chapters 1 to 8")
  (not_this_publication "the data sheets of the LSM303DLHC and of the LIS2DH12, and STMicroelectronics' application notes")
  (revision "DocID027765 Rev 11, August 2022")
  (base_url "chipdoc corpus: peripherals/sensor-lsm303agr/current/LSM303AGR_datasheet.pdf")
  (retrieved "2026-12-30")
  (work_dir ".materials")
  (comment "repo-volume, untracked; scripts/materials.py owns the cache")
  (source (id "ST-LSM303AGR-DS11") (file "st/lsm303agr.pdf")
    (title "LSM303AGR ultracompact high-performance eCompass module, data sheet") (chapter_version "Rev 11")
    (sha256 "97635d4cc37b14b46a1ffdbda9349d2e75b9604248d03b77d4e1971171f813da")
    (bytes 1721266) (http_status 0)
    (supplies "Chapters 1 to 8 of STMicroelectronics' data sheet: how the sensor is reached over two wires, its 59 registers, its rates and scales, its buffer, its interrupts, and what it does with power. It does NOT supply: how the high-pass filter, the search for clicks and the sleep at rest work, which temperature the thermometer calls 0, and how much a single sensor is wrong. The interface SPI is in the data sheet, and not in the unit.")))
