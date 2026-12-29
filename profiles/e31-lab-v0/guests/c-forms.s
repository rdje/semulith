# Each of the 27 compressed instructions of RV32C, in and between instructions of four bytes.
auipc x2, 1
c.li x8, -1
c.li x9, 31
c.lui x10, 1
c.lui x11, -32
c.addi x8, 5
c.addi x9, -32
c.nop
c.addi16sp 496
c.addi16sp -512
c.addi16sp 16
c.addi4spn x12, 1020
c.addi4spn x13, 4
c.swsp x8, 252
c.swsp x11, 0
c.lwsp x14, 252
c.lwsp x15, 0
c.sw x13, x9, 124
c.sw x13, x10, 0
c.lw x14, x13, 124
c.lw x15, x13, 0
c.mv x5, x11
c.add x5, x10
c.slli x5, 31
c.slli x11, 1
c.srli x11, 4
c.srai x9, 1
c.andi x9, -2
c.andi x9, 15
c.sub x8, x9
c.xor x8, x10
c.or x8, x9
c.and x8, x11
addi x6, x0, 3
turn:
c.addi x6, -1
c.mv x8, x6
c.bnez x8, turn
c.beqz x8, zero
addi x20, x0, 1
zero:
c.bnez x8, turn
c.beqz x9, turn
c.jal 4
c.j 6
c.jr x1                  # back to the jump above
c.nop
auipc x7, 0
c.addi x7, 10
c.jalr x7               # to the next instruction, by the register
c.nop
c.mv x16, x1
done:
jal x0, done
