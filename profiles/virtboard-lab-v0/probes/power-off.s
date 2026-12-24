# power-off.s — a program on virtboard-lab-v0 says that it passed, and the board ends its run.
# x10 is the number of the check in progress, and 0 when all passed.

      lui   x5, 0x00100           # test0 (D-VIRT-MEMORY-MAP)

      addi  x10, x0, 1            # 1: the register reads 0
      lw    x7, x5, 0
      bne   x7, x0, done

      addi  x10, x0, 2            # 2: a status with no meaning asks for nothing
      addi  x6, x0, 0x123
      sw    x6, 0, x5
      lhu   x7, x5, 0
      bne   x7, x0, done

      addi  x10, x0, 0
      lui   x6, 0x5
      addi  x6, x6, 0x555
      sw    x6, 0, x5             # 0x5555: passed, with code 0
done: jal   x0, done
