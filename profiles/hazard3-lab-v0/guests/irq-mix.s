# The core's own interrupts with its other parts: behind an instruction of 16 bits, with the counters running, a list of
# registers on the handler's stack, and a region that binds the handler without a lock.
auipc x1, 0
addi x1, x1, 16
csrrw x0, mtvec, x1
jal x0, start
handler:
csrrs x5, mcause, x0
bge x5, x0, fault
csrrs x20, minstret, x0      # the interrupt itself is no instruction
csrrs x21, mcycle, x0        # and takes a step
csrrs x22, mepc, x0          # no multiple of four
cm.push 5, 0                 # x1 and x8 below the stack pointer
csrrs x23, 0xbe4, x0         # ends the force
lw x24, x2, 0                # the stack
sw x24, -36, x2              # refused: the region below holds machine mode as well
lw x25, x2, -36              # reading is allowed
csrrwi x0, 0xbd0, 0
sw x24, -36, x2              # nothing binds machine mode now
lw x25, x2, -36
cm.pop 5, 0
csrrs x26, mepc, x0          # the refused store is the last trap: what follows restores the first
csrrw x0, mepc, x22
lui x27, 0x00002
addi x27, x27, -1920
csrrs x0, mstatus, x27       # back to machine mode, with interrupts
mret
fault:
csrrs x28, 0xbe5, x0         # preempt stays, and the flag for the return is off
csrrs x29, mepc, x0
addi x29, x29, 4
csrrw x0, mepc, x29
mret
start:
lui x2, 0x80001
lui x8, 0x12345
sw x8, -52, x2
lui x5, 0x20000
addi x5, x5, 0x3f3           # the 32 bytes from 0x80000fc0 on
csrrw x0, pmpaddr0, x5
addi x5, x0, 0x1c            # for reading alone
csrrw x0, pmpcfg0, x5
csrrwi x0, 0xbd0, 1
lui x5, 0x00010
addi x5, x5, 3
csrrw x0, 0xbe0, x5          # line 48
lui x5, 0x00001
addi x5, x5, -2048
csrrw x0, mie, x5
csrrwi x0, mcountinhibit, 0
csrrwi x0, mcycle, 0
csrrwi x0, minstret, 0
csrrsi x0, mstatus, 8
lui x5, 0x00010
addi x5, x5, 3
c.nop
csrrw x0, 0xbe2, x5          # forces it, at an address that is no multiple of four
c.nop
csrrs x30, 0xbe5, x0
csrrs x31, minstret, x0
done:
jal x0, done
