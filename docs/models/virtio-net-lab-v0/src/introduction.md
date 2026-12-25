# Introduction

`virtio-net-lab-v0` is a **network card**. It is the network device of VIRTIO, the agreement by which virtual machines offer simple devices to
the programs on them. Linux has a driver for it, so a machine with this card can talk to another one.

The dossier, `profiles/virtio-net-lab-v0/`, is the device's **contract**: 30 registers and 59 rules, twenty-five of which record something the
specification leaves open, for a board to decide. The model is `crates/semulith-board/src/virtio_net.rs`. It shares everything that is the same
for every device of VIRTIO with the disk, `virtio-blk-lab-v0`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the machine with a disk (`P7-COMPUTER`).
