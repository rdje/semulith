# refusals.s — where the memory of virtboard-lab-v0 ends, and what its devices refuse.
# x10 is the number of the check in progress, and 0 when all passed.
# Each refused access must trap with its own cause and change nothing.

      jal   x5, start             # x5: the handler's address, which is the next instruction
      csrrs x28, mcause, x0       # the handler keeps the cause and steps over the access
      csrrs x29, mepc, x0
      addi  x29, x29, 4
      csrrw x0, mepc, x29
      mret
start: csrrw x0, mtvec, x5
      lui   x5, 0x10000           # uart0
      lui   x6, 0x02000           # clint0
      lui   x15, 0x00100          # test0
      addi  x11, x0, 5            # the cause of a load access fault
      addi  x12, x0, 7            # the cause of a store access fault
      lui   x9, 0x08800
      slli  x9, x9, 4             # the first byte after RAM
      addi  x8, x0, 1
      slli  x8, x8, 31            # the first byte of RAM

      addi  x10, x0, 1            # 1: the last doubleword of RAM holds what is stored
      sd    x9, -8, x9
      ld    x7, x9, -8
      bne   x7, x9, done

      addi  x10, x0, 2            # 2: nothing answers past its end or below its start
      addi  x28, x0, 0
      ld    x7, x9, 0
      bne   x28, x11, done
      addi  x28, x0, 0
      sd    x0, -8, x8
      bne   x28, x12, done

      addi  x10, x0, 3            # 3: the serial port takes one byte and no more
      addi  x28, x0, 0
      lhu   x7, x5, 0
      bne   x28, x11, done
      addi  x28, x0, 0
      sw    x12, 0, x5
      bne   x28, x12, done

      addi  x10, x0, 4            # 4: and its region ends after eight registers
      addi  x28, x0, 0
      lbu   x7, x5, 8
      bne   x28, x11, done

      addi  x10, x0, 5            # 5: the timer block refuses a byte, a halfword, and both
                                  #    halves of the atomic extension
      addi  x28, x0, 0
      lbu   x7, x6, 0
      bne   x28, x11, done
      addi  x28, x0, 0
      sh    x12, 4, x6          # at a reserved offset
      bne   x28, x12, done
      addi  x28, x0, 0
      lr.w  x13, (x6)
      bne   x28, x11, done
      addi  x28, x0, 0
      amoadd.w x13, x8, (x6)
      bne   x28, x12, done

      addi  x10, x0, 6            # 6: msip takes a word and no doubleword
      addi  x28, x0, 0
      sd    x12, 0, x6
      bne   x28, x12, done

      addi  x10, x0, 7            # 7: hart 1 does not exist: its msip reads 0 and takes nothing
      sw    x12, 4, x6
      lw    x7, x6, 4
      bne   x7, x0, done

      addi  x10, x0, 8            # 8: the test device refuses a byte and a doubleword
      addi  x28, x0, 0
      lbu   x7, x15, 0
      bne   x28, x11, done
      addi  x28, x0, 0
      sd    x12, 0, x15
      bne   x28, x12, done

      addi  x10, x0, 9            # 9: a doubleword at half of one is misaligned, cause 4, and the
                                  #    processor traps before it asks the timer block
      lui   x7, 0x02004
      addi  x28, x0, 0
      ld    x7, x7, 4
      addi  x11, x0, 4
      bne   x28, x11, done

      addi  x10, x0, 10           # 10: nothing above changed a device
      lbu   x7, x5, 3             # LCR
      bne   x7, x0, done
      lw    x7, x6, 0             # msip
      bne   x7, x0, done

      addi  x10, x0, 0
done: jal   x0, done
