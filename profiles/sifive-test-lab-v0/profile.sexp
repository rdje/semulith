;; profile.sexp — the decisions of `sifive-test-lab-v0` (P5-BOARD.15, 2026-12-24), the device by which a program ends its run.
;; Each statement is its requirement's and its obligation's, word for word (RECORD-SCHEMA rules 4 and 9).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-test-lab-v0/profile.sexp schema/profile.sexp

(profile (id "sifive-test-lab-v0") (chapter_version "QEMU 9c88811b hw/misc/sifive_test.c") (spec_revision "9c88811b")
  (comment "No architecture, harts or fetch width: the device belongs to a machine, not to a processor. EXPERIMENTAL."
           "virtboard-lab-v0 composes it. The model is crates/semulith-board/src/finisher.rs.")
  (sources "QEMU-SIFIVE-TEST-C") (sources "QEMU-SIFIVE-TEST-H")
  (state (authority execution-environment) (source "QEMU 9c88811b include/hw/misc/sifive_test.h, SiFiveTestState")
         (comment "None: every read returns 0. state.sexp has the census."))
  (vehicle (route device-model) (comparison register-expectations) (authority laboratory)
           (source "docs/tasks/P5-BOARD.md, leaf P5-BOARD.15; decision_device-applicability-by-declared-vehicle: the evidence is register accesses derived from the sources (expectations/), not a trace of instructions"))
  (scope (count_base 1) (count_total 1) (authority execution-environment) (source "QEMU 9c88811b hw/misc/sifive_test.c, sifive_test_write")
    (comment "The one register. The device has no interrupt and no clock, and the order of the bytes is the processor's.")
    (mmio_registers "finisher"))
  (decision (id "D-FINISH-MAP") (authority execution-environment) (statement "The device has one register, at offset 0 of a region of 0x1000 bytes.") (source "QEMU 9c88811b hw/misc/sifive_test.c sifive_test_init; sifive_test_write"))
  (decision (id "D-FINISH-FIELDS") (authority execution-environment) (statement "A write of the register carries two numbers: a status in bits 0 to 15 and a code in bits 16 to 31.") (source "QEMU 9c88811b hw/misc/sifive_test.c sifive_test_write"))
  (decision (id "D-FINISH-PASS") (authority execution-environment) (statement "The status 0x5555 asks the machine to end its run, as the program wished, with the code as exit status.") (source "QEMU 9c88811b include/hw/misc/sifive_test.h FINISHER_PASS"))
  (decision (id "D-FINISH-FAIL") (authority execution-environment) (statement "The status 0x3333 asks the machine to end its run as a failure, with the code as exit status.") (source "QEMU 9c88811b include/hw/misc/sifive_test.h FINISHER_FAIL"))
  (decision (id "D-FINISH-RESET") (authority execution-environment) (statement "The status 0x7777 asks the machine for a reset. The code has no effect.") (source "QEMU 9c88811b include/hw/misc/sifive_test.h FINISHER_RESET"))
  (decision (id "D-FINISH-RESET-REACH") (authority execution-environment) (statement "What the reset of the machine sets back is the machine's to state.") (source "QEMU 9c88811b hw/misc/sifive_test.c sifive_test_write"))
  (decision (id "D-FINISH-STATUS-OTHER") (authority execution-environment) (statement "A write of the register with any other status does nothing that a program can see.") (source "QEMU 9c88811b hw/misc/sifive_test.c sifive_test_write"))
  (decision (id "D-FINISH-READ") (authority execution-environment) (statement "Every read returns 0, at any offset and after any write.") (source "QEMU 9c88811b hw/misc/sifive_test.c sifive_test_read"))
  (decision (id "D-FINISH-OFFSET-OTHER") (authority execution-environment) (statement "A write at another offset does nothing that a program can see, whatever its value.") (source "QEMU 9c88811b hw/misc/sifive_test.c sifive_test_write"))
  (decision (id "D-FINISH-WIDTH") (authority execution-environment) (statement "The device takes accesses of 2 and of 4 bytes.") (source "QEMU 9c88811b hw/misc/sifive_test.c sifive_test_ops"))
  (decision (id "D-FINISH-HALFWORD") (authority execution-environment) (statement "A 2-byte write of the register carries a status, and its code is 0.") (source "QEMU 9c88811b hw/misc/sifive_test.c sifive_test_write; sifive_test_ops"))
  (decision (id "D-FINISH-WIDTH-OTHER") (authority execution-environment) (statement "What an access of 1 or of 8 bytes does, or a misaligned one, is not specified.") (source "QEMU 9c88811b hw/misc/sifive_test.c sifive_test_ops"))
  (decision (id "D-FINISH-STOP") (authority execution-environment) (statement "How much more the program executes after it has asked, and which of two requests counts, is not specified.") (source "QEMU 9c88811b hw/misc/sifive_test.c sifive_test_write")))
