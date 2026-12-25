# network.s — a driver for the network card of computer-lab-v0: it loses a packet, receives one, sends one and
# receives the answer.
# x10 is the number of the check in progress, and 0 when all passed.
# In RAM from x7 on, for the queue that receives: four descriptors, at 0x40 the available ring, at 0x80 the used
# ring; from x18 on the same for the queue that sends. At x7 + 0x1C0 the header of the packet that is sent, at 0x1D2
# the packet, at 0x200 a buffer in one part, and at 0x800 and 0x810 one in two.

      auipc x7, 1                 # 0x8000_1000
      lui   x5, 0x10002           # net0
      lui   x6, 0x0C000           # plic0
      lui   x8, 0x0C200           # its registers for the hart in machine mode
      addi  x9, x0, 1
      addi  x18, x7, 0x100
      jal   x0, start

queue: sw   x13, 0x30, x5         # queue x13, with its parts from x14 on
      lw    x11, x5, 0x34
      bne   x11, x17, done
      sw    x12, 0x38, x5
      sw    x14, 0x80, x5
      sw    x0, 0x84, x5
      addi  x15, x14, 0x40
      sw    x15, 0x90, x5
      sw    x0, 0x94, x5
      addi  x15, x14, 0x80
      sw    x15, 0xA0, x5
      sw    x0, 0xA4, x5
      sw    x9, 0x44, x5
      jalr  x0, x1, 0

calls: wfi                        # until the card calls
      lw    x21, x8, 4            # who has called?
      lw    x22, x5, 0x60         # and why?
      sw    x22, 0x64, x5
      sw    x21, 4, x8
      jalr  x0, x1, 0

start: addi x10, x0, 1            # 1: a network card behind virtio's registers
      lw    x11, x5, 0
      lui   x12, 0x74727
      addi  x12, x12, -0x68A      # "virt"
      bne   x11, x12, done
      lw    x11, x5, 8
      bne   x11, x9, done

      addi  x10, x0, 2            # 2: they agree about the features
      sw    x9, 0x70, x5          # ACKNOWLEDGE
      addi  x12, x0, 3
      sw    x12, 0x70, x5         # and DRIVER
      sw    x0, 0x14, x5
      lw    x11, x5, 0x10
      addi  x12, x0, 0x20         # an address of its own, and nothing else
      bne   x11, x12, done
      sw    x9, 0x14, x5
      lw    x11, x5, 0x10
      bne   x11, x9, done
      sw    x0, 0x24, x5
      sw    x12, 0x20, x5
      sw    x9, 0x24, x5
      sw    x9, 0x20, x5          # VIRTIO_F_VERSION_1
      addi  x12, x0, 11
      sw    x12, 0x70, x5         # and FEATURES_OK
      lw    x11, x5, 0x70
      bne   x11, x12, done

      addi  x10, x0, 3            # 3: its address, which is the sender's in the packet
      lw    x11, x5, 0x100
      lui   x12, 0x4D455
      addi  x12, x12, 0x302
      bne   x11, x12, done
      lhu   x13, x5, 0x104
      addi  x12, x0, 0x14C
      bne   x13, x12, done
      sw    x11, 0x1D8, x7
      sh    x13, 0x1DC, x7
      addi  x12, x0, -1           # to everybody
      sh    x12, 0x1D2, x7
      sw    x12, 0x1D4, x7
      lui   x12, 0xB              # the type 0x88B5, for experiments
      addi  x12, x12, 0x588
      sh    x12, 0x1DE, x7
      lui   x12, 7                # and two letters: "hi"
      addi  x12, x12, -0x698
      sh    x12, 0x1E0, x7

      addi  x10, x0, 4            # 4: two queues, with four places each
      addi  x17, x0, 128
      addi  x12, x0, 4
      addi  x13, x0, 0
      addi  x14, x7, 0
      jal   x1, queue
      addi  x13, x0, 1
      addi  x14, x18, 0
      jal   x1, queue
      addi  x12, x0, 15
      sw    x12, 0x70, x5         # and DRIVER_OK

      addi  x10, x0, 5            # 5: a packet comes now, finds no buffer and is lost
      sw    x9, 8, x6             # source 2 has priority 1
      lui   x13, 0x0C002
      addi  x12, x0, 4
      sw    x12, 0, x13           # and is enabled for machine mode
      lui   x13, 1
      addi  x13, x13, -0x800      # mie.MEIE; the program waits and takes no trap
      csrrw x0, mie, x13
      lw    x11, x5, 0x60
      bne   x11, x0, done
      lw    x11, x7, 0x80
      bne   x11, x0, done

      addi  x10, x0, 6            # 6: the next one finds one
      addi  x12, x7, 0x200        # descriptor 0: 1,526 bytes for the card to write
      sd    x12, 0, x7
      addi  x12, x0, 2
      slli  x12, x12, 32
      addi  x12, x12, 1526
      sd    x12, 8, x7
      lui   x15, 1                # descriptor 1: 12 bytes, then descriptor 2
      addi  x15, x15, -0x800
      add   x15, x15, x7
      sd    x15, 16, x7
      lui   x12, 0x20
      addi  x12, x12, 3
      slli  x12, x12, 32
      addi  x12, x12, 12
      sd    x12, 24, x7
      addi  x12, x15, 0x10        # and 1,514 more
      sd    x12, 32, x7
      addi  x12, x0, 2
      sh    x12, 0x42, x7         # two buffers are available
      sh    x9, 0x46, x7          # and the second begins at descriptor 1
      slli  x12, x12, 32
      addi  x12, x12, 1514
      sd    x12, 40, x7
      sw    x0, 0x50, x5
      jal   x1, calls
      lw    x11, x7, 0x80         # one entry in the used ring
      lui   x12, 0x10
      bne   x11, x12, done
      lw    x23, x7, 0x88         # how many bytes
      lw    x11, x7, 0x208        # the end of the header: one buffer
      bne   x11, x12, done
      lhu   x19, x7, 0x21A        # and the two letters

      addi  x10, x0, 7            # 7: a packet is sent, its header and itself in two parts
      addi  x12, x7, 0x1C0
      sd    x12, 0, x18
      lui   x12, 0x10
      addi  x12, x12, 1
      slli  x12, x12, 32
      addi  x12, x12, 12
      sd    x12, 8, x18
      addi  x12, x7, 0x1D2
      sd    x12, 16, x18
      addi  x12, x0, 16
      sd    x12, 24, x18
      sh    x9, 0x42, x18
      sw    x9, 0x50, x5
      jal   x1, calls
      lw    x11, x18, 0x80
      lui   x12, 0x10
      bne   x11, x12, done
      lw    x11, x18, 0x88        # the card wrote nothing to it
      bne   x11, x0, done

      addi  x10, x0, 8            # 8: the answer comes to the second buffer
      jal   x1, calls
      lw    x11, x7, 0x80
      lui   x12, 0x20
      bne   x11, x12, done
      lw    x11, x7, 0x8C
      bne   x11, x9, done
      lw    x11, x7, 0x90
      bne   x11, x23, done
      lhu   x20, x15, 0x1E

      addi  x10, x0, 0
done: jal   x0, done
