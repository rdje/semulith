# mstatus.MPRV: machine mode's loads and stores with the rights of the mode in MPP.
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
# loads and stores of machine mode with the rights of user mode: region 1 has none, but region 0 lets everything through
auipc x2, 1
addi x9, x0, 3
lui x5, 0x20
addi x5, x5, 0
csrrs x0, mstatus, x5         # MPRV, and MPP is user mode
sw x9, 0, x2
csrrw x0, pmpcfg0, x0         # no region at all: user mode reaches nothing, and machine mode still fetches
lw x10, x2, 0
csrrs x11, mstatus, x0        # the trap put machine mode in MPP, and the return user mode
# the return to user mode keeps MPRV, as version 1.10 has it
addi x5, x0, 0x1f
csrrw x0, pmpcfg0, x5
auipc x5, 0
addi x5, x5, 16
csrrw x0, mepc, x5
mret
ecall
csrrs x12, mstatus, x0
done:
jal x0, done
