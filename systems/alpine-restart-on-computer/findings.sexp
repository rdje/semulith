;; findings.sexp — what Linux's boot on computer-lab-v0 said about the machine, and who owns it (schema/findings.sexp, P6-LINUX.7).
;; The first system's finding about the serial port's missing interrupt is not here: this board has an interrupt controller, and the driver finds its interrupt.

(findings
  (system "alpine-restart-on-computer")
  (finding (id "BF-UNALIGNED-SLOW") (owner cpu)
    (seen "The kernel measures unaligned words as a hundred times slower than bytes.")
    (cause "The processor traps a load or a store that is not aligned, which the architecture allows, and the firmware does it byte by byte.")
    (line "cpu0: scalar unaligned word access speed is 0.01x byte access speed (slow)")
    (guard (file "crates/semulith-core/src/exec_rv64gc.rs") (text "misaligned data access: raised before the boundary is crossed (cause 4)"))
    (right "The kernel asks in order to choose its copy routines, and chooses those that stay aligned."))
  (finding (id "BF-COUNTER-OVERFLOW") (owner cpu)
    (seen "The performance driver cannot sample.")
    (cause "Sampling needs an interrupt when a counter overflows (Sscofpmf). The processor has the three base counters and not that extension.")
    (line "riscv-pmu-sbi: Perf sampling/filtering is not supported as sscof extension is not available")
    (guard (file "profiles/rv64gc-lab-v0/profile.sexp") (text "The Zicntr base counters (cycle, time, instret) are included"))
    (right "Counting works; sampling is outside the profile."))
  (finding (id "BF-NO-UEFI") (owner composition)
    (seen "The kernel looks for UEFI and for the tables a UEFI firmware leaves, and finds neither.")
    (cause "OpenSBI passes a device tree. The board has no UEFI firmware.")
    (line "efi: UEFI not found.")
    (line "DMI: not present or invalid.")
    (guard (file "systems/linux-riscv-entry-v0.sexp") (text "the firmware passes the device tree directly."))
    (right "The device tree is one of the two ways the kernel's own documentation gives.")))
