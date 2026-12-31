# Zcmp: every list of registers is stored below the stack pointer and loaded again, with each size of a frame.
auipc x2, 1
addi x1, x0, 257
addi x8, x0, 264
addi x9, x0, 265
addi x18, x0, 274
addi x19, x0, 275
addi x20, x0, 276
addi x21, x0, 277
addi x22, x0, 278
addi x23, x0, 279
addi x24, x0, 280
addi x25, x0, 281
addi x26, x0, 282
addi x27, x0, 283
cm.push 4, 0
cm.push 5, 1
cm.push 6, 2
cm.push 7, 3
cm.push 8, 0
cm.push 9, 1
cm.push 10, 2
cm.push 11, 3
cm.push 12, 0
cm.push 13, 1
cm.push 14, 2
cm.push 15, 3
# what lies where: the last frame, from its lowest word up
lw x5, x2, 44
lw x5, x2, 48
lw x5, x2, 52
lw x5, x2, 56
lw x5, x2, 60
lw x5, x2, 64
lw x5, x2, 68
lw x5, x2, 72
lw x5, x2, 76
lw x5, x2, 80
lw x5, x2, 84
lw x5, x2, 88
lw x5, x2, 92
lw x5, x2, 96
lw x5, x2, 100
lw x5, x2, 104
lw x5, x2, 108
addi x1, x0, 0
addi x8, x0, 0
addi x9, x0, 0
addi x18, x0, 0
addi x19, x0, 0
addi x20, x0, 0
addi x21, x0, 0
addi x22, x0, 0
addi x23, x0, 0
addi x24, x0, 0
addi x25, x0, 0
addi x26, x0, 0
addi x27, x0, 0
cm.pop 15, 3
cm.pop 14, 2
cm.pop 13, 1
cm.pop 12, 0
cm.pop 11, 3
cm.pop 10, 2
cm.pop 9, 1
cm.pop 8, 0
cm.pop 7, 3
cm.pop 6, 2
cm.pop 5, 1
cm.pop 4, 0
done:
jal x0, done
