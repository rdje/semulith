# disk.s — a driver for the disk of computer-lab-v0: it reads a sector, writes one and makes it stable, and
# writes one more that it leaves to its fate.
# x10 is the number of the check in progress, and 0 when all passed.
# In RAM from x7 on: four descriptors, at 0x40 the available ring, at 0x80 the used ring, at 0xC0 a request's
# header, at 0xD0 its status, and at 0x200 the data of one sector.

      auipc x7, 1                 # 0x8000_1000
      lui   x5, 0x10001           # disk0
      lui   x6, 0x0C000           # plic0
      lui   x8, 0x0C200           # its registers for the hart in machine mode
      addi  x9, x0, 1
      jal   x0, start

go:   sb    x3, 0xD0, x7          # a status that no request ends with
      addi  x4, x4, 1             # one more request is available
      sh    x4, 0x42, x7
      sw    x0, 0x50, x5          # the disk is told
      wfi                         # and calls when it is done
      lw    x21, x8, 4            # who has called?
      lw    x22, x5, 0x60         # and why?
      sw    x22, 0x64, x5
      sw    x21, 4, x8
      lbu   x23, x7, 0xD0
      jalr  x0, x1, 0

start: addi x3, x0, -1
      addi  x4, x0, 0             # how many requests there have been
      addi  x10, x0, 1            # 1: a block device behind virtio's registers
      lw    x11, x5, 0
      lui   x12, 0x74727
      addi  x12, x12, -0x68A      # "virt"
      bne   x11, x12, done
      lw    x11, x5, 8
      addi  x12, x0, 2
      bne   x11, x12, done

      addi  x10, x0, 2            # 2: they agree about the features
      sw    x9, 0x70, x5          # ACKNOWLEDGE
      addi  x12, x0, 3
      sw    x12, 0x70, x5         # and DRIVER
      sw    x0, 0x14, x5
      lw    x11, x5, 0x10
      addi  x12, x0, 0x204        # parts of a request's data, and a flush
      bne   x11, x12, done
      addi  x12, x0, 0x200
      sw    x0, 0x24, x5
      sw    x12, 0x20, x5         # the flush alone
      sw    x9, 0x24, x5
      sw    x9, 0x20, x5          # VIRTIO_F_VERSION_1
      addi  x12, x0, 11
      sw    x12, 0x70, x5         # and FEATURES_OK
      lw    x11, x5, 0x70
      bne   x11, x12, done

      addi  x10, x0, 3            # 3: one queue, with four places
      sw    x0, 0x30, x5
      lw    x11, x5, 0x34
      addi  x12, x0, 128
      bne   x11, x12, done
      addi  x12, x0, 4
      sw    x12, 0x38, x5
      sw    x7, 0x80, x5
      sw    x0, 0x84, x5
      addi  x12, x7, 0x40
      sw    x12, 0x90, x5
      sw    x0, 0x94, x5
      addi  x16, x7, 0x80
      sw    x16, 0xA0, x5
      sw    x0, 0xA4, x5
      sw    x9, 0x44, x5
      addi  x12, x0, 15
      sw    x12, 0x70, x5         # and DRIVER_OK

      sw    x9, 4, x6             # source 1 has priority 1
      lui   x13, 0x0C002
      addi  x12, x0, 2
      sw    x12, 0, x13           # and is enabled for machine mode
      lui   x13, 1
      addi  x13, x13, -0x800      # mie.MEIE; the program waits and takes no trap
      csrrw x0, mie, x13

      addi  x12, x7, 0xC0         # the header: 16 bytes, then descriptor 1
      sd    x12, 0, x7
      lui   x12, 0x10
      addi  x12, x12, 1
      slli  x12, x12, 32
      addi  x12, x12, 16
      sd    x12, 8, x7
      addi  x12, x7, 0x200        # the data: 512 bytes for the disk to write, then descriptor 2
      sd    x12, 16, x7
      lui   x12, 0x20
      addi  x12, x12, 3
      slli  x12, x12, 32
      addi  x12, x12, 0x200
      sd    x12, 24, x7
      addi  x12, x7, 0xD0         # the status: one byte for the disk to write
      sd    x12, 32, x7
      slli  x12, x9, 33
      addi  x12, x12, 1
      sd    x12, 40, x7

      addi  x10, x0, 4            # 4: sector 1 is read, and a reservation does not outlast the disk's write
      sd    x9, 0xC8, x7
      lr.w  x14, (x16)
      jal   x1, go
      sc.w  x15, x0, (x16)
      bne   x15, x9, done
      bne   x21, x9, done
      bne   x22, x9, done
      bne   x23, x0, done
      lw    x11, x7, 0x80         # one entry in the used ring
      lui   x12, 0x10
      bne   x11, x12, done
      lw    x11, x7, 0x88         # 512 bytes and the status
      addi  x12, x0, 513
      bne   x11, x12, done
      ld    x17, x7, 0x200

      addi  x10, x0, 5            # 5: sector 2 is written
      sd    x17, 0x208, x7        # the eight bytes twice
      sw    x9, 0xC0, x7
      addi  x12, x0, 2
      sd    x12, 0xC8, x7
      sh    x9, 28, x7            # now the disk reads the data
      jal   x1, go
      bne   x23, x0, done

      addi  x10, x0, 6            # 6: and made stable
      addi  x12, x0, 4
      sw    x12, 0xC0, x7
      sd    x0, 0xC8, x7
      addi  x12, x0, 2
      sh    x12, 14, x7           # a request without data
      jal   x1, go
      bne   x23, x0, done

      addi  x10, x0, 7            # 7: sector 3 is written, and the power goes too early for it
      sw    x9, 0xC0, x7
      addi  x12, x0, 3
      sd    x12, 0xC8, x7
      sh    x9, 14, x7
      jal   x1, go
      bne   x23, x0, done
      lw    x24, x7, 0x80         # four entries now

      addi  x10, x0, 0
done: jal   x0, done
