# Zbb and Zbkb with one register: counting, extending, and moving bytes and bits.
addi x5, x0, 0
clz x6, x5
ctz x7, x5
cpop x8, x5
sext.b x9, x5
sext.h x10, x5
orc.b x11, x5
rev8 x12, x5
brev8 x13, x5
zip x14, x5
unzip x15, x5
addi x5, x0, 1
clz x6, x5
ctz x7, x5
cpop x8, x5
sext.b x9, x5
sext.h x10, x5
orc.b x11, x5
rev8 x12, x5
brev8 x13, x5
zip x14, x5
unzip x15, x5
lui x5, 0x80000
clz x6, x5
ctz x7, x5
cpop x8, x5
sext.b x9, x5
sext.h x10, x5
orc.b x11, x5
rev8 x12, x5
brev8 x13, x5
zip x14, x5
unzip x15, x5
lui x5, 0xf08
addi x5, x5, 400
clz x6, x5
ctz x7, x5
cpop x8, x5
sext.b x9, x5
sext.h x10, x5
orc.b x11, x5
rev8 x12, x5
brev8 x13, x5
zip x14, x5
unzip x15, x5
lui x5, 0x12345
addi x5, x5, 1656
clz x6, x5
ctz x7, x5
cpop x8, x5
sext.b x9, x5
sext.h x10, x5
orc.b x11, x5
rev8 x12, x5
brev8 x13, x5
zip x14, x5
unzip x15, x5
addi x5, x0, -1
clz x6, x5
ctz x7, x5
cpop x8, x5
sext.b x9, x5
sext.h x10, x5
orc.b x11, x5
rev8 x12, x5
brev8 x13, x5
zip x14, x5
unzip x15, x5
clz x5, x5
rev8 x0, x6
done:
jal x0, done
