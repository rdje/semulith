# Zba and Zbs: sums with a shifted register, and single bits by a register and by a number.
lui x5, 0xc0000
addi x5, x5, 3
lui x6, 0x55aa1
addi x6, x6, 564
sh1add x7, x5, x6
sh1add x8, x6, x5
sh2add x7, x5, x6
sh2add x8, x6, x5
sh3add x7, x5, x6
sh3add x8, x6, x5
addi x9, x0, 0
bclr x10, x6, x9
bext x11, x6, x9
binv x12, x6, x9
bset x13, x6, x9
addi x9, x0, 2
bclr x10, x6, x9
bext x11, x6, x9
binv x12, x6, x9
bset x13, x6, x9
addi x9, x0, 31
bclr x10, x6, x9
bext x11, x6, x9
binv x12, x6, x9
bset x13, x6, x9
addi x9, x0, 37
bclr x10, x6, x9
bext x11, x6, x9
binv x12, x6, x9
bset x13, x6, x9
addi x9, x0, -1
bclr x10, x6, x9
bext x11, x6, x9
binv x12, x6, x9
bset x13, x6, x9
bclri x14, x6, 0
bexti x15, x6, 0
binvi x16, x6, 0
bseti x17, x6, 0
bclri x14, x6, 4
bexti x15, x6, 4
binvi x16, x6, 4
bseti x17, x6, 4
bclri x14, x6, 31
bexti x15, x6, 31
binvi x16, x6, 31
bseti x17, x6, 31
bset x15, x0, x5
bext x0, x6, x9
done:
jal x0, done
