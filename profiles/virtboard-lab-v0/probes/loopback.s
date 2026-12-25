# loopback.s — a driver's self-test of the serial port of virtboard-lab-v0: the port hears itself.
# x10 is the number of the check in progress, and 0 when all passed.

      lui   x5, 0x10000           # uart0

      addi  x10, x0, 1            # 1: at the other end is a terminal that is always ready
      lbu   x7, x5, 6             # MSR: CTS, DSR and DCD, and none of them has changed
      addi  x6, x0, 0xB0
      bne   x7, x6, done

      addi  x6, x0, 0x83          # 8 data bits, no parity, one stop bit, at 230,400 baud
      sb    x6, 3, x5
      addi  x6, x0, 1
      sb    x6, 0, x5
      sb    x0, 1, x5

      addi  x10, x0, 2            # 2: in loop-back the modem inputs are the part's own outputs
      addi  x6, x0, 0x1A          # MCR: loop, OUT2 and RTS
      sb    x6, 4, x5
      addi  x6, x0, 0x03          # the format is set in loop-back, so nothing arrives before it is over
      sb    x6, 3, x5
      lbu   x7, x5, 6             # MSR: DCD and CTS, and DSR has changed
      addi  x6, x0, 0x92
      bne   x7, x6, done
      lbu   x7, x5, 6             # the read above took the change away
      addi  x6, x0, 0x90
      bne   x7, x6, done

      addi  x10, x0, 3            # 3: a character sent comes back, and IIR says so
      addi  x6, x0, 0x01
      sb    x6, 1, x5             # IER: received data
      addi  x8, x0, 0x5A
      sb    x8, 0, x5
      lbu   x7, x5, 5             # LSR: it waits for its start bit
      addi  x6, x0, 0x00
      bne   x7, x6, done
      addi  x9, x0, 240           # 480 steps: more than the eleven bit times it takes
back: addi  x9, x9, -1
      bne   x9, x0, back
      lbu   x7, x5, 2             # IIR: received data
      addi  x6, x0, 0x04
      bne   x7, x6, done
      lbu   x7, x5, 0
      bne   x7, x8, done
      lbu   x7, x5, 2             # IIR: none, since the character is read
      addi  x6, x0, 0x01
      bne   x7, x6, done

      addi  x10, x0, 4            # 4: outside loop-back the port hears the line again
      sb    x0, 4, x5             # MCR
      lbu   x7, x5, 6             # MSR: as at first, and DSR has changed back
      addi  x6, x0, 0xB2
      bne   x7, x6, done
      addi  x9, x0, 220           # 440 steps: more than the 9.5 bit times to a character's arrival
line: addi  x9, x9, -1
      bne   x9, x0, line
      lbu   x7, x5, 0
      addi  x6, x0, 0x7A          # z, which waited while the port heard only itself
      bne   x7, x6, done

      addi  x10, x0, 0
done: jal   x0, done
