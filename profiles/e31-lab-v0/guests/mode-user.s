# Machine and user mode: calls from both, the return to each, and what user mode may not do.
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
# a call from machine mode, then one from user mode; the handler returns to the mode that trapped
ecall
csrrw x0, mstatus, x0         # MPP is user mode
auipc x5, 0
addi x5, x5, 16
csrrw x0, mepc, x5
mret
ecall
ebreak
# what user mode does not have
mret
csrrs x6, mstatus, x0
csrrw x6, mscratch, x5
csrrs x6, cycle, x0           # mcounteren keeps it closed
csrrs x6, 0xc85, x0
add x7, x5, x5
done:
jal x0, done
