# User mode may wait, but not while mstatus.TW is set. The last instruction that runs is the wait itself.
auipc x1, 0
addi x1, x1, 16
csrrw x0, mtvec, x1
jal x0, start
handler:                    # reads the cause and goes on four bytes later; after a call from user mode it stays in machine mode
csrrs x28, mcause, x0
csrrs x30, mepc, x0
addi x30, x30, 4
addi x27, x0, 8
beq x28, x27, stay
csrrw x0, mepc, x30
mret
stay:
jalr x0, x30, 0
start:
addi x5, x0, -1
csrrw x0, pmpaddr7, x5
lui x5, 0x1f000
csrrw x0, pmpcfg1, x5        # region 7: everything, all rights
lui x6, 0x200
csrrs x0, mstatus, x6        # TW
lui x5, 2
addi x5, x5, -2048
csrrc x0, mstatus, x5        # MPP is user mode
auipc x5, 0
addi x5, x5, 16
csrrw x0, mepc, x5
mret
wfi                          # an illegal instruction: the handler goes on behind it
addi x7, x0, 1
ecall
csrrc x0, mstatus, x6
lui x5, 2
addi x5, x5, -2048
csrrc x0, mstatus, x5        # MPP is user mode
auipc x5, 0
addi x5, x5, 16
csrrw x0, mepc, x5
mret
wfi
done:
jal x0, done
