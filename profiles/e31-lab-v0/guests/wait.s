# WFI with no interrupt enabled: the instruction completes and the hart waits. Nothing in this guest can end that.
addi x5, x0, 1
csrrw x0, mie, x0
wfi
addi x5, x0, 2
