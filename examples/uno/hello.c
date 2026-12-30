/* A greeting from the Arduino UNO, and an echo until Enter. */
#include <stdint.h>

#define REGISTER(address) (*(volatile uint8_t *)(address))
#define PIN_OUTPUT  REGISTER(0x24)         /* DDRB: port B, where the light is */
#define PIN_LEVEL   REGISTER(0x25)         /* PORTB */
#define STATE       REGISTER(0xC0)         /* UCSR0A */
#define CAN_DO      REGISTER(0xC1)         /* UCSR0B */
#define DIVISOR     REGISTER(0xC4)         /* UBRR0L */
#define CHARACTER   REGISTER(0xC6)         /* UDR0 */
#define LIGHT (1 << 5)                     /* the board's pin 13 */

static void put(char c) {
    while (!(STATE & 1 << 5)) {}           /* the last one has not begun to leave */
    CHARACTER = (uint8_t)c;
}

static void say(const char *text) {
    while (*text) put(*text++);
}

int main(void) {
    DIVISOR = 103;                         /* 16 MHz / 16 / 104 = 9,615 bits a second */
    CAN_DO = 1 << 4 | 1 << 3;              /* receive and send */
    PIN_OUTPUT |= LIGHT;
    PIN_LEVEL |= LIGHT;
    say("Hello from the Arduino UNO\r\n> ");
    for (;;) {
        while (!(STATE & 1 << 7)) {}       /* no character is there */
        char c = (char)CHARACTER;
        put(c);
        if (c == '\r') break;
    }
    say("\nbye\r\n");
    PIN_LEVEL &= (uint8_t)~LIGHT;
    return 0;
}
