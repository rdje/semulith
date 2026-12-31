# The interrupt controller and user mode: its registers are for machine mode, and with mstatus.MIE clear no interrupt comes in
# user mode either (erratum RP2350-E7). The table of handlers has the external interrupt in place 11.
auipc x1, 0
addi x1, x1, 65            # 64 bytes on, with a table
csrrw x0, mtvec, x1
jal x0, start
addi x0, x0, 0
addi x0, x0, 0
addi x0, x0, 0
addi x0, x0, 0
addi x0, x0, 0
addi x0, x0, 0
addi x0, x0, 0
addi x0, x0, 0
addi x0, x0, 0
addi x0, x0, 0
addi x0, x0, 0
addi x0, x0, 0
jal x0, exception          # place 0: every exception
addi x0, x0, 0
addi x0, x0, 0
addi x0, x0, 0
addi x0, x0, 0
addi x0, x0, 0
addi x0, x0, 0
addi x0, x0, 0
addi x0, x0, 0
addi x0, x0, 0
addi x0, x0, 0
external:                  # place 11
csrrs x20, mcause, x0
csrrs x21, mstatus, x0
csrrs x22, mepc, x0
csrrs x23, 0xbe4, x0       # the read ends the force
csrrs x24, 0xbe5, x0
mret
exception:
addi x25, x25, 1
csrrs x26, mcause, x0
csrrs x27, mepc, x0
addi x27, x27, 4
csrrw x0, mepc, x27
addi x28, x0, 7
bne x25, x28, back
addi x29, x0, 0x80         # the seventh time, the return lets interrupts in
csrrs x0, mstatus, x29
jal x0, leave
back:
addi x29, x0, 0x80
csrrc x0, mstatus, x29
leave:
mret
start:
addi x5, x0, -1
csrrw x0, pmpaddr7, x5
lui x5, 0x1f000
csrrw x0, pmpcfg1, x5      # user mode may do everything
lui x5, 0x40000
addi x5, x5, 2
csrrw x0, 0xbe0, x5
csrrw x0, 0xbe2, x5        # line 46 is enabled and pending
lui x5, 0x00001
addi x5, x5, -2048
csrrw x0, mie, x5
csrrs x6, mip, x0
auipc x7, 0
addi x7, x7, 16
csrrw x0, mepc, x7
mret                       # to user mode: MPP is 3 after a reset, so this first one stays in machine mode
lui x5, 0x00002
addi x5, x5, -1920          # MPP and MPIE: to user mode, and no interrupt there yet
csrrc x0, mstatus, x5
auipc x7, 0
addi x7, x7, 16
csrrw x0, mepc, x7
mret
csrrs x8, 0xbe0, x0        # six illegal instructions
csrrs x8, 0xbe1, x0
csrrs x8, 0xbe2, x0
csrrs x8, 0xbe3, x0
csrrs x8, 0xbe4, x0
csrrs x8, 0xbe5, x0
ecall                      # the seventh exception
addi x9, x0, 1             # the interrupt comes before this one
done:
jal x0, done
