# What this hart does not have: each access is an illegal instruction. Delegation and supervisor mode, the time, event counters
# for user mode, breakpoints, debug mode, and the registers of the core's own extensions, which are not modelled yet (D-NOT-YET).
auipc x1, 0
addi x1, x1, 16
csrrw x0, mtvec, x1
jal x0, start
handler:                    # reads the cause and goes on four bytes after the instruction that trapped
csrrs x28, mcause, x0
csrrs x29, 0x343, x0
csrrs x30, mepc, x0
addi x30, x30, 4
csrrw x0, mepc, x30
mret
start:
csrrs x6, 0x100, x0
csrrs x6, 0x180, x0
csrrs x6, 0x302, x0
csrrs x6, 0x303, x0
csrrs x6, 0x3c0, x0
csrrs x6, 0x747, x0
csrrs x6, 0xc01, x0
csrrs x6, 0xc81, x0
csrrs x6, 0xc03, x0
csrrs x6, 0xc83, x0
csrrs x6, 0x7a0, x0
csrrs x6, 0x7a1, x0
csrrs x6, 0x7a4, x0
csrrs x6, 0x7b0, x0
csrrs x6, 0xbd0, x0
csrrs x6, 0xbe0, x0
csrrs x6, 0xbe1, x0
csrrs x6, 0xbe5, x0
csrrs x6, 0xbf0, x0
csrrs x6, 0xbf1, x0
csrrs x6, 0xfff, x0
# the read-only ones: a write traps, and setting no bits is no write
csrrw x6, 0xf12, x0
csrrs x6, 0xf12, x0
csrrsi x6, 0xf12, 1
csrrw x6, 0xf15, x0
csrrs x6, 0xf15, x0
csrrsi x6, 0xf15, 1
csrrw x6, 0xc00, x0
csrrs x6, 0xc00, x0
csrrsi x6, 0xc00, 1
csrrw x6, 0xc82, x0
csrrs x6, 0xc82, x0
csrrsi x6, 0xc82, 1
done:
jal x0, done
