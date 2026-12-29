/* A greeting from SiFive's HiFive1 Rev B, and an echo until Enter. */
#include <stdint.h>

#define REGISTER(address) (*(volatile uint32_t *)(address))
#define CRYSTAL     REGISTER(0x10008004)   /* hfxosccfg */
#define CLOCK       REGISTER(0x10008008)   /* pllcfg */
#define PIN_OUTPUT  REGISTER(0x10012008)
#define PIN_LEVEL   REGISTER(0x1001200C)
#define PIN_USED_BY REGISTER(0x10012038)   /* iof_en: a pin belongs to a device */
#define SEND        REGISTER(0x10013000)
#define RECEIVE     REGISTER(0x10013004)
#define CAN_SEND    REGISTER(0x10013008)
#define CAN_RECEIVE REGISTER(0x1001300C)
#define DIVISOR     REGISTER(0x10013018)
#define GREEN 19                           /* the light is on while its pin is low */

static void put(char c) {
    while (SEND >> 31) {}                  /* the queue is full */
    SEND = (uint32_t)c;
}

static void say(const char *text) {
    while (*text) put(*text++);
}

int main(void) {
    CRYSTAL = 1u << 30;                    /* the crystal of 16 MHz: on, */
    while (!(CRYSTAL >> 31)) {}            /* ready, */
    CLOCK = 1u << 18 | 1u << 17 | 1u << 16; /* and the processor's clock, without the PLL */
    PIN_USED_BY |= 3u << 16;               /* pins 16 and 17 are the serial port's */
    DIVISOR = 138;                         /* 16 MHz / 139 = 115,108 bits a second */
    CAN_SEND = 1;
    CAN_RECEIVE = 1;
    PIN_OUTPUT |= 1u << GREEN;
    PIN_LEVEL &= ~(1u << GREEN);
    say("Hello from the HiFive1 Rev B\r\n> ");
    for (;;) {
        uint32_t c = RECEIVE;
        if (c >> 31) continue;             /* no character is there */
        put((char)c);
        if (c == '\r') break;
    }
    say("\nbye\r\n");
    PIN_LEVEL |= 1u << GREEN;
    return 0;
}
