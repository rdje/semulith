/* W-PROGRAM: compiled on the modelled machine by a compiler that runs there, and on the host by another one. Both programs must print the same.
   Nothing here is left to the compiler: no overflow of a signed number, no address, no order of evaluation, no size that differs between the two. */
#include <stdarg.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* --- a hash, for the many shifts and carries --- */
static uint32_t turn(uint32_t x, int by) { return x >> by | x << (32 - by); }

struct hash { uint32_t h[8]; uint8_t block[64]; uint64_t length; };

static uint32_t K[64];

/* The constants of SHA-256 are the first bits of the fractions of cube and square roots of the first primes: found here with whole numbers. */
static uint32_t fraction(uint32_t prime, int cube) {
	uint32_t low = 0, high = 0xffffffffu, whole = 1;
	while ((cube ? (whole + 1) * (whole + 1) * (whole + 1) : (whole + 1) * (whole + 1)) <= prime) whole++;
	while (low < high) {
		uint32_t middle = low + (high - low) / 2 + 1;
		/* is (whole + middle / 2^32) still below the root? compare in 192 bits, limb by limb */
		uint64_t root[2] = {middle, whole};
		uint64_t power[6] = {1, 0, 0, 0, 0, 0};
		for (int times = 0; times < (cube ? 3 : 2); times++) {
			uint64_t next[6] = {0, 0, 0, 0, 0, 0};
			for (int i = 0; i < 6; i++) {
				uint64_t carry = 0;
				for (int j = 0; j < 2 && i + j < 6; j++) {
					uint64_t t = power[i] * root[j] + next[i + j] + carry;
					next[i + j] = t & 0xffffffffu;
					carry = t >> 32;
				}
				if (i + 2 < 6) next[i + 2] += carry;
			}
			memcpy(power, next, sizeof power);
		}
		if (power[cube ? 3 : 2] < prime) low = middle; else high = middle - 1;
	}
	return low;
}

static void block(struct hash *s) {
	uint32_t w[64], v[8];
	for (int i = 0; i < 16; i++)
		w[i] = (uint32_t)s->block[4 * i] << 24 | (uint32_t)s->block[4 * i + 1] << 16 | (uint32_t)s->block[4 * i + 2] << 8 | s->block[4 * i + 3];
	for (int i = 16; i < 64; i++) {
		uint32_t a = turn(w[i - 15], 7) ^ turn(w[i - 15], 18) ^ w[i - 15] >> 3, b = turn(w[i - 2], 17) ^ turn(w[i - 2], 19) ^ w[i - 2] >> 10;
		w[i] = w[i - 16] + a + w[i - 7] + b;
	}
	memcpy(v, s->h, sizeof v);
	for (int i = 0; i < 64; i++) {
		uint32_t one = v[7] + (turn(v[4], 6) ^ turn(v[4], 11) ^ turn(v[4], 25)) + ((v[4] & v[5]) ^ (~v[4] & v[6])) + K[i] + w[i];
		uint32_t two = (turn(v[0], 2) ^ turn(v[0], 13) ^ turn(v[0], 22)) + ((v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]));
		memmove(v + 1, v, 7 * sizeof v[0]);
		v[4] += one;
		v[0] = one + two;
	}
	for (int i = 0; i < 8; i++) s->h[i] += v[i];
}

static void add(struct hash *s, const void *data, size_t length) {
	const uint8_t *from = data;
	while (length--) {
		s->block[s->length++ % 64] = *from++;
		if (s->length % 64 == 0) block(s);
	}
}

static void print_hash(struct hash s) {
	uint64_t bits = s.length * 8;
	uint8_t end = 0x80, tail[8];
	add(&s, &end, 1);
	for (end = 0; s.length % 64 != 56;) add(&s, &end, 1);
	for (int i = 0; i < 8; i++) tail[i] = (uint8_t)(bits >> (56 - 8 * i));
	add(&s, tail, 8);
	for (int i = 0; i < 8; i++) printf("%08x", (unsigned)s.h[i]);
	printf("\n");
}

/* --- everything else that is printed goes through the hash too --- */
static struct hash all;

static void say(const char *form, ...) {
	char line[256];
	va_list rest;
	va_start(rest, form);
	int length = vsnprintf(line, sizeof line, form, rest);
	va_end(rest);
	fputs(line, stdout);
	add(&all, line, (size_t)length);
}

static uint64_t state = 1;
static uint32_t any(uint32_t below) { state = state * 6364136223846793005u + 1442695040888963407u; return (uint32_t)(state >> 33) % below; }

static int by_text(const void *a, const void *b) { return strcmp(*(char *const *)a, *(char *const *)b); }

static void factorial(int n) {
	static uint32_t digit[400];
	int used = 1;
	digit[0] = 1;
	for (int k = 2; k <= n; k++) {
		uint64_t carry = 0;
		for (int i = 0; i < used; i++) { carry += (uint64_t)digit[i] * (uint32_t)k; digit[i] = (uint32_t)(carry % 1000000000u); carry /= 1000000000u; }
		if (carry) digit[used++] = (uint32_t)carry;
	}
	say("%d! has %d groups of nine digits, begins with %u and ends with", n, used, (unsigned)digit[used - 1]);
	int zeros = 0;
	while (digit[zeros] == 0) zeros++;
	say(" %d groups of zeros\n", zeros);
}

static int queens(int n, int row, uint32_t columns, uint32_t left, uint32_t right) {
	if (row == n) return 1;
	int found = 0;
	for (int c = 0; c < n; c++) {
		uint32_t at = 1u << c;
		if (!(columns & at) && !(left & at) && !(right & at)) found += queens(n, row + 1, columns | at, (left | at) << 1, (right | at) >> 1);
	}
	return found;
}

struct pair { double x; int64_t n; };
static struct pair both(struct pair a, struct pair b) { struct pair c = {a.x + b.x, a.n - b.n}; return c; }
static int64_t minus(int64_t a, int64_t b) { return a - b; }
static int64_t times(int64_t a, int64_t b) { return a * b; }

int main(int count, char **words) {
	for (int cube = 1; cube >= 0; cube--)
		for (uint32_t n = 2, found = 0; found < (cube ? 64u : 8u); n++) {
			uint32_t d = 2;
			while (n % d) d++;
			if (d == n) { if (cube) K[found++] = fraction(n, 1); else all.h[found++] = fraction(n, 0); }
		}
	struct hash empty = all, abc = all;
	print_hash(empty);
	add(&abc, "abc", 3);
	print_hash(abc);

	say("arguments: %d, the last one is %s\n", count - 1, words[count - 1]);

	static uint8_t composite[200001];
	int primes = 0, last = 0;
	for (int i = 2; i <= 200000; i++) {
		if (composite[i]) continue;
		primes++; last = i;
		for (int64_t j = (int64_t)i * i; j <= 200000; j += i) composite[j] = 1;
	}
	say("primes up to 200000: %d, the last is %d\n", primes, last);
	factorial(1000);
	say("eight queens: %d ways, nine: %d\n", queens(8, 0, 0, 0, 0), queens(9, 0, 0, 0, 0));

	enum { MANY = 5000 };
	char **text = malloc(MANY * sizeof *text);
	if (!text) return 2;
	for (int i = 0; i < MANY; i++) {
		int length = 1 + (int)any(12);
		text[i] = malloc((size_t)length + 1);
		if (!text[i]) return 2;
		for (int j = 0; j < length; j++) text[i][j] = (char)('a' + any(26));
		text[i][length] = 0;
	}
	qsort(text, MANY, sizeof *text, by_text);
	struct hash sorted = {{0}, {0}, 0};
	memcpy(sorted.h, empty.h, sizeof sorted.h);
	for (int i = 0; i < MANY; i++) { if (i && strcmp(text[i - 1], text[i]) > 0) return 3; add(&sorted, text[i], strlen(text[i]) + 1); }
	say("%d words sorted, from %s to %s: ", MANY, text[0], text[MANY - 1]);
	print_hash(sorted);

	/* these have one right answer to the last bit: each step is one of the operations that IEEE 754 defines */
	double sum = 0, x = 2;
	for (int i = 0; i < 6; i++) x = (x + 2 / x) / 2;
	for (int i = 1; i <= 1000; i++) sum += 1.0 / i;
	float third = 1.0f / 3;
	say("the root of two %a, the sum of 1/n %a, a third %a\n", x, sum, (double)third);
	struct pair p = {0.5, 3}, q = {0.25, -4}, r = both(p, both(q, p));
	int64_t (*what[2])(int64_t, int64_t) = {minus, times};
	say("pairs %.17g %lld, by pointer %lld %lld\n", r.x, (long long)r.n, (long long)what[0](5, 9), (long long)what[1](-3000000000, 3));
	say("division %d %d %lld, shifts %lld %llu\n", -7 / 2, -7 % 2, (long long)(-9000000000 / 7), (long long)(INT64_C(1) << 40), (unsigned long long)(UINT64_MAX >> 3));
	print_hash(all);
	return 7;
}
