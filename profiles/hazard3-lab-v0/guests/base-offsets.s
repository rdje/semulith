# Every bit of every offset by itself: an encoding with two of them exchanged lands somewhere else. The bytes are the stores' own numbers.
lui x2, 0x80004
addi x3, x0, 1
sb x3, 1, x2
addi x3, x0, 2
sb x3, 2, x2
addi x3, x0, 3
sb x3, 4, x2
addi x3, x0, 4
sb x3, 8, x2
addi x3, x0, 5
sb x3, 16, x2
addi x3, x0, 6
sb x3, 32, x2
addi x3, x0, 7
sb x3, 64, x2
addi x3, x0, 8
sb x3, 128, x2
addi x3, x0, 9
sb x3, 256, x2
addi x3, x0, 10
sb x3, 512, x2
addi x3, x0, 11
sb x3, 1024, x2
addi x3, x0, 12
sb x3, -2048, x2
lbu x4, x2, 1
lbu x4, x2, 2
lbu x4, x2, 4
lbu x4, x2, 8
lbu x4, x2, 16
lbu x4, x2, 32
lbu x4, x2, 64
lbu x4, x2, 128
lbu x4, x2, 256
lbu x4, x2, 512
lbu x4, x2, 1024
lbu x4, x2, -2048
# a far jump goes to a place where the guest has put C.JR x1, which comes back; a near one goes over words that nothing reaches
lui x5, 0x8
addi x5, x5, 0x82
jal x1, 32
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
bge x5, x0, 32
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
jal x1, 16
.word 0
.word 0
.word 0
bge x5, x0, 16
.word 0
.word 0
.word 0
jal x1, 8
.word 0
bge x5, x0, 8
.word 0
jal x1, 6
.half 0
bge x5, x0, 6
.half 0
auipc x6, 0
lui x7, 8
add x7, x7, x6
sh x5, 16, x7
jal x1, 32768
auipc x6, 0
lui x7, 4
add x7, x7, x6
sh x5, 16, x7
jal x1, 16384
auipc x6, 0
lui x7, 2
add x7, x7, x6
sh x5, 16, x7
jal x1, 8192
auipc x6, 0
lui x7, 1
add x7, x7, x6
sh x5, 16, x7
jal x1, 4096
auipc x6, 0
lui x7, 1
srli x7, x7, 1
add x7, x7, x6
sh x5, 20, x7
jal x1, 2048
auipc x6, 0
addi x1, x6, 28
lui x7, 1
srli x7, x7, 1
add x7, x7, x6
sh x5, 24, x7
beq x0, x0, 2048
auipc x6, 0
addi x7, x0, 1024
add x7, x7, x6
sh x5, 16, x7
jal x1, 1024
auipc x6, 0
addi x1, x6, 24
addi x7, x0, 1024
add x7, x7, x6
sh x5, 20, x7
beq x0, x0, 1024
auipc x6, 0
addi x7, x0, 512
add x7, x7, x6
sh x5, 16, x7
jal x1, 512
auipc x6, 0
addi x1, x6, 24
addi x7, x0, 512
add x7, x7, x6
sh x5, 20, x7
beq x0, x0, 512
auipc x6, 0
addi x7, x0, 256
add x7, x7, x6
sh x5, 16, x7
jal x1, 256
auipc x6, 0
addi x1, x6, 24
addi x7, x0, 256
add x7, x7, x6
sh x5, 20, x7
beq x0, x0, 256
auipc x6, 0
addi x7, x0, 128
add x7, x7, x6
sh x5, 16, x7
jal x1, 128
auipc x6, 0
addi x1, x6, 24
addi x7, x0, 128
add x7, x7, x6
sh x5, 20, x7
beq x0, x0, 128
auipc x6, 0
addi x7, x0, 64
add x7, x7, x6
sh x5, 16, x7
jal x1, 64
auipc x6, 0
addi x1, x6, 24
addi x7, x0, 64
add x7, x7, x6
sh x5, 20, x7
beq x0, x0, 64
done:
jal x0, done
