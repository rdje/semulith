# loopback.s — a driver's self-test of the LAN9118 of netboard-lab-v0: the PHY returns what the chip sends.
# x10 is the number of the check in progress, and 0 when all passed.
# Nothing may reach the wire.

      lui   x5, 0x10020           # eth0 (D-BOARD-MEMORY-MAP)
      lui   x12, 0x80000          # MAC_CSR_CMD: busy, a write
      lui   x13, 0xC0000          # and busy, a read

      addi  x10, x0, 1            # 1: the byte order, read first because writes wait for a read
      lw    x6, x5, 0x64          # BYTE_TEST
      lui   x7, 0x87654
      addi  x7, x7, 0x321
      bne   x6, x7, done

      addi  x10, x0, 2            # 2: the PHY takes the loopback bit
      lui   x14, 0x4
      addi  x14, x14, 0x100       # Basic Control: loopback, full duplex, no negotiation
      addi  x6, x14, 0
      addi  x7, x12, 7            # MII_DATA
      jal   x1, mac
      lui   x6, 0x1
      addi  x6, x6, -2045         # MII_ACC: PHY 1, register 0, a write, busy: 0x0803
      addi  x7, x12, 6
      jal   x1, mac
      lui   x6, 0x1
      addi  x6, x6, -2047         # the same register, a read: 0x0801
      addi  x7, x12, 6
      jal   x1, mac
      addi  x7, x13, 7
      jal   x1, get
      bne   x6, x14, done

      addi  x10, x0, 3            # 3: the station address, and both directions on
      addi  x6, x0, 0x100
      addi  x7, x12, 2            # ADDRH
      jal   x1, mac
      addi  x6, x0, 2
      addi  x7, x12, 3            # ADDRL
      jal   x1, mac
      lui   x6, 0x100
      addi  x6, x6, 0xC           # MAC_CR: full duplex, TXEN, RXEN
      addi  x7, x12, 1
      jal   x1, mac
      addi  x6, x0, 2             # TX_CFG: TX_ON
      sw    x6, 0x70, x5

      auipc x8, 1                 # a buffer in RAM, past the program: a frame to itself
      addi  x6, x0, 2
      sw    x6, 0, x8
      lui   x6, 0x20
      addi  x6, x6, 0x100
      sw    x6, 4, x8
      lui   x6, 0x1000
      sw    x6, 8, x8
      lui   x6, 0x100B
      addi  x6, x6, 0x588
      sw    x6, 12, x8
      lui   x6, 0x5040            # then 46 bytes that count from 0; the first two are above
      addi  x6, x6, 0x302
      lui   x7, 0x4040
      addi  x7, x7, 0x404
      addi  x9, x0, 11
      addi  x14, x8, 16
fill: sw    x6, 0, x14
      add   x6, x6, x7
      addi  x14, x14, 4
      addi  x9, x9, -1
      bne   x9, x0, fill

      addi  x10, x0, 4            # 4: the frame leaves, and its status says so
      lui   x6, 3
      addi  x6, x6, 60            # command A: the first and last buffer, 60 bytes
      sw    x6, 0x20, x5
      lui   x6, 0x90
      addi  x6, x6, 60            # command B: tag 9, 60 bytes
      sw    x6, 0x20, x5
      addi  x9, x0, 15
      addi  x14, x8, 0
give: lw    x6, x14, 0
      sw    x6, 0x20, x5
      addi  x14, x14, 4
      addi  x9, x9, -1
      bne   x9, x0, give
left: lw    x6, x5, 0x80          # TX_FIFO_INF: a status word
      srli  x6, x6, 16
      beq   x6, x0, left
      lw    x6, x5, 0x48          # TX_STATUS: tag 9, no error
      lui   x7, 0x90
      bne   x6, x7, done

      addi  x10, x0, 5            # 5: it is back, whole and good
      lw    x6, x5, 0x7C          # RX_FIFO_INF
      srli  x6, x6, 16
      beq   x6, x0, done
      lw    x6, x5, 0x40          # RX_STATUS
      lui   x7, 0x400
      addi  x7, x7, 0x20
      bne   x6, x7, done
      addi  x9, x0, 15
      addi  x14, x8, 0
same: lw    x6, x5, 0x00          # RX_DATA
      lw    x7, x14, 0
      bne   x6, x7, done
      addi  x14, x14, 4
      addi  x9, x9, -1
      bne   x9, x0, same
      lw    x6, x5, 0x00          # its check sequence

      addi  x10, x0, 6            # 6: neither side reported an error, and nothing was dropped
      lw    x6, x5, 0x58          # INT_STS: TXE is bit 13, RXE bit 14
      lui   x7, 0x6
      and   x6, x6, x7
      bne   x6, x0, done
      lw    x6, x5, 0xA0          # RX_DROP
      bne   x6, x0, done

      lui   x6, 0x3               # Basic Control as at reset: the loopback ends
      addi  x7, x12, 7
      jal   x1, mac
      lui   x6, 0x1
      addi  x6, x6, -2045
      addi  x7, x12, 6
      jal   x1, mac
      addi  x10, x0, 0
done: jal   x0, done

mac:  sw    x6, 0xA8, x5          # MAC_CSR_DATA, then the command in x7, until it is done
      sw    x7, 0xA4, x5
busy: lw    x7, x5, 0xA4
      blt   x7, x0, busy
      jalr  x0, x1, 0

get:  sw    x7, 0xA4, x5          # the command in x7, then its data in x6
wait: lw    x7, x5, 0xA4
      blt   x7, x0, wait
      lw    x6, x5, 0xA8
      jalr  x0, x1, 0
