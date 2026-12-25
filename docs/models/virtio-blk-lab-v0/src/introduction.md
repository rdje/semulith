# Introduction

`virtio-blk-lab-v0` is a **disk**. It is the block device of VIRTIO, the agreement by which virtual machines offer simple devices to the
programs on them. Linux has a driver for it, so a machine with this disk can keep its files.

The dossier, `profiles/virtio-blk-lab-v0/`, is the device's **contract**: 30 registers and 58 rules, twenty-one of which record something the
specification leaves open, for a board to decide. The model is `crates/semulith-board/src/virtio_blk.rs`. This book says what the unit is
built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the machine with a disk (`P7-COMPUTER`).
