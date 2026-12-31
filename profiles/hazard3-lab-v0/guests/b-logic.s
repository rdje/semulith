# Zbb and Zbkb with two registers: complements, the smaller and the larger, rotations and packing.
lui x5, 0x80000
addi x5, x5, 1
lui x6, 0x7fff1
addi x6, x6, -203
andn x7, x5, x6
andn x8, x6, x5
orn x7, x5, x6
orn x8, x6, x5
xnor x7, x5, x6
xnor x8, x6, x5
min x7, x5, x6
min x8, x6, x5
minu x7, x5, x6
minu x8, x6, x5
max x7, x5, x6
max x8, x6, x5
maxu x7, x5, x6
maxu x8, x6, x5
rol x7, x5, x6
rol x8, x6, x5
ror x7, x5, x6
ror x8, x6, x5
pack x7, x5, x6
pack x8, x6, x5
packh x7, x5, x6
packh x8, x6, x5
# only the low five bits of an amount count
addi x9, x0, -28
rol x10, x6, x9
ror x11, x6, x9
rori x12, x6, 0
rori x12, x6, 1
rori x12, x6, 17
rori x12, x6, 31
# one register against itself, and the results that nobody keeps
andn x13, x6, x6
orn x14, x6, x6
xnor x15, x6, x6
min x0, x5, x6
ror x0, x5, x6
pack x6, x6, x6
done:
jal x0, done
