# refusals.s — where the memory of netboard-lab-v0 ends, and what its devices refuse.
# x10 is the number of the check in progress, and 0 when all passed.
# Each refused access must trap with its own cause and change nothing.

      jal   x5, start             # x5: the handler's address, which is the next instruction
      csrrs x28, mcause, x0       # the handler keeps the cause and steps over the access
      csrrs x29, mepc, x0
      addi  x29, x29, 4
      csrrw x0, mepc, x29
      mret
start: csrrw x0, mtvec, x5
      lui   x5, 0x10010           # uart0
      lui   x6, 0x10020           # eth0
      addi  x8, x0, 1
      slli  x8, x8, 31            # the first byte of RAM
      slli  x9, x8, 1             # the first byte after it

      addi  x10, x0, 1            # 1: the last doubleword of RAM holds what is stored
      sd    x9, -8, x9
      ld    x7, x9, -8
      bne   x7, x9, done

      addi  x10, x0, 2            # 2: a load past the end is a load access fault, cause 5
      addi  x28, x0, 0
      ld    x7, x9, 0
      addi  x11, x0, 5
      bne   x28, x11, done

      addi  x10, x0, 3            # 3: a store below the start is a store access fault, cause 7
      addi  x28, x0, 0
      sd    x0, -8, x8
      addi  x12, x0, 7
      bne   x28, x12, done

      addi  x10, x0, 4            # 4: the serial port refuses a byte and a doubleword
      addi  x28, x0, 0
      lbu   x7, x5, 0x18
      bne   x28, x11, done
      addi  x28, x0, 0
      sd    x9, 0x08, x5
      bne   x28, x12, done

      addi  x10, x0, 5            # 5: and both halves of the atomic extension
      addi  x7, x5, 0x18
      addi  x28, x0, 0
      lr.w  x13, (x7)
      bne   x28, x11, done
      addi  x28, x0, 0
      amoadd.w x13, x8, (x7)
      bne   x28, x12, done

      addi  x10, x0, 6            # 6: so does the network chip, and a halfword too
      addi  x28, x0, 0
      lhu   x7, x6, 0x64
      bne   x28, x11, done
      addi  x7, x6, 0x64
      addi  x28, x0, 0
      amoswap.w x13, x8, (x7)
      bne   x28, x12, done

      addi  x10, x0, 7            # 7: a word across two registers is misaligned, cause 4,
                                  #    and the processor traps before it asks the chip
      addi  x28, x0, 0
      lw    x7, x6, 0x66
      addi  x11, x0, 4
      bne   x28, x11, done

      addi  x10, x0, 8            # 8: nothing above changed the serial port
      lw    x7, x5, 0x18
      addi  x11, x0, 289
      bne   x7, x11, done
      lw    x7, x5, 0x08
      bne   x7, x0, done

      addi  x10, x0, 0
done: jal   x0, done
