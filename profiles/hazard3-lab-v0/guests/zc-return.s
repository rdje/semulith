# Zcmp: functions that save their registers, call one another and return, with and without a zero as their result.
auipc x2, 1
addi x8, x0, 5
addi x9, x0, 6
addi x10, x0, 7
jal x1, outer
addi x11, x10, 0
jal x1, inner
addi x12, x10, 1
jal x0, done
outer:
cm.push 6, 1
addi x8, x10, 1
addi x9, x8, 1
jal x1, inner
add x10, x10, x8
cm.popret 6, 1
inner:
cm.push 5, 0
addi x8, x0, 99
addi x10, x0, 98
cm.popretz 5, 0
done:
jal x0, done
