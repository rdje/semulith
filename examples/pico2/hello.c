/* A greeting from the Raspberry Pi Pico 2, and an echo until Enter. */
#include <stdint.h>

#define REGISTER(address) (*(volatile uint32_t *)(address))
#define CLOCKS(at)  REGISTER(0x40010000 + (at))
#define RESETS(at)  REGISTER(0x40020000 + (at))
#define USED_BY(n)  REGISTER(0x40028004 + 8 * (n))   /* which device a pin belongs to */
#define PAD(n)      REGISTER(0x40038004 + 4 * (n))   /* what a pin is like electrically */
#define CRYSTAL(at) REGISTER(0x40048000 + (at))
#define SERIAL(at)  REGISTER(0x40070000 + (at))      /* UART0 */
#define PINS(at)    REGISTER(0xD0000000 + (at))
#define LIGHT 25

static void put(char c) {
    while (SERIAL(0x18) & 1 << 5) {}       /* the queue is full */
    SERIAL(0x00) = (uint8_t)c;
}

static void say(const char *text) {
    while (*text) put(*text++);
}

int main(void) {
    CRYSTAL(0x0C) = 47;                    /* the crystal of 12 MHz: a millisecond to begin, */
    CRYSTAL(0x00) = 0xFABAA0;              /* on, */
    while (!(CRYSTAL(0x04) >> 31)) {}      /* and steady */
    CLOCKS(0x30) = 2;                      /* the processors run from it, */
    while (!(CLOCKS(0x38) & 4)) {}
    CLOCKS(0x3C) = 0;
    while (!(CLOCKS(0x44) & 1)) {}
    CLOCKS(0x48) = 1 << 11;                /* and the serial port too */

    uint32_t used = 1 << 26 | 1 << 9 | 1 << 6;
    RESETS(0x3000) = used;                 /* the serial port and the pins leave their reset */
    while ((RESETS(0x08) & used) != used) {}
    SERIAL(0x24) = 6;                      /* 12 MHz / 16 / (6 + 33/64) = 115,108 bits a second */
    SERIAL(0x28) = 33;
    SERIAL(0x2C) = 7 << 4;                 /* eight bits, with the queues */
    SERIAL(0x30) = 1 << 9 | 1 << 8 | 1;
    USED_BY(0) = USED_BY(1) = 2;
    USED_BY(LIGHT) = 5;                    /* this one belongs to the program */
    PAD(0) = PAD(1) = PAD(LIGHT) = 0x56;   /* after a reset every pad is cut off */
    PINS(0x38) = PINS(0x18) = 1 << LIGHT;  /* an output, and high */

    say("Hello from the Raspberry Pi Pico 2\r\n> ");
    for (;;) {
        if (SERIAL(0x18) & 1 << 4) continue;   /* no character is there */
        char c = (char)SERIAL(0x00);
        put(c);
        if (c == '\r') break;
    }
    say("\nbye\r\n");
    PINS(0x20) = 1 << LIGHT;
    return 0;
}
