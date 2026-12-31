# Load-reserved and store-conditional: success, the failures, a loop, and their traps.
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
csrrs x29, 0x343, x0
csrrs x30, mepc, x0
addi x30, x30, 4
csrrw x0, mepc, x30
mret
start:
auipc x2, 1
addi x3, x0, 9
# a pair that succeeds, and a second store that has no reservation left
lr.w x5, (x2)
sc.w x6, x3, (x2)
lw x7, x2, 0
sc.w x6, x5, (x2)
lw x7, x2, 0
# a reservation on another word: the store fails and ends it
addi x4, x2, 4
lr.w.aq x5, (x2)
sc.w x8, x3, (x4)
sc.w x9, x3, (x2)
# a store by the hart itself between the two leaves the reservation
lr.w x5, (x2)
sw x3, 0, x4
sc.w.rl x10, x5, (x2)
# a loop that adds one
again:
lr.w x5, (x2)
addi x5, x5, 1
sc.w x6, x5, (x2)
bne x6, x0, again
lw x7, x2, 0
# misaligned, and where nothing answers
addi x4, x2, 2
lr.w x5, (x4)
sc.w x5, x3, (x4)
amoadd.w x5, x3, (x4)
lui x10, 0x40000
lr.w x5, (x10)
amoswap.w x5, x3, (x10)
lw x7, x2, 0
done:
jal x0, done
