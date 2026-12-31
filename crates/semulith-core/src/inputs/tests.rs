use super::*;
use crate::env::{BoundaryError, Environment, Failure, Request, Response};
use crate::exec_rv64gc::{self, StepRv64gc};
use crate::interrupts::{self, MEI, MSI, MTI, SEI, STI};
use crate::privilege::{self, PrivilegeMode, PrivilegedHart};
use crate::state_rv64gc::{
    ArchitecturalState, CSR_MCOUNTEREN, CSR_MENVCFG, CSR_MIDELEG, CSR_MIE, CSR_MIP, CSR_MSTATUS,
    CSR_MTVEC, CSR_STIMECMP,
};

const MIP: u16 = 0x344;
const SIP: u16 = 0x144;
const TIME: u16 = 0xC01;
const CYCLE: u16 = 0xC00;
const ENTRY: u64 = 0x8000_0000;

/// Four words at the entry, and nothing else.
struct Words([u32; 4]);

impl Environment for Words {
    fn request(&mut self, request: Request) -> Result<Response, BoundaryError> {
        let parcel = |addr: u64| {
            let at = addr.checked_sub(ENTRY).filter(|at| *at < 16)?;
            Some((self.0[(at / 4) as usize] >> (8 * (at % 4))) as u16)
        };
        match request {
            Request::FetchParcel { addr } => parcel(addr)
                .map(Response::FetchParcel)
                .ok_or(BoundaryError::Target(Failure::AccessFault)),
            _ => Err(BoundaryError::Target(Failure::AccessFault)),
        }
    }
}

fn hart() -> ArchitecturalState {
    ArchitecturalState::zeroed_at(ENTRY)
}

/// One line high, by its place in `mip`.
fn high(cause: u64) -> Inputs {
    Inputs {
        machine_software: cause == MSI,
        machine_timer: cause == MTI,
        machine_external: cause == MEI,
        supervisor_external: cause == SEI,
        external_lines: 0,
        time: None,
    }
}

fn run(hart: &mut ArchitecturalState, words: [u32; 4]) {
    assert_eq!(
        exec_rv64gc::step(hart, &mut Words(words)),
        StepRv64gc::Executed
    );
}

#[test]
fn nobody_drives_a_cold_hart() {
    assert_eq!(hart().inputs(), Inputs::default());
    assert_eq!(privilege::csr_read(&hart(), MIP), Ok(0));
}

#[test]
fn each_line_shows_in_its_own_bit_and_falls_with_its_level() {
    for cause in [MSI, MTI, MEI, SEI] {
        let mut h = hart();
        h.drive(high(cause));
        assert_eq!(
            privilege::csr_read(&h, MIP),
            Ok(1 << cause),
            "cause {cause}"
        );
        h.drive(Inputs::default());
        assert_eq!(
            privilege::csr_read(&h, MIP),
            Ok(0),
            "cause {cause} is a level"
        );
    }
}

#[test]
fn no_write_reaches_a_machine_line() {
    let machine = 1 << MSI | 1 << MTI | 1 << MEI;
    let mut h = hart();
    privilege::csr_write(&mut h, MIP, u64::MAX).unwrap();
    assert_eq!(privilege::csr_read(&h, MIP).unwrap() & machine, 0);
    for cause in [MSI, MTI, MEI] {
        h.drive(high(cause));
        privilege::csr_write(&mut h, MIP, 0).unwrap();
        assert_eq!(privilege::csr_read(&h, MIP), Ok(1 << cause));
    }
}

/// The specification's own example (RVP-MACHINE §2.1.1.9): B is software's bit, E the controller's
/// signal. A read returns B or E; `csrrs` leaves B or its operand, `csrrw` its operand, `csrrc` B
/// without it. B never depends on E.
#[test]
fn a_set_or_a_clear_never_takes_the_controllers_signal_into_softwares_bit() {
    // csrrw, csrrs, csrrc a0, mip, a1
    let forms = [0x3445_9573u32, 0x3445_a573, 0x3445_b573];
    for (form, word) in forms.into_iter().enumerate() {
        for bits in 0..8u64 {
            let (b, e, operand) = (bits & 1, bits >> 1 & 1, bits >> 2 & 1);
            let mut h = hart();
            h.write_csr(CSR_MIP, b << SEI);
            h.write_x(11, operand << SEI);
            h.drive(high(if e == 1 { SEI } else { 0 }));
            run(&mut h, [word, 0, 0, 0]);
            assert_eq!(h.read_x(10), (b | e) << SEI, "form {form}, bits {bits:03b}");
            let left = match form {
                0 => operand,
                1 => b | operand,
                _ => b & !operand & 1,
            };
            // csrr a0, mip: a read that modifies nothing still sees both.
            h.set_pc(ENTRY);
            run(&mut h, [0x3440_2573, 0, 0, 0]);
            assert_eq!(
                h.read_x(10),
                (left | e) << SEI,
                "form {form}, bits {bits:03b}"
            );
            h.drive(Inputs::default());
            let kept = privilege::csr_read(&h, MIP).unwrap();
            assert_eq!(kept, left << SEI, "form {form}, bits {bits:03b}");
        }
    }
}

#[test]
fn a_delegated_external_signal_shows_in_sip_and_cannot_be_written_there() {
    let mut h = hart();
    h.drive(high(SEI));
    assert_eq!(privilege::csr_read(&h, SIP), Ok(0), "not delegated");
    h.write_csr(CSR_MIDELEG, 1 << SEI);
    assert_eq!(privilege::csr_read(&h, SIP), Ok(1 << SEI));
    privilege::csr_write(&mut h, SIP, 0).unwrap();
    assert_eq!(privilege::csr_read(&h, SIP), Ok(1 << SEI));
    h.drive(Inputs::default());
    assert_eq!(privilege::csr_read(&h, SIP), Ok(0));
}

#[test]
fn a_line_is_taken_at_the_next_step_and_the_order_is_the_specifications() {
    let all = Inputs {
        machine_software: true,
        machine_timer: true,
        machine_external: true,
        supervisor_external: true,
        external_lines: 0,
        time: None,
    };
    let mut h = hart();
    h.write_csr(CSR_MSTATUS, 1 << 3);
    h.write_csr(CSR_MTVEC, 0x8000_0100);
    h.write_csr(CSR_MIE, u64::MAX);
    h.drive(all);
    let mut order = Vec::new();
    while let Some(taken) = interrupts::pending(&h) {
        order.push(taken.cause);
        h.write_csr(
            CSR_MIE,
            privilege::csr_state(&h, "mie") & !(1 << taken.cause),
        );
    }
    assert_eq!(order, [MEI, MSI, MTI, SEI]);

    let mut h = hart();
    h.write_csr(CSR_MSTATUS, 1 << 3);
    h.write_csr(CSR_MTVEC, 0x8000_0100);
    h.write_csr(CSR_MIE, 1 << MTI);
    h.drive(high(MTI));
    run(&mut h, [0x13; 4]);
    assert_eq!(h.pc(), 0x8000_0100);
    assert_eq!(privilege::csr_state(&h, "mcause"), 1 << 63 | MTI);
    assert_eq!(privilege::csr_state(&h, "mepc"), ENTRY);
}

#[test]
fn a_waiting_hart_wakes_on_a_line() {
    let mut h = hart();
    h.write_csr(CSR_MIE, 1 << MTI);
    run(&mut h, [0x1050_0073, 0x13, 0x13, 0x13]); // wfi
    for _ in 0..3 {
        run(&mut h, [0x13; 4]);
        assert_eq!(h.pc(), ENTRY + 4, "it waits");
    }
    h.drive(high(MTI));
    run(&mut h, [0x13; 4]);
    assert_eq!(h.pc(), ENTRY + 8, "with MIE clear it goes on, untrapped");
}

#[test]
fn time_is_the_machines_where_it_drives_one() {
    let driven = |time| Inputs {
        time: Some(time),
        ..Inputs::default()
    };
    let mut h = hart();
    run(&mut h, [0x13; 4]);
    assert_eq!(privilege::csr_read(&h, TIME), Ok(1), "its own cycle count");
    h.drive(driven(0x1234_5678_9ABC));
    assert_eq!(privilege::csr_read(&h, TIME), Ok(0x1234_5678_9ABC));
    assert_eq!(privilege::csr_state(&h, "time"), 0x1234_5678_9ABC);
    assert_eq!(
        privilege::csr_read(&h, CYCLE),
        Ok(1),
        "cycle stays the hart's"
    );
    h.set_mode(PrivilegeMode::U);
    assert!(
        privilege::csr_read(&h, TIME).is_err(),
        "still gated below M"
    );
    h.set_mode(PrivilegeMode::S);
    h.write_csr(CSR_MCOUNTEREN, 1 << 1);
    assert_eq!(privilege::csr_read(&h, TIME), Ok(0x1234_5678_9ABC));

    // The supervisor's comparator follows the same time.
    let mut h = hart();
    h.write_csr(CSR_MENVCFG, 1 << 63);
    h.write_csr(CSR_STIMECMP, 100);
    for (time, pending) in [(99, 0), (100, 1), (u64::MAX, 1), (0, 0)] {
        h.drive(driven(time));
        assert_eq!(
            privilege::csr_read(&h, MIP),
            Ok(pending << STI),
            "at {time}"
        );
    }
}

#[test]
fn a_reset_leaves_nothing_driven() {
    let mut h = hart();
    h.drive(Inputs {
        machine_timer: true,
        time: Some(7),
        ..Inputs::default()
    });
    h.reset(ENTRY);
    assert_eq!(h.inputs(), Inputs::default());
}
