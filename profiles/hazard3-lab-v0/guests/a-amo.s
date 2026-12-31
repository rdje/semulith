# Each atomic operation, with each ordering annotation once, and the word in memory after it.
auipc x1, 1
lui x2, 0x80000
addi x2, x2, 1
addi x3, x0, 5
sw x2, 0, x1
amoswap.w x10, x3, (x1)
lw x11, x1, 0
amoswap.w x12, x2, (x1)
lw x11, x1, 0
sw x2, 0, x1
amoadd.w.aq x10, x3, (x1)
lw x11, x1, 0
amoadd.w x12, x2, (x1)
lw x11, x1, 0
sw x2, 0, x1
amoxor.w.rl x10, x3, (x1)
lw x11, x1, 0
amoxor.w x12, x2, (x1)
lw x11, x1, 0
sw x2, 0, x1
amoand.w.aqrl x10, x3, (x1)
lw x11, x1, 0
amoand.w x12, x2, (x1)
lw x11, x1, 0
sw x2, 0, x1
amoor.w x10, x3, (x1)
lw x11, x1, 0
amoor.w x12, x2, (x1)
lw x11, x1, 0
sw x2, 0, x1
amomin.w.aq x10, x3, (x1)
lw x11, x1, 0
amomin.w x12, x2, (x1)
lw x11, x1, 0
sw x2, 0, x1
amomax.w.rl x10, x3, (x1)
lw x11, x1, 0
amomax.w x12, x2, (x1)
lw x11, x1, 0
sw x2, 0, x1
amominu.w.aqrl x10, x3, (x1)
lw x11, x1, 0
amominu.w x12, x2, (x1)
lw x11, x1, 0
sw x2, 0, x1
amomaxu.w x10, x3, (x1)
lw x11, x1, 0
amomaxu.w x12, x2, (x1)
lw x11, x1, 0
amoadd.w x0, x3, (x1)
lw x11, x1, 0
amoadd.w x3, x3, (x1)
done:
jal x0, done
