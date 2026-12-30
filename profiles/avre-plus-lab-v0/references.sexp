;; references.sexp — the other models that `avre-plus-lab-v0` (MCU-AVR.1, 2026-12-29) can be compared with.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/avre-plus-lab-v0/references.sexp schema/references.sexp

(references
  (profile "avre-plus-lab-v0")
  (retrieved "2026-12-29")
  (work_dir "target/refs")
  (host (os "macOS 27.2") (kernel "Darwin 27.2.0") (arch "arm64") (cxx "not used: the candidate was installed as a program")
        (note "The program came from the package manager of the host. Nothing was built for this unit."))
  (candidate
    (id "qemu-system-avr")
    (role "a second model of the instructions, step by step on random programs")
    (status "obtained")
    (kind "installed program")
    (origin "https://www.qemu.org")
    (version "11.1.1")
    (binary "qemu-system-avr, as the package manager installed it")
    (binary_sha256 "22af34160968e28e5176a16ac08b0a6eb44181a42c194c211f51208667d6c4cc")
    (invocation "python3 scripts/compare_avr.py")
    (matched_scope "The machine `uno`, whose chip is an ATmega328P. What QEMU does otherwise than the manual is counted by name and is not a difference. Not compared: cycles, interrupts and the sleep.")
    (trace_granularity "every register, the stack pointer and the flags before every instruction")
    (injection "-gdb <device> (a debugger over the network: registers, memory, single steps), with -S to begin only when it says so. This unit's runs use neither: each gives a whole program with -bios.")
    (terms "GPL-2.0. Run as a program of its own; nothing of it is copied or linked.")
    (lineage "Written by others, from the same manual.")))
