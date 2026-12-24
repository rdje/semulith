;; sources.sexp — the pinned specification sources of `sifive-clint-lab-v0` (P5-BOARD.15, 2026-12-24). Validate with
;;   python3 scripts/check_sexp_schema.py profiles/sifive-clint-lab-v0/sources.sexp schema/sources.sexp

(comment "Two sources, both pinned here before: the manual of the part, which other units cite, and the machine-level ISA of"
         "`rv64gc-lab-v0`. The manual came through the materials corpus (chipdoc), not over HTTP, so its `http_status` is 0. Both"
         "digests were checked against the files on 2026-12-24."
         ""
         "The manual names version 1.10 of the RISC-V privileged architecture. This unit cites 1.13, the version of the"
         "processor that will use it. The rules on mtime and mtimecmp are taken from there where the manual is silent."
         ""
         "Terms: the manual is under CC BY-NC-ND 4.0. Nothing of it is redistributed: the dossier states facts in its own"
         "words, by locator, with short attributed quotations where a wording matters. The RISC-V text is under CC BY 4.0.")

(sources (publication "SiFive FU540-C000 Manual v1p5, chapter 9 (Core-Local Interruptor), with RISC-V Machine-Level ISA 1.13, section 2.1.2.1")
  (not_this_publication "the RISC-V ACLINT specification, and the timer blocks of other makers")
  (revision "v1p5 (2025); v20260120")
  (base_url "chipdoc corpus: sifive/fu540/current/FU540-C000_v1p5_manual.pdf; https://docs.riscv.org/reference/isa/v20260120/priv/machine.html")
  (retrieved "2026-12-24")
  (work_dir ".materials")
  (comment "repo-volume, untracked; scripts/materials.py owns the cache")
  (source (id "SIFIVE-FU540-C000") (file "sifive/fu540-c000-v1p5.pdf")
    (title "SiFive FU540-C000 Manual v1p5") (chapter_version "v1p5")
    (sha256 "5fa68a677ca4bc9fc81456840834eb4fa72874a2bd72a76c33f6709f3ecab79c")
    (bytes 2361460) (http_status 0)
    (supplies "§9, the core-local interruptor: the register map (Table 37), msip, mtime and mtimecmp, and what a reset does to each. It does NOT supply: what an access of another width or of a reserved offset does, what mtimecmp holds after power is applied, or how the clock relates to instructions."))
  (source (id "RVP-MACHINE") (file "riscv/pinned-v20260120/priv/machine.html")
    (title "2.1. Machine-Level ISA, Version 1.13") (chapter_version "1.13")
    (sha256 "b63fe33517fef2dabe53cdbc45b05d656bf808eebf83f0af5a4ab74549617fea")
    (bytes 271851) (http_status 200)
    (supplies "§2.1.2.1, the machine timer: the unsigned comparison, the wrap-around, the constant rate, when MTIP follows, and the 32-bit and 64-bit accesses. It does NOT supply: the addresses, which the platform gives.")))
