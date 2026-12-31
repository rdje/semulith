//! Boards in reach of each other's radio.
//!
//! The boards are a metre apart, and nothing else is in the air. Each has its own chip with its own time, and the one that is behind makes the
//! next step. So that a signal can come at its time all the same, it is on its way for as long as a step can take, which is four microseconds.
//! In the real air it would arrive within a cycle.
use super::Microbit;
use crate::nrf52833::NAP;
use crate::nrf52833_radio::Signal;
use semulith_armv7m::Step;
use semulith_core::env::ContractViolation;
use std::collections::VecDeque;

/// Cycles of 16 MHz that a signal is on its way. No step of a board takes more.
const WAY: u64 = NAP as u64;
/// What the first metre takes from a signal of 2.4 GHz, in dB: the square of 4 pi times the way divided by the length of the wave.
const LOSS: i8 = 40;

/// What a board's antenna gives and gets.
#[derive(Clone, Debug, Default)]
pub(super) struct Antenna {
    /// Cycles that have passed since the power came on: the chip's own count, taken over before each step.
    pub now: u64,
    gives: Option<Signal>,
    /// Every change of that, with its time.
    given: Vec<(u64, Option<Signal>)>,
    arrives: Option<Signal>,
    /// Every change of that which is still to come.
    comes: VecDeque<(u64, Option<Signal>)>,
}

impl Antenna {
    /// A cycle passes.
    pub fn passes(&mut self) {
        self.now += 1;
        while self.comes.front().is_some_and(|(at, _)| *at <= self.now) {
            self.arrives = self.comes.pop_front().and_then(|(_, signal)| signal);
        }
    }

    /// The chip gives `ours` to the air in the cycle that has begun. The answer is what arrives.
    pub fn has(&mut self, ours: Option<Signal>) -> Option<Signal> {
        if ours != self.gives {
            self.gives = ours;
            self.given.push((self.now + 1, ours));
        }
        self.arrives
    }
}

/// One board alone, or two in reach of each other's radio.
#[derive(Clone, Debug)]
pub struct Together {
    boards: Vec<Microbit>,
}

impl Together {
    /// Only this board.
    #[must_use]
    pub fn alone(board: Microbit) -> Self {
        Self {
            boards: vec![board],
        }
    }

    /// These two. Their power has not come on yet.
    #[must_use]
    pub fn two(boards: [Microbit; 2]) -> Self {
        let mut boards = Vec::from(boards);
        for board in &mut boards {
            board.outside.antenna = Some(Antenna::default());
        }
        Self { boards }
    }

    /// The boards.
    #[must_use]
    pub fn boards(&self) -> &[Microbit] {
        &self.boards
    }

    /// The board with this number, for a finger or for somebody who types.
    ///
    /// # Panics
    /// There is no such board.
    pub fn board_mut(&mut self, n: usize) -> &mut Microbit {
        &mut self.boards[n]
    }

    /// The number of the board whose turn it is: the one that is behind, and the first one if both have the same time.
    #[must_use]
    pub fn next(&self) -> usize {
        let behind = (0..self.boards.len()).min_by_key(|n| self.boards[*n].chip.ticks());
        behind.unwrap_or_default()
    }

    /// One step of the board whose turn it is: [`Microbit::step`].
    ///
    /// # Errors
    /// The model broke its contract. Never the program's doing.
    pub fn step(&mut self) -> Result<Option<Step>, ContractViolation> {
        let n = self.next();
        let did = self.boards[n].step()?;
        let given = self.boards[n].outside.antenna.as_mut();
        let given = given.map(|antenna| std::mem::take(&mut antenna.given));
        let other = self.boards.get_mut(1 - n);
        if let Some((given, other)) =
            given.zip(other.and_then(|other| other.outside.antenna.as_mut()))
        {
            other.comes.extend(given.into_iter().map(|(at, signal)| {
                let weaker = |signal: Signal| Signal {
                    dbm: signal.dbm.saturating_sub(LOSS),
                    ..signal
                };
                (at + WAY, signal.map(weaker))
            }));
        }
        Ok(did)
    }

    /// Nothing but a finger can make a board do anything again.
    #[must_use]
    pub fn rests(&self) -> bool {
        let is_still = |board: &Microbit| {
            let antenna = board.outside.antenna.as_ref();
            board.rests() && antenna.is_none_or(|antenna| antenna.comes.is_empty())
        };
        self.boards.iter().all(is_still)
    }
}

#[cfg(test)]
mod tests;
