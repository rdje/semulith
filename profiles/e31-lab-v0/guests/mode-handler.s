# A handler at a multiple of 4 that is no multiple of 64. Turned into a table of handlers, the address loses the bits below 64, for good.
auipc x1, 0
addi x1, x1, 20
csrrw x0, mtvec, x1
ecall
addi x5, x0, 1               # the trap passes over this one
csrrs x6, mepc, x0           # 20 bytes in: the handler
csrrsi x7, mtvec, 1
csrrci x8, mtvec, 1
csrrs x9, mtvec, x0
done:
jal x0, done
