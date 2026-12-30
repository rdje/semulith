//! Every register is where the data sheet has it (§36), a reset reaches each of them, and `PRR` shuts the module that it names.
use super::*;

/// Every register of the summary: its address, what it reads after a reset, what is written into it, and what it reads when all of them are
/// written. The timer 1 gets the high byte of a pair first. The pins stand as the ports and the outputs of the timers have them then.
const REGISTERS: [(u16, u8, u8, u8); 87] = [
    // PINB, PINC and PIND are written first, because that turns the bits of PORTB, PORTC and PORTD around.
    (0x23, 0, 0, 0xA1),
    (0x26, 0, 0, 0x08),
    (0x29, 0, 0, 0x14),
    // The port B does not have the pin of the clock, and the port C does not have that of the reset.
    (0x24, 0, 0xFF, 0xBF),
    (0x25, 0, 0xA5, 0xA5),
    (0x27, 0, 0x6A, 0x2A),
    (0x28, 0, 0x5D, 0x1D),
    (0x2A, 0, 0x3C, 0x3C),
    (0x2B, 0, 0xD7, 0xD7),
    (0x35, 0, 0, 0),
    (0x36, 0, 0, 0),
    (0x37, 0, 0, 0),
    (0x3B, 0, 0, 0),
    (0x3C, 0, 0, 0),
    (0x3D, 0, 0xFE, 0x02),
    (0x3E, 0, 0x12, 0x12),
    (0x3F, 0, 0x28, 0x28),
    (0x40, 0, 0x5B, 0x5B),
    (0x41, 0, 0x34, 0x34),
    (0x42, 0, 0x01, 0x01),
    (0x43, 0, 0x80, 0x80),
    (0x44, 0, 0xF3, 0xF3),
    (0x45, 0, 0x08, 0x08),
    (0x46, 0, 0x21, 0x21),
    (0x47, 0, 0x56, 0x56),
    (0x48, 0, 0x65, 0x65),
    (0x4A, 0, 0x78, 0x78),
    (0x4B, 0, 0x9A, 0x9A),
    (0x4C, 0, 0x9F, 0x9F),
    (0x4D, 0, 0xFF, 0x01),
    // Without SPE a byte goes nowhere.
    (0x4E, 0, 0x77, 0),
    (0x50, 0, 0x88, 0x88),
    (0x53, 0, 0x0E, 0x0E),
    (0x54, 1, 0, 0),
    (0x55, 0, 0x10, 0x10),
    (0x57, 0, 0x80, 0x80),
    (0x5D, 0xFF, 0x34, 0x34),
    (0x5E, 0x08, 0x05, 0x05),
    (0x5F, 0, 0x40, 0x40),
    (0x60, 0, 0x40, 0x40),
    // CLKPR wants its bit 7 first.
    (0x61, 0, 0x03, 0),
    (0x64, 0, 0, 0),
    (0x66, 0x80, 0x77, 0x77),
    (0x68, 0, 0xFF, 0x07),
    (0x69, 0, 0xFF, 0x0F),
    (0x6B, 0, 0xA1, 0xA1),
    (0x6C, 0, 0xDA, 0x5A),
    (0x6D, 0, 0x81, 0x81),
    (0x6E, 0, 0xFF, 0x07),
    (0x6F, 0, 0xFF, 0x27),
    (0x70, 0, 0xFF, 0x07),
    (0x78, 0, 0xFF, 0),
    (0x79, 0, 0xFF, 0),
    (0x7A, 0, 0x2F, 0x2F),
    (0x7B, 0, 0xFF, 0x47),
    (0x7C, 0, 0xFF, 0xEF),
    (0x7E, 0, 0xFF, 0x3F),
    (0x7F, 0, 0xFF, 0x03),
    (0x80, 0, 0xF2, 0xF2),
    (0x81, 0, 0xD8, 0xD8),
    (0x82, 0, 0xC0, 0),
    (0x85, 0, 0x12, 0x12),
    (0x84, 0, 0x34, 0x34),
    (0x87, 0, 0x23, 0x23),
    (0x86, 0, 0x45, 0x45),
    (0x89, 0, 0x34, 0x34),
    (0x88, 0, 0x56, 0x56),
    (0x8B, 0, 0x45, 0x45),
    (0x8A, 0, 0x67, 0x67),
    (0xB0, 0, 0xF3, 0xF3),
    (0xB1, 0, 0x08, 0x08),
    (0xB2, 0, 0x4B, 0x4B),
    (0xB3, 0, 0xDE, 0xDE),
    (0xB4, 0, 0xED, 0xED),
    (0xB6, 0, 0x40, 0x40),
    (0xB8, 0, 0x9C, 0x9C),
    (0xB9, 0xF8, 0x03, 0xFB),
    (0xBA, 0xFE, 0x55, 0x55),
    // No program can write TWDR before the first interrupt of the two wires, and TWWC says that one has tried (§22.9.4).
    (0xBB, 0xFF, 0x99, 0xFF),
    (0xBC, 0, 0x41, 0x49),
    (0xBD, 0, 0xFF, 0xFE),
    // The byte for UDR0 waits in its buffer, because the transmitter is off.
    (0xC0, 0x20, 0x03, 0x03),
    (0xC1, 0, 0xE5, 0xE5),
    (0xC2, 0x06, 0x2A, 0x2A),
    (0xC4, 0, 0xDC, 0xDC),
    (0xC5, 0, 0xFB, 0x0B),
    (0xC6, 0, 0x55, 0),
];

/// Copies all addresses from 0x20 to 0xFF to the page `to` of the memory.
fn copy(to: u8) -> String {
    format!(
        "
        ldi xl, 0x20 $ ldi xh, 0 $ ldi zl, 0x20 $ ldi zh, {to}
copy{to}: ld r16, x+ $ st z+, r16 $ cpi xl, 0 $ brne copy{to}
"
    )
}

/// A program copies all registers, writes them, copies them again, and lets the watchdog reset the chip. Then it copies them once more. Where
/// the data sheet has no register, an access reads 0 and is counted.
#[test]
fn every_register_before_and_after_a_reset() {
    let store: String = REGISTERS
        .iter()
        .map(|(at, _, data, _)| format!("ldi r16, {data} $ sts {at}, r16\n"))
        .collect();
    let mut bench = Bench::new(&format!(
        "
        lds r16, 0x0700 $ cpi r16, 0xA5 $ brne first $ jmp again
first:  {}
        {store}
        {}
        ldi r16, 0xA5 $ sts 0x0700, r16
        ldi r16, 0x18 $ sts 0x60, r16 $ ldi r16, 0x08 $ sts 0x60, r16
wait:   rjmp wait
again:  {}",
        copy(3),
        copy(4),
        copy(5),
    ));
    assert_ne!(bench.chip.sram(0x0700), Some(0xA5));
    bench.cycles(300_000);
    let notes = bench.chip.notes();
    assert_eq!((notes.resets, notes.shut), (1, 0));
    // The two halves of the result of the converter can only be read.
    assert_eq!(notes.unmapped, 3 * (224 - 87) + 2);
    for at in 0x20..=0xFF_u16 {
        let row = REGISTERS.iter().find(|row| row.0 == at);
        let (first, written) = row.map_or((0, 0), |row| (row.1, row.3));
        // The watchdog has reset the chip, and it is on from then on (§11.9.2).
        let last = if at == 0x54 || at == 0x60 { 8 } else { first };
        let read = [0x300, 0x400, 0x500].map(|page| bench.chip.sram(page + at).unwrap());
        assert_eq!(read, [first, written, last], "{at:#x}");
    }
}

/// The seven modules, by their bit in `PRR` (§10.11.3), with a register of each and what is written into it.
const MODULES: [(u8, u16, u8); 7] = [
    (0, 0x7C, 0xE5),
    (1, 0xC4, 0xDC),
    (2, 0x4C, 0x0F),
    (3, 0x80, 0xF1),
    (5, 0x47, 0x56),
    (6, 0xB3, 0xDE),
    (7, 0xB8, 0x9C),
];

/// A shut module does not answer, and the others do. Open again, it has what it had.
#[test]
fn a_shut_module_does_not_answer() {
    // Registers that no bit shuts: a port, the external interrupts, the EEPROM, the prescaler, the comparator, the clock, the reset, the
    // program memory.
    let others: [(u16, u8); 8] = [
        (0x27, 0x15),
        (0x6B, 0x5A),
        (0x40, 0x3C),
        (0x43, 0x80),
        (0x50, 0x88),
        (0x53, 0x0A),
        (0x60, 0x40),
        (0x57, 0x80),
    ];
    let all: Vec<(u16, u8)> = MODULES
        .iter()
        .map(|(_, at, data)| (*at, *data))
        .chain(others)
        .collect();
    for shut in [0x00, 0x01, 0x02, 0x04, 0x08, 0x20, 0x40, 0x80, 0xEF] {
        let mut body = String::new();
        for (at, data) in &all {
            body += &format!("ldi r16, {data} $ sts {at}, r16\n");
        }
        body += &format!("ldi r16, {shut} $ sts 0x64, r16\n");
        for (n, (at, _)) in all.iter().enumerate() {
            body += &format!("lds r16, {at} $ sts {}, r16\n", 0x100 + n);
        }
        // What is written now does not come through either.
        for (_, at, _) in &MODULES {
            body += &format!("lds r16, {at} $ com r16 $ sts {at}, r16\n");
        }
        body += "ldi r16, 0 $ sts 0x64, r16\n";
        for (n, (at, _)) in all.iter().enumerate() {
            body += &format!("lds r16, {at} $ sts {}, r16\n", 0x140 + n);
        }
        let mut bench = Bench::new(&body);
        bench.ends();
        let bytes = bench.bytes(0x50);
        let mut count = 0;
        for (n, (at, data)) in all.iter().enumerate() {
            let is_shut = MODULES.get(n).is_some_and(|(bit, ..)| shut >> bit & 1 != 0);
            count += u64::from(is_shut);
            assert_eq!(
                bytes[n],
                if is_shut { 0 } else { *data },
                "{at:#x} with {shut:#x}"
            );
            if n >= MODULES.len() || is_shut {
                assert_eq!(bytes[0x40 + n], *data, "{at:#x} after {shut:#x}");
            } else {
                assert_ne!(bytes[0x40 + n], *data, "{at:#x} was open with {shut:#x}");
            }
        }
        // One access to read it, and two to change it.
        assert_eq!(bench.chip.notes().shut, 3 * count, "{shut:#x}");
    }
}

/// A shut module has no clock: what it was doing goes on when it is open again.
#[test]
fn a_shut_module_stands_still() {
    // The flag of each module that says that its work is done.
    let flags: [(u16, u8); 7] = [
        (0x7A, 0x10),
        (0xC0, 0x40),
        (0x4D, 0x80),
        (0x36, 0x01),
        (0x35, 0x01),
        (0x37, 0x01),
        (0xBC, 0x80),
    ];
    let look = |to: usize| -> String {
        flags
            .iter()
            .enumerate()
            .map(|(n, (at, _))| format!("lds r16, {at} $ sts {}, r16\n", to + n))
            .collect()
    };
    let wait =
        |name: &str| format!("ldi r24, 0 $ ldi r25, 10\n{name}: sbiw r24, 1 $ brne {name}\n");
    for n in 0..=MODULES.len() {
        let shut = MODULES.get(n).map_or(0, |(bit, ..)| 1 << bit);
        let mut bench = Bench::new(&format!(
            "
        ; the three timers overflow after 2,048 cycles
        ldi r16, 0xFF $ sts 0x85, r16 $ ldi r16, 0 $ sts 0x84, r16
        ldi r16, 2 $ sts 0x45, r16 $ sts 0x81, r16 $ sts 0xB1, r16
        ; a character takes 1,760 cycles, a conversion 400, a byte of the SPI port 1,024, a START some hundred
        ldi r16, 10 $ sts 0xC4, r16 $ ldi r16, 8 $ sts 0xC1, r16 $ sts 0xC6, r16
        ldi r16, 0x40 $ sts 0x7C, r16 $ ldi r16, 0xC4 $ sts 0x7A, r16
        ldi r16, 0x2C $ out 0x04, r16 $ ldi r16, 0x53 $ sts 0x4C, r16 $ sts 0x4E, r16
        ldi r16, 0x30 $ out 0x08, r16 $ ldi r16, 0xFF $ sts 0xB8, r16 $ ldi r16, 0xA4 $ sts 0xBC, r16
        ldi r16, {shut} $ sts 0x64, r16
        {}
        ldi r16, 0 $ sts 0x64, r16
        {}
        {}
        {}",
            wait("first"),
            look(0x100),
            wait("second"),
            look(0x110),
        ));
        bench.ends();
        let bytes = bench.bytes(0x20);
        for (m, (at, flag)) in flags.iter().enumerate() {
            assert_eq!(bytes[m] & flag != 0, m != n, "{at:#x} with {shut:#x}");
            assert!(bytes[0x10 + m] & flag != 0, "{at:#x} after {shut:#x}");
        }
    }
}

/// Behind the registers of a module there is nothing, whether it is shut or not.
#[test]
fn an_absent_register_is_not_a_shut_one() {
    let absent = [0x49, 0x4F, 0x8C, 0xB7, 0xBE, 0xC7];
    let accesses: String = absent
        .iter()
        .map(|at| format!("lds r20, {at} $ sts {at}, r20\n"))
        .collect();
    let mut bench = Bench::new(&format!("ldi r16, 0xEF $ sts 0x64, r16\n{accesses}"));
    bench.ends();
    let notes = bench.chip.notes();
    assert_eq!((notes.shut, notes.unmapped), (0, 12));
}
