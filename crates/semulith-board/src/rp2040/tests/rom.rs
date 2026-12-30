//! The boot program of the project (§2.8): every way through it, and every function of its table.
use super::*;
use crate::flash::Part as Memory;
use crate::rp2040::rom;

const STAGE_2: u32 = 0x2004_1F00;
const WATCHDOG: u32 = 0x4005_8000;
const RAM: u32 = 0x2000_0000;

/// The checksum of §2.8.1.3.1, a second time.
fn checksum(bytes: &[u8]) -> u32 {
    bytes.iter().fold(!0, |sum, byte| {
        (0..8).fold(sum ^ u32::from(*byte) << 24, |sum, _| {
            sum << 1 ^ if sum >> 31 != 0 { 0x04C1_1DB7 } else { 0 }
        })
    })
}

/// A second stage as the maker's programs have it: reads over one line with a command, and on to the program behind it, unless
/// somebody wants it back.
const SECOND: &str = "
        push {lr}
        ldr  r0, =0x18000000; movs r1, #0; str r1, [r0, #8]
        movs r1, #4; str r1, [r0, #0x14]; ldr r1, =0x1f0300; str r1, [r0]; movs r1, #0; str r1, [r0, #4]
        ldr  r1, =0x03000218; ldr r2, =0x180000f4; str r1, [r2]; movs r1, #1; str r1, [r0, #0x10]; str r1, [r0, #8]
        pop  {r0}; cmp r0, #0; beq goes_on; bx r0
goes_on: ldr r0, =0x10000100; ldr r1, =0xe000ed08; str r0, [r1]
        ldr  r1, [r0]; msr msp, r1; ldr r1, [r0, #4]; bx r1
";

/// A program behind its second stage, as the flash memory holds it.
fn image(program: &str) -> (Vec<u8>, Program) {
    let assembled = |base, text: &str| assemble(base, text).unwrap_or_else(|why| panic!("{why}"));
    let mut image = assembled(STAGE_2, SECOND).bytes;
    assert!(image.len() <= 252);
    image.resize(252, 0);
    image.extend(checksum(&image).to_le_bytes());
    let program = assembled(0x1000_0100, program);
    image.extend(&program.bytes);
    (image, program)
}

const PROGRAM: &str = "
        .word 0x20040000, begin+1, stop+1, stop+1
stop:   b stop
begin:  ldr r7, =0xcafe; mov r6, sp; ldr r5, =0xe000ed08; ldr r5, [r5]
done:   b done
";

impl Bench {
    /// The chip with a boot program and a flash memory that can be read without a command.
    fn booting(text: &str, flash: &[u8]) -> Self {
        let mut bench = Self::new("main: b main");
        bench.rom = assemble(0, text).unwrap_or_else(|why| panic!("{why}"));
        bench.chip.rest.made.rom = bench.rom.bytes.clone();
        bench.outside.flash = Flash::of(Memory {
            size: 2 << 20,
            goes_on: true,
            has_second_status: true,
        });
        assert!(bench.outside.flash.put(0, flash));
        bench
    }

    /// Run until processor `which` is at an address.
    fn reaches(&mut self, which: usize, at: u32) -> &mut Self {
        for _ in 0..4_000_000 {
            if self.chip.is_out(which) && self.chip.processor(which).pc() == at {
                return self;
            }
            self.step();
        }
        let pcs = [0, 1].map(|n| self.chip.processor(n).pc());
        panic!(
            "{which} never comes to {at:#x}: {pcs:x?}, {:?}",
            self.chip.notes()
        );
    }

    /// Run until processor 0 comes to the label, and sleeps there.
    fn sleeps_at(&mut self, label: &str) {
        self.until(0, label);
        let sleeps = |bench: &mut Self| matches!(bench.step(), Some((0, Step::Asleep)));
        assert!(
            (0..200).any(|_| sleeps(self)),
            "it does not sleep at `{label}`"
        );
    }

    /// The chip with a program in its memory at `RAM`, where the registers of the watchdog send processor 0.
    fn starting(program: &Program) -> Self {
        let mut bench = Self::booting(rom::TEXT, &[]);
        bench
            .chip
            .load_image(RAM.into(), &program.bytes)
            .expect("a memory");
        bench.until(0, "begins");
        let entry = RAM + 1;
        for (n, word) in (0..).zip([0xB007_C0D3, entry ^ 0x4FF8_3F2D, 0x2000_8000, entry]) {
            bench.write(WATCHDOG + 0x1C + 4 * n, word);
        }
        bench
    }

    /// Processor 0 has said a word to processor 1, and wakes it.
    fn tells(&mut self, word: u32) {
        self.write(0xD000_0054, word);
        self.chip.cores[1].cpu.send_in_event();
    }

    /// What processor 1 says next.
    fn hears(&mut self) -> u32 {
        for _ in 0..4000 {
            if self.read(0xD000_0050) & 1 != 0 {
                return self.read(0xD000_0058);
            }
            self.step();
        }
        panic!("it says nothing at {:#x}", self.chip.processor(1).pc());
    }

    fn put_words(&mut self, addr: u64, words: &[u32]) {
        let bytes: Vec<_> = words.iter().flat_map(|word| word.to_le_bytes()).collect();
        self.chip.load_image(addr, &bytes).expect("a memory");
    }

    fn bytes(&self, addr: u64, len: usize) -> Vec<u8> {
        let mut bytes = vec![0; len];
        self.chip.read_ram(addr, &mut bytes).expect("a memory");
        bytes
    }
}

#[test]
fn the_checksum_is_the_known_one() {
    // CRC-32/MPEG-2 of the usual text.
    assert_eq!(checksum(b"123456789"), 0x0376_E6E7);
}

/// The first words are where Table 163 says, and it fits.
#[test]
fn the_first_words() {
    let made = rom::own();
    let word = |at: usize| u32::from_le_bytes(made.bytes[at..at + 4].try_into().unwrap());
    assert_eq!(word(0), STAGE_2);
    assert_eq!(word(4), made.value("reset").unwrap() + 1);
    assert_eq!(word(0x10) & 0xFF_FFFF, 0x1_754D);
    let halves = [word(0x14) & 0xFFFF, word(0x14) >> 16, word(0x18) & 0xFFFF];
    let names = ["functions", "data", "look_up"].map(|name| made.value(name).unwrap());
    assert_eq!(halves, [names[0], names[1], names[2] + 1]);
    assert!(made.bytes.len() <= 0x4000);
}

/// From power to a program in the flash memory.
#[test]
fn a_program_starts_from_the_flash_memory() {
    let (image, program) = image(PROGRAM);
    let mut bench = Bench::booting(rom::TEXT, &image);
    let done = program.value("done").unwrap();
    bench.reaches(0, done);
    let time = bench.outside.time;
    assert_eq!(
        [bench.r(7), bench.r(6), bench.r(5)],
        [0xCAFE, 0x2004_0000, 0x1000_0100]
    );
    assert_eq!(bench.bytes(STAGE_2.into(), 256), image[..256]);
    // An attempt takes about 4 ms (§2.8.1.3.1), and the first one was enough.
    assert!((2 * MS..12 * MS).contains(&time), "{time}");
    // Processor 1 waits in its deep sleep.
    assert!(bench.chip.processor(1).sleeps_deeply());
    assert_eq!(
        bench.chip.notes(),
        Notes {
            silent: bench.chip.notes().silent,
            ..Notes::default()
        }
    );
    assert_eq!(bench.outside.flash.notes(), Default::default());
    // The program leaves the memory in reads without a command, and the chip begins again: the sequence ends that state.
    for (addr, value) in [
        (0x1800_0008, 0),
        (0x1800_0000, 2 << 21 | 31 << 16 | 3 << 8),
        (0x1800_00F4, 4 << 11 | 2 << 8 | 8 << 2 | 1),
        (0x1800_0008, 1),
        (0x1800_0060, 0xEB),
        (0x1800_0060, 0x0000_00A0),
    ] {
        bench.write(addr, value);
    }
    bench.lasts(MS / 10);
    bench.chip.set_run(false);
    bench.lasts(MS / 10);
    bench
        .chip
        .load_image(STAGE_2.into(), &[0; 256])
        .expect("a memory");
    bench.chip.set_run(true);
    bench.lasts(MS / 100);
    bench.reaches(0, done);
    assert_eq!(bench.r(7), 0xCAFE);
}

/// With a wrong checksum it tries with every form of the clock, and then stops. So it does with an empty memory.
#[test]
fn a_wrong_checksum() {
    assert_eq!(rom::TEXT.matches("movs  r7, #128\n").count(), 1);
    let text = rom::TEXT.replace("movs  r7, #128\n", "movs  r7, #8\n");
    let (mut image, _) = image(PROGRAM);
    // An odd sum is what a register has that should be 0 before the next attempt.
    image[17] ^= 0xFF;
    while checksum(&image[..252]) & 1 == 0 {
        image[17] = image[17].wrapping_add(1);
    }
    assert_ne!(checksum(&image[..252]).to_le_bytes(), image[252..256]);
    let mut bench = Bench::booting(&text, &image);
    let mut modes = Vec::new();
    for _ in 0..8 {
        bench.until(0, "checksum");
        modes.push(bench.read(0x1800_0000) >> 6 & 3);
        bench.step();
        bench.lasts(MS / 100);
    }
    assert_eq!(modes, [0, 3, 2, 1, 0, 3, 2, 1]);
    bench.until(0, "no_boot");
    let mut bench = Bench::booting(&text, &[]);
    bench.until(0, "no_boot");
}

/// A first attempt that fails does not spoil the second one.
#[test]
fn a_second_attempt() {
    let (image, program) = image(PROGRAM);
    let mut bench = Bench::booting(rom::TEXT, &image);
    assert!(bench.outside.flash.put(17, &[!image[17]]));
    bench.until(0, "checksum");
    assert!(bench.outside.flash.put(17, &image[17..18]));
    bench.reaches(0, program.value("done").unwrap());
    assert_eq!(
        bench.read(0x1800_0000) >> 6 & 3,
        0,
        "the second stage has its own form"
    );
}

/// The button keeps it from the flash memory.
#[test]
fn the_button() {
    let (image, _) = image(PROGRAM);
    let mut bench = Bench::booting(rom::TEXT, &image);
    bench.outside.on_select = Button::Pulled(false);
    bench.sleeps_at("no_boot");
    assert!(bench.outside.time < MS);
    assert_eq!(bench.bytes(STAGE_2.into(), 4), (!STAGE_2).to_le_bytes());
}

/// The same after a reset of the processor alone, when a program has left the select line in the interface's hands.
#[test]
fn the_button_after_a_program() {
    let program = assemble(
        RAM,
        "ldr r0, =0x4000f000; ldr r1, =1<<6+1<<9; str r1, [r0]
        nop; nop; nop; nop; nop; nop; nop; nop
        ldr r0, =0x40018000; movs r1, #0; str r1, [r0, #12]
        ldr r0, =0xe000ed0c; ldr r1, =0x05fa0004; str r1, [r0]; done: b done",
    )
    .unwrap();
    let mut bench = Bench::starting(&program);
    assert!(bench.outside.flash.put(0, &image(PROGRAM).0));
    bench.reaches(0, RAM);
    bench.outside.on_select = Button::Pulled(false);
    bench.until(0, "from_flash");
    assert_eq!(bench.read(SS_CTRL), 0);
    bench.sleeps_at("no_boot");
    assert_eq!(bench.bytes(STAGE_2.into(), 4), (!STAGE_2).to_le_bytes());
}

/// After a rescue it clears the flag, and stops at once.
#[test]
fn a_rescue() {
    let (image, _) = image(PROGRAM);
    let mut bench = Bench::booting(rom::TEXT, &image);
    bench.lasts(MS / 10);
    bench.chip.set_rescue(true);
    bench.lasts(MS / 100);
    bench.chip.set_rescue(false);
    bench.sleeps_at("rescued");
    assert_eq!(bench.read(0x4006_4008), 1 << 20);
}

/// A program in the memory that the registers of the watchdog name. Both magic numbers have to be right.
#[test]
fn a_start_by_the_watchdog() {
    let program = assemble(
        0x2000_0000,
        "ldr r0, =0x40058000; ldr r1, [r0, #0x1c]; mov r2, sp; done: b done",
    )
    .unwrap();
    let entry = 0x2000_0001;
    let magic = [0xB007_C0D3, entry ^ 0x4FF8_3F2D, 0x2000_8000, entry];
    for (at, is_started) in [
        (None, true),
        (Some(0), false),
        (Some(1), false),
        (Some(3), false),
    ] {
        let mut words = magic;
        if let Some(at) = at {
            words[at] ^= 0x10;
        }
        let mut bench = Bench::booting(rom::TEXT, &[]);
        bench
            .chip
            .load_image(0x2000_0000, &program.bytes)
            .expect("a memory");
        bench.until(0, "begins");
        for (n, word) in (0..).zip(words) {
            bench.write(WATCHDOG + 0x1C + 4 * n, word);
        }
        if is_started {
            bench.reaches(0, program.value("done").unwrap());
            assert_eq!([bench.r(1), bench.r(2)], [0, 0x2000_8000]);
        } else {
            bench.until(0, "connect_internal_flash");
            assert_eq!(bench.read(WATCHDOG + 0x1C), words[0]);
        }
    }
}

/// A program that comes back ends like a chip without one, and a fault stops the processor.
#[test]
fn a_program_that_comes_back_or_fails() {
    let program = |text| assemble(RAM, text).unwrap();
    Bench::starting(&program("bx lr")).sleeps_at("no_boot");
    let mut bench = Bench::starting(&program("udf #0"));
    bench.until(0, "stuck");
    for _ in 0..50 {
        bench.step();
        assert_eq!(
            bench.chip.processor(0).pc(),
            bench.rom.value("stuck").unwrap()
        );
    }
}

/// Word for word: what processor 1 says to the other one, which may begin again at any time.
#[test]
fn what_processor_1_answers() {
    let program = assemble(
        RAM,
        "ldr r0, =0xe000ed00; ldr r1, [r0, #8]; mov r2, sp; ldr r3, [r0, #16]
        ldr r0, =0x20010000; str r1, [r0]; str r2, [r0, #4]; str r3, [r0, #8]; bx lr",
    )
    .unwrap();
    let mut bench = Bench::booting(rom::TEXT, &[]);
    bench
        .chip
        .load_image(RAM.into(), &program.bytes)
        .expect("a memory");
    bench.until(1, "hears");
    let says = |bench: &mut Bench, words: &[u32], refused: bool| {
        for word in words {
            bench.tells(*word);
            assert_eq!(
                bench.hears(),
                if refused { !word } else { *word },
                "{word:#x}"
            );
        }
    };
    let (table, stack) = (0x2000_0400, 0x2002_0000);
    // Nothing begins with these. One 0 is too few, and three are not too many.
    says(&mut bench, &[5, 1], true);
    says(&mut bench, &[0], false);
    says(&mut bench, &[1], true);
    says(&mut bench, &[0, 0], false);
    says(&mut bench, &[7, 1], true);
    // A table at 0. The next 0 is no stack but another beginning, and needs a second one.
    says(&mut bench, &[0, 0, 0, 1, 0, 0], false);
    says(&mut bench, &[1], true);
    // A 0 is no entry either.
    says(&mut bench, &[0, 0, 1, table, stack, 0], false);
    says(&mut bench, &[1], true);
    // Twice, because the program comes back.
    for n in 0..2 {
        let (table, stack) = (table + 0x100 * n, stack - 8 * n);
        says(&mut bench, &[0, 0, 1, table, stack, RAM + 1], false);
        bench.until(1, "wait_for_vector");
        assert_eq!(
            [0, 4, 8].map(|at| bench.word(0x2001_0000 + at)),
            [table, stack, 0]
        );
        bench.until(1, "hears").lasts(MS / 100);
        assert!(bench.chip.processor(1).sleeps_deeply());
    }
    // More answers than there is room for: none is lost.
    let words = 5..17;
    for word in words.clone() {
        bench.tells(word);
        bench.lasts(MS / 20);
    }
    for word in words {
        assert_eq!(bench.hears(), !word);
        bench.lasts(MS / 20);
    }
}

/// Processor 0 starts processor 1 as the C code of §2.8.2 does it, also when something else was said before.
#[test]
fn processor_1_is_launched() {
    for before in [
        &[][..],
        &[5],
        &[0],
        &[0, 0],
        &[0, 0, 1],
        &[0, 0, 0, 1, 7],
        &[0, 0, 1, 7, 8],
    ] {
        let said: String = before
            .iter()
            .map(|word| format!("ldr r0, ={word}; str r0, [r6, #0x54]; sev\n"))
            .collect();
        let program = assemble(
            0x2000_0000,
            &format!(
                "
        ldr r6, =0xd0000000
        {said}
        ldr r0, =3000
rest:   subs r0, #1; bne rest
again:  movs r5, #0
next:   adr r4, words; lsls r3, r5, #2; ldr r4, [r4, r3]
        cmp r4, #0; bne sends
drains: ldr r0, [r6, #0x50]; lsrs r0, r0, #1; bcc empty; ldr r0, [r6, #0x58]; b drains
empty:  sev
sends:  ldr r0, [r6, #0x50]; lsrs r0, r0, #2; bcc sends
        str r4, [r6, #0x54]; sev
waits:  ldr r0, [r6, #0x50]; lsrs r0, r0, #1; bcs has; wfe; b waits
has:    ldr r0, [r6, #0x58]; cmp r0, r4; bne again
        adds r5, #1; cmp r5, #6; bne next
done:   b done
        .balign 4, 0
words:  .word 0, 0, 1, 0x20000400, 0x20020000, other+1
        .balign 2, 0
other:  ldr r7, =0x1234; mov r6, sp; ldr r5, =0xe000ed08; ldr r4, [r5]; ldr r5, [r5, #8]
runs:   b runs"
            ),
        )
        .unwrap_or_else(|why| panic!("{why}"));
        let mut bench = Bench::starting(&program);
        bench.reaches(1, program.value("runs").unwrap());
        let r = [7, 6, 5, 4].map(|n| bench.chip.processor(1).r(n));
        assert_eq!(r, [0x1234, 0x2002_0000, 0, 0x2000_0400], "{before:?}");
        bench.reaches(0, program.value("done").unwrap());
    }
}

/// Where the program is that calls the functions, and what it is told.
const BOX: u64 = 0x2003_0000;

/// The chip with a program in its memory that calls what the test wants.
fn caller() -> Bench {
    let program = assemble(
        0x2000_0000,
        "
        ldr r6, =0x20030000
idle:   ldr r7, [r6]; cmp r7, #0; beq idle
        ldr r0, [r6, #4]; ldr r1, [r6, #8]; ldr r2, [r6, #12]; ldr r3, [r6, #16]
        blx r7
        str r0, [r6, #20]; movs r0, #0; str r0, [r6]; b idle",
    )
    .unwrap();
    let mut bench = Bench::starting(&program);
    bench.put_words(BOX, &[0; 6]);
    bench.reaches(0, program.value("idle").unwrap());
    bench
}

impl Bench {
    /// What the program at `at` gives back.
    fn calls(&mut self, at: u32, args: [u32; 4]) -> u32 {
        let [a, b, c, d] = args;
        self.put_words(BOX, &[at, a, b, c, d]);
        for _ in 0..4_000_000 {
            if self.word(BOX) == 0 {
                return self.word(BOX + 20);
            }
            self.step();
        }
        panic!(
            "{at:#x} does not come back: {:x}",
            self.chip.processor(0).pc()
        );
    }

    /// A function of the table, which is looked up as a program does it.
    fn look_up(&mut self, code: [u8; 2]) -> u32 {
        let table = self.read(0x14) & 0xFFFF;
        let look_up = self.read(0x18) & 0xFFFF;
        let at = self.calls(look_up, [table, u16::from_le_bytes(code).into(), 0, 0]);
        assert_ne!(at, 0, "{code:?}");
        at
    }

    fn function(&mut self, code: [u8; 2], args: [u32; 4]) -> u32 {
        let at = self.look_up(code);
        self.calls(at, args)
    }

    /// Call a function, and write down each byte that it sends to the flash memory, with the function register of the select pin and those
    /// of the data pads when it does, and how often the select line moved.
    fn sends(&mut self, code: [u8; 2], args: [u32; 4]) -> (Vec<(u32, u32, u32)>, usize) {
        let [a, b, c, d] = args;
        let at = self.look_up(code);
        let swap = self.rom.value("swap").unwrap();
        let before = self.outside.selections.len();
        self.put_words(BOX, &[at, a, b, c, d]);
        let mut sent = Vec::new();
        for _ in 0..4_000_000 {
            if self.word(BOX) == 0 {
                return (sent, self.outside.selections.len() - before);
            }
            let is_ours = matches!(self.step(), Some((0, _)));
            if is_ours && self.chip.processor(0).pc() == swap {
                let pads = [8, 12, 16, 20].map(|at| self.read(0x4002_0000 + at));
                assert_eq!(pads, [pads[0]; 4]);
                sent.push((self.r(0), self.read(SS_CTRL), pads[0]));
            }
        }
        panic!(
            "{code:?} does not come back: {:x}",
            self.chip.processor(0).pc()
        );
    }
}

#[test]
fn the_functions_for_bits_and_memory() {
    let mut bench = caller();
    let mut value = 1_u32;
    let mut values = vec![0, 1, !0, 1 << 31, 0x8000_0001, 0x7FFF_FFFF];
    values.extend((0..32).map(|n| 1 << n));
    for _ in 0..30 {
        value = value.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        values.push(value >> (value % 32));
    }
    for value in values {
        for (code, wanted) in [
            (*b"P3", value.count_ones()),
            (*b"R3", value.reverse_bits()),
            (*b"L3", value.leading_zeros()),
            (*b"T3", value.trailing_zeros()),
        ] {
            // The other registers have something too.
            let args = [value, 0xDEAD_BEEF, 5, 0x4000_0001];
            assert_eq!(bench.function(code, args), wanted, "{value:#x}");
        }
    }
    let (from, to) = (0x2001_0000_u32, 0x2001_1000_u32);
    let source: Vec<u8> = (0..64).map(|n| n * 3 + 1).collect();
    bench
        .chip
        .load_image(from.into(), &source)
        .expect("a memory");
    for (code, steps) in [(*b"MS", 1), (*b"S4", 4), (*b"MC", 1), (*b"C4", 4)] {
        for (offset, len) in [
            (0, 0),
            (0, 1),
            (1, 7),
            (0, 8),
            (2, 5),
            (4, 12),
            (3, 32),
            (0, 33),
            (0, 34),
        ] {
            let offset = offset / steps * steps;
            bench
                .chip
                .load_image(to.into(), &[0xEE; 64])
                .expect("a memory");
            let is_copy = code[1] == b'C' || code[0] == b'C';
            let second = if is_copy { from + offset } else { 0x1A4 };
            let back = bench.function(code, [to + offset, second, len, 0]);
            assert_eq!(back, to + offset);
            let mut wanted = vec![0xEE; 64];
            for n in offset as usize..(offset + len) as usize {
                wanted[n] = if is_copy { source[n] } else { 0xA4 };
            }
            assert_eq!(
                bench.bytes(to.into(), 64),
                wanted,
                "{code:?} {offset} {len}"
            );
        }
    }
    // What the tables do not have, and the text of the second one.
    let [functions, data] = [bench.read(0x14) & 0xFFFF, bench.read(0x14) >> 16];
    let look_up = bench.read(0x18) & 0xFFFF;
    assert_eq!(bench.calls(look_up, [functions, 0x5A5A, 0, 0]), 0);
    let text = bench.calls(look_up, [data, u16::from_le_bytes(*b"CR").into(), 0, 0]) as usize;
    assert!(bench.rom.bytes[text..].starts_with(b"Semulith"));
}

/// The interface and its pins, as the functions leave them whatever they had.
#[test]
fn the_flash_memory_is_connected() {
    let mut bench = caller();
    let set = |bench: &mut Bench, registers: &[(u32, u32)]| {
        for (addr, value) in registers {
            bench.write(*addr, *value);
        }
    };
    bench.function(*b"IF", [9; 4]);
    let functions = [4, 12, 20, 28, 36, 44].map(|at| bench.read(0x4001_8000 + at));
    assert_eq!(functions, [0; 6]);
    // CTRLR0, CTRLR1, SER, BAUDR, and the form of a read, which can be written while SSIENR is 0.
    let registers =
        |bench: &mut Bench| [0, 4, 0x10, 0x14, 0xF4, 8].map(|at| bench.read(0x1800_0000 + at));
    let other = [
        (0x1800_0008, 0),
        (0x1800_0000, 15 << 16 | 1 << 8),
        (0x1800_0004, 5),
        (0x1800_0010, 0),
        (0x1800_0014, 10),
        (0x1800_00F4, 0x218),
        (0x1800_0008, 1),
    ];
    set(&mut bench, &other);
    let (sent, moves) = bench.sends(*b"EX", [9; 4]);
    // §2.8.1.2: 32 clocks deselected with the lines pulled down, 32 selected with them pulled up, and a byte or two of ones.
    let mut wanted = vec![(0, 0x300, 0xD6); 4];
    wanted.extend([(0, 0x200, 0xDA); 4]);
    wanted.extend([(0xFF, 0x200, 0x52); 2]);
    assert_eq!((sent, moves), (wanted, 4));
    assert_eq!(registers(&mut bench), [7 << 16, 5, 1, 6, 0x218, 1]);
    // The switch of the cache was off, and its other bit stays.
    bench.write(0x1400_0000, 2);
    bench.function(*b"FC", [9; 4]);
    assert_eq!((bench.read(0x1400_0000), bench.read(SS_CTRL)), (3, 0));
    set(&mut bench, &other);
    bench.function(*b"CX", [9; 4]);
    assert_eq!(
        registers(&mut bench),
        [31 << 16 | 3 << 8, 0, 1, 10, 0x0300_0218, 1]
    );
}

/// The sequence of §2.8.3.1.3: erase and program the memory, and read it.
#[test]
fn the_functions_for_the_flash_memory() {
    let mut bench = caller();
    assert!(bench.outside.flash.put(0, &[0x11; 0x2_4000]));
    let first = |bench: &mut Bench| {
        bench.function(*b"IF", [0; 4]);
        bench.function(*b"EX", [0; 4]);
    };
    let last = |bench: &mut Bench| {
        bench.function(*b"FC", [0; 4]);
        bench.function(*b"CX", [0; 4]);
    };
    first(&mut bench);
    // A sector, a block of 64 KiB, and two sectors behind it.
    let (sent, moves) = bench.sends(*b"RE", [0xF000, 0x1_3000, 0x1_0000, 0xD8]);
    let bytes =
        |sent: &[(u32, u32, u32)]| -> Vec<u32> { sent.iter().map(|(byte, ..)| *byte).collect() };
    // Four times: it may write, it erases, and it has ended.
    assert_eq!(moves, 4 * 3 * 2);
    assert_eq!(bytes(&sent)[..7], [6, 0x20, 0, 0xF0, 0, 5, 0]);
    assert!(bytes(&sent)
        .windows(6)
        .any(|six| six == [6, 0xD8, 1, 0, 0, 5]));
    let is_empty =
        |bench: &Bench, at: usize| bench.outside.flash.bytes()[at..at + 0x1000] == [0xFF; 0x1000];
    let empty: Vec<_> = (0..0x24).filter(|n| is_empty(&bench, n << 12)).collect();
    assert_eq!(empty, (0xF..0x22).collect::<Vec<_>>());
    let page: Vec<u8> = (0..=255).chain((0..=255).rev()).collect();
    bench.chip.load_image(0x2001_0000, &page).expect("a memory");
    let (_, moves) = bench.sends(*b"RP", [0x1_0100, 0x2001_0000, 512, 0]);
    assert_eq!(moves, 2 * 3 * 2);
    assert_eq!(bench.outside.flash.bytes()[0x1_0100..0x1_0300], page);
    assert!(bench.outside.flash.bytes()[0x1_0300..0x1_1000]
        .iter()
        .all(|byte| *byte == 0xFF));
    // Across the end of a page, from where none begins.
    bench.chip.load_image(0x2001_0000, &page).expect("a memory");
    let (sent, moves) = bench.sends(*b"RP", [0x1_05C1, 0x2001_0000, 0x60, 0]);
    assert_eq!(
        (bytes(&sent)[..6].to_vec(), moves),
        (vec![6, 2, 1, 5, 0xC1, 0], 2 * 3 * 2)
    );
    let there = &bench.outside.flash.bytes()[0x1_0580..0x1_0680];
    assert_eq!(there[0x41..0xA1], page[..0x60]);
    assert!(there[..0x41]
        .iter()
        .chain(&there[0xA1..])
        .all(|byte| *byte == 0xFF));
    // Without a command for blocks it takes sectors.
    bench.function(*b"RE", [0, 0x2000, 0, 0]);
    let empty: Vec<_> = (0..4).filter(|n| is_empty(&bench, n << 12)).collect();
    assert_eq!(empty, [0, 1]);
    last(&mut bench);
    assert_eq!(bench.read(0x1001_0100), 0x0302_0100);
    assert_eq!(
        bench.read(0x4001_800C),
        0,
        "the interface has the select line again"
    );
    // What it reads is in the cache, until that is emptied.
    assert!(bench.outside.flash.put(0x1_0100, &[9]));
    assert_eq!(bench.read(0x1001_0100), 0x0302_0100);
    first(&mut bench);
    last(&mut bench);
    assert_eq!(bench.read(0x1001_0100), 0x0302_0109);
    assert_eq!(bench.outside.flash.notes(), Default::default());
}

/// A debugger's call ends in a breakpoint, and the call for a host ends in a reset.
#[test]
fn the_functions_that_do_not_return() {
    let mut bench = caller();
    let end = bench.look_up(*b"DE") - 1;
    assert_eq!(end, bench.rom.value("debug_trampoline_end").unwrap());
    let start = bench.look_up(*b"DT") - 1;
    assert_eq!(
        bench.rom.bytes[start as usize..end as usize + 2],
        [0xB8, 0x47, 0x00, 0xBE]
    );
    let ends = bench.look_up(*b"UB");
    bench.put_words(BOX, &[ends, 1 << 25, 2]);
    bench.until(0, "reset_to_usb_boot");
    // PSM.WDSEL: everything begins again but the two oscillators.
    while bench.read(0x4001_0008) == 0 {
        bench.step();
    }
    assert_eq!(bench.read(0x4001_0008), 0x1_FFFC);
    bench.until(0, "reset").until(0, "no_boot");
    assert_eq!(
        bench.read(WATCHDOG) >> 24 & 7,
        7,
        "it still stops for a debugger"
    );
    assert_eq!(bench.r(13), STAGE_2);
    let kept = [0xC, 0x10, 0x1C, 8].map(|at| bench.read(WATCHDOG + at));
    assert_eq!(kept, [1 << 25, 2, 0, 2]);
    assert_eq!(
        caller().look_up(*b"WV") - 1,
        bench.rom.value("wait_for_vector").unwrap()
    );
}
