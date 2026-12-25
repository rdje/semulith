# interrupts.s — the way of an interrupt on computer-lab-v0: from the serial port through plic0 to the hart in
# machine mode, and to the signal for supervisor mode.
# x10 is the number of the check in progress, and 0 when all passed.

      jal   x5, start             # x5: the handler's address, which is the next instruction
      csrrs x28, mcause, x0       # the handler claims the request and does not complete it
      lw    x29, x8, 4
      mret
start: csrrw x0, mtvec, x5
      lui   x5, 0x10000           # uart0
      lui   x6, 0x0C000           # plic0
      lui   x7, 0x0C002           # its enable bits, for machine mode and 0x80 further for supervisor mode
      lui   x8, 0x0C200           # its other registers for machine mode
      lui   x9, 0x0C201           # and for supervisor mode
      addi  x11, x0, 3
      sw    x11, 40, x6           # source 10 has priority 3
      addi  x12, x0, 0x400
      sw    x12, 0, x7            # and is enabled for machine mode
      lui   x13, 1
      addi  x13, x13, -0x800
      csrrw x0, mie, x13          # mie.MEIE
      csrrsi x0, mstatus, 8       # mstatus.MIE

      addi  x10, x0, 1            # 1: the serial port calls because it has nothing to send
      addi  x13, x0, 2
      sb    x13, 1, x5            # IER.ETBEI
      addi  x13, x0, 1
      slli  x13, x13, 63
      addi  x13, x13, 11
      bne   x28, x13, done
      addi  x13, x0, 10
      bne   x29, x13, done

      addi  x10, x0, 2            # 2: a completion counts only where the source is enabled
      addi  x15, x0, 0x200        # mip.SEIP
      sw    x0, 0, x7
      sw    x12, 0x80, x7         # from machine mode to supervisor mode
      sw    x29, 4, x8
      csrrs x14, mip, x0
      andi  x14, x14, 0x200
      bne   x14, x0, done

      addi  x10, x0, 3            # 3: the line is still high, so the source asks again
      sw    x29, 4, x9
      csrrs x14, mip, x0
      andi  x14, x14, 0x200
      bne   x14, x15, done

      addi  x10, x0, 4            # 4: a threshold of 3 silences it, and a claim gets it all the same
      sw    x11, 0, x9
      csrrs x14, mip, x0
      andi  x14, x14, 0x200
      bne   x14, x0, done
      lw    x16, x9, 4
      bne   x16, x13, done

      addi  x10, x0, 5            # 5: the serial port is asked for its reason and lets go
      lbu   x17, x5, 2            # IIR
      sw    x16, 4, x9
      sw    x0, 0, x9
      lw    x18, x9, 4
      bne   x18, x0, done
      lui   x20, 0x0C001
      lw    x19, x20, 0           # no request waits
      bne   x19, x0, done

      addi  x10, x0, 0
done: jal   x0, done
