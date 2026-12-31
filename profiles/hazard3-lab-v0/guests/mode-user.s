# Machine and user mode: calls from both, the return to each, and what user mode may not do.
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
addi x5, x0, -1
csrrw x0, pmpaddr7, x5
lui x5, 0x1f000
csrrw x0, pmpcfg1, x5        # region 7: everything, all rights
ecall
csrrw x0, mstatus, x0        # MPP is user mode
auipc x5, 0
addi x5, x5, 16
csrrw x0, mepc, x5
mret
ecall
ebreak
c.ebreak
c.nop
mret
csrrs x6, mstatus, x0
csrrw x6, mscratch, x5
csrrs x6, mcountinhibit, x0
csrrs x6, cycle, x0          # mcounteren keeps it closed
csrrs x6, 0xc82, x0
csrrs x6, 0xf14, x0
.word 0
.word 0xffffffff
add x7, x5, x5
done:
jal x0, done
