# bounds.s — what the interrupt controller, the disk and the network card of computer-lab-v0 refuse, and what is not there.
# x10 is the number of the check in progress, and 0 when all passed.
# Each refused access must trap with its own cause and change nothing.

      jal   x5, start             # x5: the handler's address, which is the next instruction
      csrrs x28, mcause, x0       # the handler keeps the cause and steps over the access
      csrrs x29, mepc, x0
      addi  x29, x29, 4
      csrrw x0, mepc, x29
      mret
start: csrrw x0, mtvec, x5
      lui   x5, 0x10001           # disk0
      lui   x6, 0x0C000           # plic0
      addi  x11, x0, 5            # the cause of a load access fault
      addi  x12, x0, 7            # the cause of a store access fault

      addi  x10, x0, 1            # 1: the controller takes words alone
      addi  x28, x0, 0
      lbu   x7, x6, 4
      bne   x28, x11, done
      addi  x28, x0, 0
      ld    x7, x6, 8
      bne   x28, x11, done
      addi  x28, x0, 0
      sh    x12, 4, x6
      bne   x28, x12, done
      addi  x28, x0, 0
      sd    x12, 8, x6
      bne   x28, x12, done
      addi  x28, x0, 0
      lr.w  x7, (x6)
      bne   x28, x11, done

      addi  x10, x0, 2            # 2: a priority has three bits, and there is no source 0 and no source 96
      addi  x13, x0, -1
      sw    x13, 0x17C, x6
      lw    x7, x6, 0x17C
      addi  x14, x0, 7
      bne   x7, x14, done
      sw    x13, 0x180, x6
      lw    x7, x6, 0x180
      bne   x7, x0, done
      lui   x15, 0x0C002
      sw    x13, 0, x15
      lw    x16, x15, 0
      addi  x14, x0, -2
      bne   x16, x14, done

      addi  x10, x0, 3            # 3: nothing answers past the end of either region
      lui   x15, 0x0C600
      addi  x28, x0, 0
      lw    x7, x15, 0
      bne   x28, x11, done
      lui   x15, 0x10003
      addi  x28, x0, 0
      sw    x12, 0, x15
      bne   x28, x12, done

      addi  x10, x0, 4            # 4: a register of the disk is a word, and nothing on the board is a doubleword of it
      addi  x28, x0, 0
      lhu   x7, x5, 0
      bne   x28, x11, done
      addi  x28, x0, 0
      sb    x12, 0x70, x5
      bne   x28, x12, done
      addi  x28, x0, 0
      ld    x7, x5, 0x100
      bne   x28, x11, done
      addi  x28, x0, 0
      amoadd.w x7, x12, (x5)
      bne   x28, x12, done

      addi  x10, x0, 5            # 5: its configuration space has bytes and halves too: 258 sectors
      lbu   x7, x5, 0x100
      lbu   x8, x5, 0x101
      lhu   x9, x5, 0x100
      lw    x17, x5, 0x104        # and no more
      slli  x8, x8, 8
      add   x7, x7, x8
      bne   x7, x9, done
      bne   x17, x0, done

      addi  x10, x0, 6            # 6: there is one queue
      addi  x13, x0, 1
      sw    x13, 0x30, x5
      lw    x7, x5, 0x34
      bne   x7, x0, done

      addi  x10, x0, 7            # 7: nothing above changed either device
      lw    x7, x6, 4
      bne   x7, x0, done
      lw    x7, x5, 0x70
      bne   x7, x0, done

      addi  x10, x0, 8            # 8: the network card is as strict, and its address has bytes and halves
      lui   x5, 0x10002
      addi  x28, x0, 0
      lhu   x7, x5, 0
      bne   x28, x11, done
      addi  x28, x0, 0
      sb    x12, 0x70, x5
      bne   x28, x12, done
      addi  x28, x0, 0
      ld    x7, x5, 0x100
      bne   x28, x11, done
      addi  x28, x0, 0
      amoadd.w x7, x12, (x5)
      bne   x28, x12, done
      lbu   x7, x5, 0x100
      addi  x13, x0, 2
      bne   x7, x13, done
      lhu   x7, x5, 0x104
      addi  x13, x0, 0x14C
      bne   x7, x13, done
      lw    x7, x5, 0x70
      bne   x7, x0, done

      addi  x10, x0, 0
done: jal   x0, done
