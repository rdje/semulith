# The core's own h3.bextm and h3.bextmi: 1 to 8 bits from any place. The last operand is the number of bits less one.
lui x5, 0xa5c39
addi x5, x5, 1777
h3.bextmi x6, x5, 0, 0
h3.bextmi x7, x5, 0, 1
h3.bextmi x8, x5, 0, 2
h3.bextmi x9, x5, 0, 3
h3.bextmi x10, x5, 0, 4
h3.bextmi x11, x5, 0, 5
h3.bextmi x12, x5, 0, 6
h3.bextmi x13, x5, 0, 7
h3.bextmi x6, x5, 3, 0
h3.bextmi x7, x5, 3, 1
h3.bextmi x8, x5, 3, 2
h3.bextmi x9, x5, 3, 3
h3.bextmi x10, x5, 3, 4
h3.bextmi x11, x5, 3, 5
h3.bextmi x12, x5, 3, 6
h3.bextmi x13, x5, 3, 7
h3.bextmi x6, x5, 28, 0
h3.bextmi x7, x5, 28, 1
h3.bextmi x8, x5, 28, 2
h3.bextmi x9, x5, 28, 3
h3.bextmi x10, x5, 28, 4
h3.bextmi x11, x5, 28, 5
h3.bextmi x12, x5, 28, 6
h3.bextmi x13, x5, 28, 7
addi x14, x0, -27
h3.bextm x15, x5, x14, 0
h3.bextm x16, x5, x14, 1
h3.bextm x17, x5, x14, 2
h3.bextm x18, x5, x14, 3
h3.bextm x19, x5, x14, 4
h3.bextm x20, x5, x14, 5
h3.bextm x21, x5, x14, 6
h3.bextm x22, x5, x14, 7
h3.bextm x5, x5, x5, 7
h3.bextmi x0, x6, 1, 1
done:
jal x0, done
