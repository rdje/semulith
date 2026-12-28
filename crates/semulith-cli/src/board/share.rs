//! How often the timer takes the processor from a program and another one goes on (`P6-LINUX.5`).
//!
//! It is seen on the processor and not asked of the operating system. A program is what runs in user
//! mode under one page table, which `satp` names. Between a supervisor timer interrupt that is taken
//! in user mode and the next instruction in user mode no program ran, so none gave the processor up.
use semulith_board::carried;
use semulith_core::exec_rv64gc::HartEvent;
use semulith_core::privilege::{PrivilegeMode, PrivilegedHart};
use semulith_core::state_rv64gc::{ArchitecturalState, CSR_SATP};

/// The interrupt bit of a cause, and the supervisor timer's code.
const SUPERVISOR_TIMER: u64 = 1 << 63 | 5;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Shares {
    /// The page table of the program that the timer interrupted last, until a program goes on.
    waiting: Option<u64>,
    /// Timer interrupts that were taken in user mode.
    taken: u64,
    /// Those after which another program went on.
    given: u64,
}
carried!(Shares {
    waiting,
    taken,
    given
});

impl Shares {
    /// Before each instruction of `hart`.
    pub fn look(&mut self, hart: &ArchitecturalState) {
        if self.waiting.is_some() && hart.mode() == PrivilegeMode::U {
            self.goes_on(hart.csr_raw(CSR_SATP));
        }
    }

    /// `event` happened to `hart`.
    pub fn event(&mut self, event: &HartEvent, hart: &ArchitecturalState) {
        if let HartEvent::Interrupt { cause, from, .. } = *event {
            if (cause, from) == (SUPERVISOR_TIMER, PrivilegeMode::U) {
                self.interrupted(hart.csr_raw(CSR_SATP));
            }
        }
    }

    fn interrupted(&mut self, program: u64) {
        self.taken += 1;
        self.waiting = Some(program);
    }

    fn goes_on(&mut self, program: u64) {
        self.given += u64::from(self.waiting.take() != Some(program));
    }

    /// The machine starts again, and every program with it.
    pub fn starts_again(&mut self) {
        self.waiting = None;
    }

    /// What there is to say when the run is over.
    #[must_use]
    pub fn said(&self) -> Option<String> {
        let Self { taken, given, .. } = self;
        (*taken > 0).then(|| {
            format!("the timer took the processor from a program {taken} times, and another went on {given} times")
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_that_goes_on_itself_gave_nothing_away() {
        let mut shares = Shares::default();
        assert_eq!(shares.said(), None);
        for (interrupted, next) in [(1, 1), (1, 2), (2, 1), (1, 1)] {
            shares.interrupted(interrupted);
            shares.goes_on(next);
        }
        let said =
            "the timer took the processor from a program 4 times, and another went on 2 times";
        assert_eq!(shares.said().unwrap(), said);
    }

    /// Only the supervisor's timer counts, and only in user mode.
    #[test]
    fn nothing_else_takes_the_processor_from_a_program() {
        let hart = ArchitecturalState::zeroed_at(0);
        let (user, supervisor) = (PrivilegeMode::U, PrivilegeMode::S);
        for (cause, from, counted) in [
            (SUPERVISOR_TIMER, user, 1),
            (SUPERVISOR_TIMER, supervisor, 0),
            (1 << 63 | 1, user, 0),
            (5, user, 0),
        ] {
            let mut shares = Shares::default();
            let (epc, handler, to) = (0, 0, supervisor);
            shares.event(
                &HartEvent::Interrupt {
                    cause,
                    epc,
                    from,
                    to,
                    handler,
                },
                &hart,
            );
            assert_eq!(shares.taken, counted, "{cause:#x} in {from:?}");
            // The hart is in machine mode: no program goes on yet.
            shares.look(&hart);
            assert_eq!(shares.waiting.is_some(), counted == 1);
        }
    }
}
