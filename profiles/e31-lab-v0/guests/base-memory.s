# Loads and stores of each width, at each place in a word, with offsets of both signs.
auipc x1, 1
addi x2, x1, 16
lui x3, 0x81828
addi x3, x3, 900
lui x4, 0x7f010
addi x4, x4, -128
sw x3, 0, x2
sw x4, -4, x2
sw x3, 2044, x2
sw x4, -2048, x2
lw x5, x2, 0
lw x6, x2, -4
lw x7, x2, 2044
lw x8, x2, -2048
lb x9, x2, 0
lbu x10, x2, 0
lb x11, x2, -4
lbu x12, x2, -4
lb x9, x2, 1
lbu x10, x2, 1
lb x11, x2, -3
lbu x12, x2, -3
lb x9, x2, 2
lbu x10, x2, 2
lb x11, x2, -2
lbu x12, x2, -2
lb x9, x2, 3
lbu x10, x2, 3
lb x11, x2, -1
lbu x12, x2, -1
lh x13, x2, 0
lhu x14, x2, 0
lh x15, x2, -4
lhu x16, x2, -4
lh x13, x2, 2
lhu x14, x2, 2
lh x15, x2, -2
lhu x16, x2, -2
sb x4, 0, x2
lw x17, x2, 0
sb x4, 1, x2
lw x17, x2, 0
sb x4, 2, x2
lw x17, x2, 0
sb x4, 3, x2
lw x17, x2, 0
sh x3, 0, x2
lw x18, x2, 0
sh x3, 2, x2
lw x18, x2, 0
# the base register is the destination, and x0 is
lw x2, x2, 0
lw x0, x1, 16
sw x0, 20, x1
lw x19, x1, 20
done:
jal x0, done
