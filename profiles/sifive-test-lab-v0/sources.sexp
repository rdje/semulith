;; sources.sexp — the pinned sources of `sifive-test-lab-v0` (P5-BOARD.15, 2026-12-24). Validate with
;;   python3 scripts/check_sexp_schema.py profiles/sifive-test-lab-v0/sources.sexp schema/sources.sexp

(comment "Two files of QEMU, at the commit whose hw/riscv/virt.c places the device. They are the only description of it that is"
         "held here: SiFive published none. So the authority of this unit is an execution environment, QEMU, not an"
         "architecture. The files came through the materials corpus (chipdoc), so their `http_status` is 0. Both digests were checked on 2026-12-24."
         ""
         "Terms: GPL-2.0-or-later, as each file's head says. Nothing of them is redistributed. The dossier states in its own"
         "words what the device does, by the name of the function that does it, and the model is written from the dossier.")

(sources (publication "QEMU, the test finisher device: hw/misc/sifive_test.c and its header")
  (not_this_publication "the power and reset controls of real SiFive parts, and the syscon devices of other machines")
  (revision "11.1.50, commit 9c88811b81a935a172c5c873b2ada2d9b38a5f74")
  (base_url "chipdoc corpus: qemu/riscv-virt/current/")
  (retrieved "2026-12-24")
  (work_dir ".materials")
  (comment "repo-volume, untracked; scripts/materials.py owns the cache")
  (source (id "QEMU-SIFIVE-TEST-C") (file "qemu/riscv-virt/sifive_test.c")
    (title "QEMU SiFive Test Finisher") (chapter_version "9c88811b")
    (sha256 "ca5692906ceea8015018b1e770f488b4af4bbab7d3df2295b88d8c67ae2ec449")
    (bytes 2997) (http_status 0)
    (supplies "The size of the region, the two parts of a write, what each status asks for, the value of a read, and the sizes of access the device takes. It does NOT supply: what an access of another size does, when the machine stops, or what a reset sets back."))
  (source (id "QEMU-SIFIVE-TEST-H") (file "qemu/riscv-virt/sifive_test.h")
    (title "QEMU Test Finisher interface") (chapter_version "9c88811b")
    (sha256 "c0e23f39bba02f42853215944e4a1d54e3672510e82b25c790935e6390574f64")
    (bytes 1250) (http_status 0)
    (supplies "The three status values. It does NOT supply: the address, which the machine gives.")))
