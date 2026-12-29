# Branches taken and not taken, both ways, and jumps. x20 to x25 are written only if a transfer goes wrong.
addi x1, x0, -1
addi x2, x0, 1
addi x3, x0, 1
beq x2, x3, over0
addi x20, x0, 1
over0:
bne x1, x2, over1
addi x21, x0, 1
over1:
blt x1, x2, over2
addi x22, x0, 1
over2:
bge x2, x1, over3
addi x23, x0, 1
over3:
bltu x2, x1, over4
addi x24, x0, 1
over4:
bgeu x1, x2, over5
addi x25, x0, 1
over5:
beq x1, x2, wrong
bne x2, x3, wrong
blt x2, x1, wrong
bge x1, x2, wrong
bltu x1, x2, wrong
bgeu x2, x1, wrong
blt x2, x3, wrong
bltu x2, x3, wrong
bge x2, x3, equal
addi x20, x0, 2
equal:
bgeu x2, x3, equal2
addi x21, x0, 2
equal2:
# a loop of three turns: a branch backwards
addi x4, x0, 3
loop:
addi x4, x4, -1
bne x4, x0, loop
jal x5, ahead
addi x22, x0, 2
back:
jal x0, on
ahead:
jal x6, back
on:
# a computed jump: the lowest bit of the sum is cleared, and the link may be the base
auipc x7, 0
jalr x7, x7, 13
addi x23, x0, 2
auipc x8, 0
addi x8, x8, 24
jalr x0, x8, -4
addi x24, x0, 2
addi x24, x0, 3
addi x25, x0, 0
jal x0, done
wrong:
addi x26, x0, 1
done:
jal x0, done
