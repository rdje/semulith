//! The interrupts: which comes when, and through which vector.
use super::*;

/// All 25 are asked for at once, by a program that has not allowed any. Then they come one after the other, in the order of their vectors.
/// Each handler writes its number down and takes the reason away.
#[test]
fn all_of_them_in_their_order() {
    let quiet = [
        (3, ""),
        (
            6,
            "ldi r16, 0x10 $ sts 0x60, r16 $ ldi r16, 0 $ sts 0x60, r16",
        ),
        (19, "lds r16, 0xC1 $ andi r16, 0xDF $ sts 0xC1, r16"),
        (18, "lds r16, 0xC6"),
        (22, "ldi r16, 0 $ sts 0x3F, r16"),
        (24, "ldi r16, 0 $ sts 0xBC, r16"),
        (25, "ldi r16, 0 $ sts 0x57, r16"),
    ];
    let handlers: String = (1..=25)
        .map(|n| {
            let reason = quiet
                .iter()
                .find(|(number, _)| *number == n)
                .map_or("", |(_, text)| text);
            format!(
                "vector_{n}: push r16 $ ldi r17, {n} $ st x+, r17 $ {reason}\n pop r16 $ reti\n"
            )
        })
        .map(|text| text.replace("$ \n", "\n"))
        .collect();
    let mut bench = Bench::new(&format!(
        "
        ldi xl, 0 $ ldi xh, 1
        ; INT0 and INT1 at each change, and all pins of the three groups. The pins are outputs, so the program can move them.
        ldi r16, 0x05 $ sts 0x69, r16 $ ldi r16, 0x03 $ out 0x1D, r16
        ldi r16, 0x07 $ sts 0x68, r16 $ ldi r16, 0x01 $ sts 0x6B, r16 $ sts 0x6C, r16 $ ldi r16, 0x0C $ sts 0x6D, r16
        sbi 4, 0 $ sbi 7, 0 $ sbi 10, 2 $ sbi 10, 3
        sbi 5, 0 $ sbi 8, 0 $ sbi 11, 2 $ sbi 11, 3
        ; the watchdog interrupts after 16 milliseconds
        ldi r16, 0x18 $ ldi r17, 0x40 $ sts 0x60, r16 $ sts 0x60, r17
        ; the timers, with both matches at 1. Timer 1 captures at a rising edge of the pin 0 of port B.
        ldi r16, 1 $ sts 0x47, r16 $ sts 0x48, r16 $ sts 0xB3, r16 $ sts 0xB4, r16
        ldi r17, 0 $ sts 0x89, r17 $ sts 0x88, r16 $ sts 0x8B, r17 $ sts 0x8A, r16
        ldi r17, 7 $ sts 0x6E, r17 $ sts 0x70, r17 $ ldi r17, 0x27 $ sts 0x6F, r17
        sts 0x45, r16 $ sts 0xB1, r16
        ldi r16, 0xFF $ sts 0x85, r16 $ ldi r16, 0xF0 $ sts 0x84, r16 $ ldi r16, 0x41 $ sts 0x81, r16
        cbi 5, 0 $ nop $ nop $ nop $ nop $ sbi 5, 0
        ; the serial port sends a character to itself, and its three interrupts are on
        ldi r16, 0 $ sts 0xC5, r16 $ sts 0xC4, r16 $ ldi r16, 0xF8 $ sts 0xC1, r16 $ ldi r16, 0x41 $ sts 0xC6, r16
        ; the SPI port sends a byte as a master
        sbi 4, 2 $ sbi 4, 3 $ sbi 4, 5 $ ldi r16, 0xD0 $ sts 0x4C, r16 $ ldi r16, 0x55 $ sts 0x4E, r16
        ; the converter converts, and the comparator interrupts at each change: AIN0 goes from low to high
        ldi r16, 0x40 $ sts 0x7C, r16 $ ldi r16, 0xC8 $ sts 0x7A, r16
        ldi r16, 0x08 $ sts 0x50, r16 $ sbi 10, 6 $ sbi 11, 6
        ; the EEPROM and the program memory are ready, and a START goes out on the two wires
        ldi r16, 0x08 $ sts 0x3F, r16 $ ldi r16, 0x80 $ sts 0x57, r16
        sbi 8, 4 $ sbi 8, 5 $ ldi r16, 0xA5 $ sts 0xBC, r16
        ; 20 milliseconds
        ldi r18, 0 $ ldi r19, 0 $ ldi r20, 2
wait:   dec r18 $ brne wait $ dec r19 $ brne wait $ dec r20 $ brne wait
        ; the timers stand still again, so that nothing comes twice
        ldi r16, 0 $ sts 0x45, r16 $ sts 0x81, r16 $ sts 0xB1, r16
        sei $ nop
        rjmp end
{handlers}
"
    ));
    bench.outside.wires.push((17, 16));
    // Behind each handler comes one instruction more, so the program is at its end long before the last one.
    bench.ends().cycles(20_000);
    let wanted: Vec<u8> = (1..=25).collect();
    assert_eq!(bench.bytes(25), wanted);
    assert_eq!(bench.r(26), 25, "and none came twice");
}

/// Interrupts wait for four cycles after `IVCE` was written, or until the instruction after the one that chooses the vectors (§12.4.1).
#[test]
fn the_change_of_the_vectors_holds_them() {
    for (choice, passed) in [("", 4), ("out 0x35, r18 $", 1)] {
        // The EEPROM asks as long as it is ready. SEI lets the next instruction pass.
        let mut bench = Bench::new(&format!(
            "
        ldi r16, 8 $ out 0x1F, r16 $ ldi r17, 1 $ ldi r18, 0
        sei $ out 0x35, r17 $ {choice} inc r20 $ inc r20 $ inc r20 $ inc r20 $ inc r20 $ inc r20 $ rjmp end
vector_22: mov r21, r20 $ out 0x1F, r18 $ reti"
        ));
        bench.ends();
        assert_eq!((bench.r(21), bench.r(20)), (passed, 6), "{choice}");
    }
}

/// Lock bits can forbid an interrupt that would go from the boot loader to the vectors of the program (Table 27-3): it waits until the loader is left.
#[test]
fn locked_vectors() {
    let main = program(
        "inc r20 $ inc r20 $ rjmp end\nvector_22: mov r21, r20 $ ldi r16, 0 $ out 0x1F, r16 $ reti",
    );
    let loader = "ldi r16, 8 $ out 0x1F, r16 $ sei $ inc r20 $ inc r20 $ inc r20 $ jmp 0";
    for (lock, passed) in [(0xFF, 1), (0xCF, 3)] {
        let mut bench = Bench::with(&Made {
            lock,
            ..with_loader(&main, loader)
        });
        bench.ends();
        assert_eq!((bench.r(21), bench.r(20)), (passed, 5), "{lock:#x}");
    }
}
