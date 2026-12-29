# The counters that machine mode opens to user mode.
# Traps go to the handler, which reads the cause and goes on four bytes after the instruction that trapped.
auipc x1, 0
addi x1, x1, 64
csrrw x0, mtvec, x1
jal x0, start
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
handler:                    # 64 bytes in: mtvec needs that alignment
csrrs x28, mcause, x0
csrrs x29, mtval, x0
csrrs x30, mepc, x0
addi x30, x30, 4
csrrw x0, mepc, x30
mret
start:
addi x5, x0, -1
csrrw x0, pmpaddr0, x5
addi x5, x0, 0x1f
csrrw x0, pmpcfg0, x5      # one region over everything, all rights
addi x5, x0, 5
csrrw x0, mcounteren, x5      # opens cycle and instret
csrrw x0, mstatus, x0         # MPP is user mode
auipc x5, 0
addi x5, x5, 16
csrrw x0, mepc, x5
mret
csrrs x6, cycle, x0
csrrs x7, instret, x0
csrrs x8, 0xc80, x0
csrrs x9, 0xc82, x0
csrrs x10, 0xc03, x0          # the event counter stays closed
csrrs x11, 0xc01, x0          # and there is no time
done:
jal x0, done
