# Zcb: bytes and halfwords with their short offsets, the widenings, the complement and the product.
auipc x8, 1
addi x9, x8, 0
lui x10, 0x8081f
addi x10, x10, 755
sw x10, 0, x8
c.lbu x11, x8, 0
c.lbu x11, x8, 1
c.lbu x11, x8, 2
c.lbu x11, x8, 3
c.lh x12, x8, 0
c.lh x12, x8, 2
c.lhu x12, x8, 0
c.lhu x12, x8, 2
lui x13, 0xffffa
addi x13, x13, 434
c.sb x13, x8, 0
lw x14, x9, 0
c.sb x13, x8, 1
lw x14, x9, 0
c.sb x13, x8, 2
lw x14, x9, 0
c.sb x13, x8, 3
lw x14, x9, 0
c.sh x13, x8, 0
lw x14, x9, 0
c.sh x13, x8, 2
lw x14, x9, 0
lui x15, 0x1234f
addi x15, x15, 1703
c.zext.b x15
lui x15, 0x1234f
addi x15, x15, 1703
c.sext.b x15
lui x15, 0x1234f
addi x15, x15, 1703
c.zext.h x15
lui x15, 0x1234f
addi x15, x15, 1703
c.sext.h x15
lui x15, 0x1234f
addi x15, x15, 1703
c.not x15
lui x15, 0x8
addi x15, x15, -128
c.zext.b x15
lui x15, 0x8
addi x15, x15, -128
c.sext.b x15
lui x15, 0x8
addi x15, x15, -128
c.zext.h x15
lui x15, 0x8
addi x15, x15, -128
c.sext.h x15
lui x15, 0x8
addi x15, x15, -128
c.not x15
lui x15, 0x10
addi x15, x15, 1
addi x14, x0, -3
c.mul x15, x14
c.mul x15, x15
done:
jal x0, done
