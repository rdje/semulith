;; linux-gate.sexp — what this system declares to the `LINUX` gate (schema/linux-gate.sexp, P6-LINUX.8). The report is generated/systems/alpine-on-virtboard/LINUX-REPORT.md.

(linux-gate (system "alpine-on-virtboard")
  (statement "An unmodified firmware, kernel and root archive on the second board: a cold boot to a shell, a session in it, a reboot, and a power off."))

(shown (step init) (line "=== userspace: process 1 ===") (statement "The first program runs as process 1. It is this project's, a shell script of the distribution's own shell."))
(shown (step init) (line "files that hold the bytes they were built with: 83 of 83") (statement "Every file of the root archive reached it unchanged."))
(shown (step shell) (line "Linux riscv64 answers on /dev/ttyS0") (statement "The shell answers a typed command, on the serial port."))
(shown (step guest-program) (line "a program typed by hand: 42") (statement "A program that is in no archive was typed, stored and run."))
(shown (step guest-program) (line "floating point: 1.6444341918274 1.4142135623731 2.71828182845905 1.3051185938087") (statement "The distribution's awk computes in double precision."))
(shown (step scheduling) (line "the timer took the hart from both busy programs") (statement "By the kernel's own count, two programs that never wait were both interrupted."))
(shown (step reboot) (line "reboot: Restarting system") (statement "`reboot -f` in the shell reaches the board through the firmware, and the machine starts again from its cold state."))
(shown (step shutdown) (line "=== powering off ===") (statement "The first program powers the machine off, and the command ends with status 0."))

(open (axis L-BOOT) (owner "P6-LINUX.1") (statement "The run by a landed commit, from an empty download store, is recorded next."))
(open (axis L-BOARD) (owner "P5-BOARD.20") (statement "The board waits for its processor's version 3 and for its own decision."))

(limit (statement "One kernel, one configuration, one hart, one console. No network, no disk and no graphics: the board has none."))
(limit (statement "Each instruction takes one tick of the board's clock, so nothing here says how fast a real machine is."))
(limit (statement "The same bytes twice show that the model has no hidden input. They do not show that another host gives them; the runs were made on one arm64 Mac."))
(limit (statement "The kernel and the firmware are downloads pinned by hash. This project did not build them and has not read all of their source."))
