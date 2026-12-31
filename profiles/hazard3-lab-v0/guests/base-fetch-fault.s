# A jump to where nothing answers: the fetch faults at the target, and the jump itself has completed, link and all.
auipc x1, 0
addi x1, x1, 64
csrrw x0, mtvec, x1
lui x5, 0x40000
jalr x6, x5, 256
addi x7, x0, 1
resume:
addi x8, x0, 2
jal x0, done
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
handler:                    # 64 bytes in
csrrs x28, mcause, x0
csrrs x29, 0x343, x0
csrrs x30, mepc, x0
addi x31, x6, 4
jalr x0, x31, 0
done:
jal x0, done
