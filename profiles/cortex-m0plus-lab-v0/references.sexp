;; references.sexp — the other models that `cortex-m0plus-lab-v0` (MCU-RP2040.1, 2026-12-29) can be compared with.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/cortex-m0plus-lab-v0/references.sexp schema/references.sexp

(references
  (profile "cortex-m0plus-lab-v0")
  (retrieved "2026-12-29")
  (work_dir "target/refs")
  (host (os "macOS 27.2") (kernel "Darwin 27.2.0") (arch "arm64") (cxx "not used: the candidate was installed as a program")
        (note "The program came from the package manager of the host. Nothing was built for this unit."))
  (candidate
    (id "qemu-system-arm")
    (role "a second model of the architecture, step by step on random programs")
    (status "obtained")
    (kind "installed program")
    (origin "https://www.qemu.org")
    (version "11.1.1")
    (binary "qemu-system-arm, as the package manager installed it")
    (binary_sha256 "9cf6706396f03e3b75196da642cfb2d0c0f94968f468c6a9aa7927cfd39f236b")
    (invocation "python3 scripts/compare_armv6m.py plain|m0|m3")
    (matched_scope "The machines `microbit` (a Cortex-M0) and `mps2-an385` (a Cortex-M3, for the levels of privilege, the protected regions and the movable table). What Armv6-M does not have is counted by name and is not a difference. Not compared: cycles, the count of the timer, sleep, and the lockup, at which QEMU stops.")
    (trace_granularity "every register and the status before every instruction")
    (injection "-gdb <device> (a debugger over the network: registers, memory, single steps), with -S to begin only when it says so. This unit's runs use neither: each gives a whole program with -kernel.")
    (terms "GPL-2.0. Run as a program of its own; nothing of it is copied or linked.")
    (lineage "Written by others, from the same architecture and from later ones. It has no Cortex-M0+ of its own.")))
