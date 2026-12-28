# boot.s — what the processor of oddboard-lab-v0 executes first (D-ODD-BOOT). It leaves the processor as firmware on
# a real board might: not as a reset does, and not as QEMU's machines do.
# The last 8 bytes of this memory hold the address of the loaded program's first instruction.

      auipc x5, 0
      addi  x5, x5, 172           # lost, below: where a trap goes until the program says otherwise
      csrrw x0, mtvec, x5
      addi  x6, x0, 0x222         # the supervisor's software, timer and external interrupt
      csrrw x0, mideleg, x6
      lui   x6, 0xb
      addi  x6, x6, 0x109         # misaligned fetch, breakpoint, ECALL from user mode, the three page faults
      csrrw x0, medeleg, x6
      addi  x6, x0, -1
      csrrw x0, mscratch, x6
      csrrw x0, sscratch, x6
      auipc x5, 1                 # this memory has 4 KiB, and the entry stands in its last 8 bytes
      ld    x5, x5, -52
      addi  x1, x0, -1            # no register but these three holds anything a program could mean
      addi  x2, x0, -1
      addi  x3, x0, -1
      addi  x4, x0, -1
      addi  x7, x0, -1
      addi  x8, x0, -1
      addi  x9, x0, -1
      addi  x10, x0, 0            # a0: the hart's number
      addi  x11, x0, 0            # a1: there is no device tree
      addi  x12, x0, -1
      addi  x13, x0, -1
      addi  x14, x0, -1
      addi  x15, x0, -1
      addi  x16, x0, -1
      addi  x17, x0, -1
      addi  x18, x0, -1
      addi  x19, x0, -1
      addi  x20, x0, -1
      addi  x21, x0, -1
      addi  x22, x0, -1
      addi  x23, x0, -1
      addi  x24, x0, -1
      addi  x25, x0, -1
      addi  x26, x0, -1
      addi  x27, x0, -1
      addi  x28, x0, -1
      addi  x29, x0, -1
      addi  x30, x0, -1
      addi  x31, x0, -1
      jalr  x0, x5, 0             # x5, t0: the program's first instruction
lost: jal   x0, lost              # a trap before the program has set mtvec ends here
