# timer.s — the clock of virtboard-lab-v0, and the two interrupts of its timer block.
# x10 is the number of the check in progress, and 0 when all passed.
# One step is one tick, so mtime is the number of steps before the one that reads it.

      jal   x5, start             # x5: the handler's address, which is the next instruction
      csrrs x28, mcause, x0       # the handler keeps the cause and takes both reasons away
      sd    x9, 0, x7             # mtimecmp
      sw    x0, 0, x6             # msip
      mret
start: csrrw x0, mtvec, x5
      lui   x6, 0x02000           # clint0, where hart 0's msip is
      lui   x7, 0x02004           # hart 0's mtimecmp
      lui   x8, 0x0200C           # mtime is the last doubleword before this
      addi  x9, x0, -1            # a time that never comes

      addi  x10, x0, 1            # 1: mtimecmp holds 0 after power-on
      ld    x11, x7, 0
      bne   x11, x0, done

      addi  x10, x0, 2            # 2: the program's time and the block's are one clock
      csrrs x12, time, x0
      ld    x11, x8, -8
      sub   x11, x11, x12
      addi  x13, x0, 1
      bne   x11, x13, done

      addi  x10, x0, 3            # 3: a word reaches one half of mtimecmp
      sw    x9, 4, x7
      sw    x9, 0, x7
      ld    x11, x7, 0
      bne   x11, x9, done

      addi  x10, x0, 4            # 4: the timer wakes a program that waits
      addi  x13, x0, 0x80         # mie.MTIE
      csrrw x0, mie, x13
      csrrsi x0, mstatus, 8       # mstatus.MIE
      addi  x13, x0, 100
      sd    x13, 0, x7
      wfi
      addi  x13, x0, 1
      slli  x13, x13, 63
      addi  x14, x13, 7
      bne   x28, x14, done

      addi  x10, x0, 5            # 5: a program interrupts itself
      addi  x15, x0, 8            # mie.MSIE
      csrrw x0, mie, x15
      addi  x15, x0, 1
      sw    x15, 0, x6
      addi  x14, x13, 3
      bne   x28, x14, done

      addi  x10, x0, 6            # 6: msip has one bit
      csrrw x0, mie, x0
      sw    x9, 0, x6
      lw    x11, x6, 0
      sw    x0, 0, x6
      bne   x11, x15, done

      addi  x10, x0, 7            # 7: mtime can be set, and the program's time moves with it
      sd    x0, -8, x8
      csrrs x12, time, x0
      ld    x11, x8, -8
      bne   x12, x15, done
      addi  x15, x0, 2
      bne   x11, x15, done

      addi  x10, x0, 0
done: jal   x0, done
