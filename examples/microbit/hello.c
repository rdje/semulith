/* A greeting from the micro:bit, a heart on its lights, and an echo until Enter. */
#include <stdint.h>

#define REGISTER(address) (*(volatile uint32_t *)(address))
#define PORT(n)    (0x50000000 + 0x300 * (n))   /* the pins P0.00 to P0.31, and those of P1 */
#define HIGH(n)    REGISTER(PORT(n) + 0x508)    /* a 1 makes that pin high */
#define LOW(n)     REGISTER(PORT(n) + 0x50C)
#define OUTPUT(n)  REGISTER(PORT(n) + 0x518)
#define SERIAL(at) REGISTER(0x40002000 + (at))  /* UART0 */
#define TICK(at)   REGISTER(0xE000E010 + (at))  /* the timer of the processor */

/* A light is on while its row is high and its column low. The fourth column is a pin of P1. */
static const uint8_t row[5] = {21, 22, 15, 24, 19}, column[5] = {28, 11, 31, 32 + 5, 30};
static const uint8_t heart[5] = {0b01010, 0b11111, 0b11111, 0b01110, 0b00100};
static uint32_t now = 4;

/* Two thousand times a second: the next row. The eye sees all five at once. */
void tick(void) {
    LOW(0) = 1u << row[now];
    now = (now + 1) % 5;
    for (int n = 0; n < 5; n++) {
        uint32_t pin = 1u << column[n] % 32;
        if (heart[now] >> n & 1) LOW(column[n] / 32) = pin; else HIGH(column[n] / 32) = pin;
    }
    HIGH(0) = 1u << row[now];
}

static void put(char c) {
    SERIAL(0x11C) = 0;
    SERIAL(0x51C) = (uint8_t)c;
    while (!SERIAL(0x11C)) {}                   /* it has not left yet */
}

static void say(const char *text) {
    while (*text) put(*text++);
}

int main(void) {
    HIGH(0) = OUTPUT(0) = 1u << 6;              /* the line to the terminal: P0.06 */
    SERIAL(0x50C) = 6;
    SERIAL(0x514) = 32 + 8;                     /* and the one from there: P1.08 */
    REGISTER(PORT(1) + 0x700 + 4 * 8) = 0;      /* its input is connected */
    SERIAL(0x524) = 0x01D7E000;                 /* 115,200 bits a second */
    SERIAL(0x500) = 4;
    SERIAL(0x000) = SERIAL(0x008) = 1;          /* receive and send */
    for (int n = 0; n < 5; n++) {
        OUTPUT(0) = 1u << row[n];
        OUTPUT(column[n] / 32) = 1u << column[n] % 32;
    }
    TICK(4) = 32000 - 1;                        /* of 64 million cycles in a second */
    TICK(8) = 0;
    TICK(0) = 7;
    say("Hello from the micro:bit\r\n> ");
    for (;;) {
        while (!SERIAL(0x108)) {}               /* no character is there */
        SERIAL(0x108) = 0;
        char c = (char)SERIAL(0x518);
        put(c);
        if (c == '\r') break;
    }
    say("\nbye\r\n");
    TICK(0) = 0;
    return 0;
}
