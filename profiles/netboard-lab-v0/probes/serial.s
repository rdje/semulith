# serial.s — find the serial port of netboard-lab-v0 by its reset values, then use it.
# x10 is the number of the check in progress, and 0 when all passed.

      lui   x5, 0x10010           # uart0 (D-BOARD-MEMORY-MAP)

      addi  x10, x0, 1            # 1: the divisor is the one a reset leaves
      lw    x6, x5, 0x18          # div
      addi  x7, x0, 289
      bne   x6, x7, done

      addi  x10, x0, 2            # 2: both directions are off
      lw    x6, x5, 0x08          # txctrl
      bne   x6, x0, done
      lw    x6, x5, 0x0C          # rxctrl
      bne   x6, x0, done

      addi  x10, x0, 3            # 3: the transmitter turns on, and reports room below its mark
      lui   x7, 0x10
      addi  x7, x7, 1             # txcnt = 1, txen = 1
      sw    x7, 0x08, x5
      lw    x6, x5, 0x08
      bne   x6, x7, done
      lw    x6, x5, 0x14          # ip: txwm alone
      addi  x7, x0, 1
      bne   x6, x7, done

      lui   x8, 0xA7
      addi  x8, x8, -1169         # "ok\n", first character lowest: 0x0A6B6F
print: lw   x6, x5, 0x00          # txdata: negative while the queue is full
      blt   x6, x0, print
      andi  x7, x8, 0xFF
      sw    x7, 0x00, x5
      srli  x8, x8, 8
      bne   x8, x0, print

      addi  x10, x0, 4            # 4: two characters come in, and go back out
      addi  x6, x0, 1
      sw    x6, 0x0C, x5          # rxen
      addi  x9, x0, 2
echo: lw    x7, x5, 0x04          # rxdata: negative while nothing waits
      blt   x7, x0, echo
room: lw    x6, x5, 0x00
      blt   x6, x0, room
      sw    x7, 0x00, x5
      addi  x9, x9, -1
      bne   x9, x0, echo

      addi  x10, x0, 5            # 5: and there is no third
      lw    x6, x5, 0x04
      bge   x6, x0, done

      addi  x10, x0, 0
done: jal   x0, done
