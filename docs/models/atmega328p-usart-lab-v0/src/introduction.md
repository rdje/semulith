# Introduction

`atmega328p-usart-lab-v0` is **the serial port** of the ATmega328P, the microcontroller of the Arduino UNO. On that board it is the way to the computer at the other end of the USB
cable: `Serial.println` ends here, and so does each new program on its way in. It sends and receives characters of 5 to 9 bits, finds the bits in a noisy line by a vote
of three samples, and says when something was lost. It can also share a clock with the other side, or be the master of an SPI bus.

The dossier, `profiles/atmega328p-usart-lab-v0/`, is the block's **contract**: six registers and 48 rules, 11 of which record something the data sheet
leaves open. The model is `crates/semulith-board/src/atmega328p_usart.rs`. This book says what the unit is built from and how far to trust it.

> **Status: experimental.** No board composes the unit yet. It is meant for the chip as a whole (`MCU-AVR.3`).
