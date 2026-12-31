# The six forms of an access, on mscratch: what comes back, what is stored, and what x0 or a zero leaves alone.
lui x5, 0xf0f01
addi x5, x5, 564
lui x6, 0xff10
addi x6, x6, -1
csrrw x7, mscratch, x5
csrrs x8, mscratch, x6
csrrc x9, mscratch, x5
csrrwi x10, mscratch, 21
csrrsi x11, mscratch, 10
csrrci x12, mscratch, 3
csrrs x13, mscratch, x0
csrrc x14, mscratch, x0
csrrsi x15, mscratch, 0
csrrci x16, mscratch, 0
csrrw x0, mscratch, x6
csrrw x6, mscratch, x6
csrrw x17, mscratch, x0
csrrwi x0, mscratch, 31
csrrs x18, mscratch, x0
done:
jal x0, done
