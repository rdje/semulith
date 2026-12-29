# WFI in user mode: this hart does not have it there (D-WFI), and the instruction is illegal.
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
csrrw x0, mstatus, x0         # MPP is user mode
auipc x5, 0
addi x5, x5, 16
csrrw x0, mepc, x5
mret
wfi
addi x7, x0, 1
done:
jal x0, done
