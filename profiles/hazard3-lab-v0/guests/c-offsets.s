# Every bit of every offset of the 16-bit forms by itself; the 32-bit loads read what they stored.
lui x2, 0x80004
lui x9, 0x80005
lui x5, 0x8
addi x5, x5, 0x82
addi x8, x0, 1
c.swsp x8, 4
c.sw x9, x8, 4
addi x8, x0, 2
c.swsp x8, 8
c.sw x9, x8, 8
addi x8, x0, 3
c.swsp x8, 16
c.sw x9, x8, 16
addi x8, x0, 4
c.swsp x8, 32
c.sw x9, x8, 32
addi x8, x0, 5
c.swsp x8, 64
c.sw x9, x8, 64
addi x8, x0, 6
c.swsp x8, 128
lw x10, x2, 4
c.lwsp x11, 4
lw x10, x9, 4
c.lw x12, x9, 4
lw x10, x2, 8
c.lwsp x11, 8
lw x10, x9, 8
c.lw x12, x9, 8
lw x10, x2, 16
c.lwsp x11, 16
lw x10, x9, 16
c.lw x12, x9, 16
lw x10, x2, 32
c.lwsp x11, 32
lw x10, x9, 32
c.lw x12, x9, 32
lw x10, x2, 64
c.lwsp x11, 64
lw x10, x9, 64
c.lw x12, x9, 64
lw x10, x2, 128
c.lwsp x11, 128
c.addi4spn x13, 4
c.addi4spn x13, 8
c.addi4spn x13, 16
c.addi4spn x13, 32
c.addi4spn x13, 64
c.addi4spn x13, 128
c.addi4spn x13, 256
c.addi4spn x13, 512
c.addi16sp 16
c.addi16sp 32
c.addi16sp 64
c.addi16sp 128
c.addi16sp 256
c.addi16sp -512
c.li x8, 0
c.li x9, 1
c.jal 64
.half 0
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
.word 0
.word 0
.word 0
c.j 64
.half 0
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
.word 0
.word 0
.word 0
c.beqz x8, 64
.half 0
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
.word 0
.word 0
.word 0
c.bnez x9, 64
.half 0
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
.word 0
.word 0
.word 0
c.jal 32
.half 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
c.j 32
.half 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
c.beqz x8, 32
.half 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
c.bnez x9, 32
.half 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
c.jal 16
.half 0
.word 0
.word 0
.word 0
c.j 16
.half 0
.word 0
.word 0
.word 0
c.beqz x8, 16
.half 0
.word 0
.word 0
.word 0
c.bnez x9, 16
.half 0
.word 0
.word 0
.word 0
c.jal 8
.half 0
.word 0
c.j 8
.half 0
.word 0
c.beqz x8, 8
.half 0
.word 0
c.bnez x9, 8
.half 0
.word 0
c.jal 4
.half 0
c.j 4
.half 0
c.beqz x8, 4
.half 0
c.bnez x9, 4
.half 0
auipc x6, 0
addi x7, x0, 1024
add x7, x7, x6
sh x5, 16, x7
c.jal 1024
auipc x6, 0
addi x1, x6, 22
addi x7, x0, 1024
add x7, x7, x6
sh x5, 20, x7
c.j 1024
auipc x6, 0
addi x7, x0, 512
add x7, x7, x6
sh x5, 16, x7
c.jal 512
auipc x6, 0
addi x1, x6, 22
addi x7, x0, 512
add x7, x7, x6
sh x5, 20, x7
c.j 512
auipc x6, 0
addi x7, x0, 256
add x7, x7, x6
sh x5, 16, x7
c.jal 256
auipc x6, 0
addi x1, x6, 22
addi x7, x0, 256
add x7, x7, x6
sh x5, 20, x7
c.j 256
auipc x6, 0
addi x7, x0, 128
add x7, x7, x6
sh x5, 16, x7
c.jal 128
auipc x6, 0
addi x1, x6, 22
addi x7, x0, 128
add x7, x7, x6
sh x5, 20, x7
c.j 128
auipc x6, 0
addi x1, x6, 22
addi x7, x0, 128
add x7, x7, x6
sh x5, 20, x7
c.beqz x8, 128
auipc x6, 0
addi x1, x6, 22
addi x7, x0, 128
add x7, x7, x6
sh x5, 20, x7
c.bnez x9, 128
done:
jal x0, done
