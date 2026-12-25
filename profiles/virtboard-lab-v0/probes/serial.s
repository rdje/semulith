# serial.s — find the serial port of virtboard-lab-v0 as a driver does, then use it.
# x10 is the number of the check in progress, and 0 when all passed.
# One step is one tick of the clock, so the number of steps says which characters have moved.

      lui   x5, 0x10000           # uart0 (D-VIRT-MEMORY-MAP); its registers are one byte apart

      addi  x10, x0, 1            # 1: the scratch register holds a byte
      addi  x6, x0, 0xA5
      sb    x6, 7, x5
      lbu   x7, x5, 7
      bne   x7, x6, done

      addi  x10, x0, 2            # 2: a reset leaves no interrupt pending and nothing to send
      lbu   x7, x5, 2             # IIR
      addi  x6, x0, 0x01
      bne   x7, x6, done
      lbu   x7, x5, 5             # LSR: THRE and TEMT
      addi  x6, x0, 0x60
      bne   x7, x6, done

      addi  x10, x0, 3            # 3: 8 data bits, no parity, one stop bit, at 230,400 baud
      addi  x6, x0, 0x83
      sb    x6, 3, x5             # LCR, with the divisor in reach
      addi  x6, x0, 1
      sb    x6, 0, x5             # DLL
      sb    x0, 1, x5             # DLM
      lbu   x7, x5, 0
      bne   x7, x6, done
      addi  x6, x0, 0x03
      sb    x6, 3, x5             # LCR, with the divisor out of reach
      lbu   x7, x5, 3
      bne   x7, x6, done

      addi  x10, x0, 4            # 4: the part has FIFOs, which is what makes it a 16550
      addi  x6, x0, 0x07
      sb    x6, 2, x5             # FCR: enable both, and clear them
      lbu   x7, x5, 2             # IIR
      addi  x6, x0, 0xC1
      bne   x7, x6, done

      addi  x10, x0, 5            # 5: three characters go in one after the other: "ok\n"
      addi  x6, x0, 0x6F
      sb    x6, 0, x5
      addi  x6, x0, 0x6B
      sb    x6, 0, x5
      addi  x6, x0, 0x0A
      sb    x6, 0, x5
      lbu   x7, x5, 5             # LSR: some are waiting still
      bne   x7, x0, done

      addi  x9, x0, 700           # 1,400 steps: all three leave, and two arrive
wait: addi  x9, x9, -1
      bne   x9, x0, wait

      addi  x10, x0, 6            # 6: the two that arrived go back out
      lbu   x7, x5, 5             # LSR: DR, THRE and TEMT
      addi  x6, x0, 0x61
      bne   x7, x6, done
      lbu   x7, x5, 0
      sb    x7, 0, x5
      lbu   x7, x5, 0
      sb    x7, 0, x5
      lbu   x7, x5, 5             # LSR: there is no third, and one waits to be sent
      bne   x7, x0, done

      addi  x10, x0, 0
done: jal   x0, done
