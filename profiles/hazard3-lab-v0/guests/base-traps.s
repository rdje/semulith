# The base's traps: calls, breakpoints, misaligned and absent memory, and words that are no instruction.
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
addi x5, x0, 7
ecall
ebreak
# misaligned: each width, each place, loads and stores
auipc x2, 1
lh x5, x2, 1
lh x5, x2, 3
lhu x5, x2, 1
lw x5, x2, 1
lw x5, x2, 2
lw x5, x2, 3
sh x5, 1, x2
sw x5, 2, x2
sw x5, 3, x2
lw x6, x2, 0
# nothing answers at 0x40000000: loads and a store
lui x10, 0x40000
lw x5, x10, 0
lb x0, x10, 0
sw x5, 0, x10
# words that no instruction has: funct7, funct3, the 64-bit base's ld and addiw, a floating-point load, all ones
.word 0x40001033
.word 0x00003003
.word 0x0000001b
.word 0x02005013
.word 0x00002007
.word 0xffffffff
.word 0x10200073
.word 0x12000073
done:
jal x0, done
