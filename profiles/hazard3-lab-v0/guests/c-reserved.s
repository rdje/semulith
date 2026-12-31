# The 16-bit words that a 32-bit hart without floating point reserves. Each is followed by C.NOP, so that four bytes on is right.
# Traps go to the handler, which reads the cause and goes on four bytes after the instruction that trapped.
auipc x1, 0
addi x1, x1, 64
csrrw x0, mtvec, x1
jal x0, start
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
handler:                    # 64 bytes in: mtvec needs that alignment
csrrs x28, mcause, x0
csrrs x29, 0x343, x0
csrrs x30, mepc, x0
addi x30, x30, 4
csrrw x0, mepc, x30
mret
start:
c.ebreak
c.nop
# reserved: zero, C.ADDI4SPN of nothing, C.LWSP to x0, C.ADDI16SP of 0, C.LUI of 0, C.JR of x0
.half 0x0000
c.nop
.half 0x0004
c.nop
.half 0x4002
c.nop
.half 0x6101
c.nop
.half 0x6281
c.nop
.half 0x8002
c.nop
# RV64C's and the floating-point forms: C.LD, C.SD, C.LDSP, C.FLD, C.FLW, C.SUBW, C.ADDW; shifts by 32 and more
.half 0x2000
c.nop
.half 0x6000
c.nop
.half 0xe000
c.nop
.half 0x6402
c.nop
.half 0x2002
c.nop
.half 0xe002
c.nop
.half 0xa000
c.nop
.half 0x9c01
c.nop
.half 0x9c21
c.nop
.half 0x9001
c.nop
.half 0x9401
c.nop
.half 0x1082
c.nop
# hints that change nothing: C.LI to x0, C.MV to x0, C.SLLI by 0
.half 0x4005
.half 0x8016
.half 0x0082
done:
jal x0, done
