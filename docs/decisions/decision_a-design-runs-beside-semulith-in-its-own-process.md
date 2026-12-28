# A design runs beside Semulith in a process of its own

- **Type:** `decision`
- **Date:** `2026-12-29`
- **Status:** `active`
- **Owner / source:** the user's request of 2026-12-28; the form was worked out between Semulith and NEXSIM
answers: How do a model of this project and a design in an event-driven simulator run together, and who decides about time?

## The fact / decision

The user asked that Semulith and NEXSIM, the user's event-driven simulator, find a way to simulate together. The two texts stand in
[the book](../book/src/plan/cosimulation.md), and the work in the tree [`COSIM`](../tasks/COSIM.md).

1. **Two processes that exchange text.** The simulator is a child process. A request is one line, and so is each part of an answer.
2. **Semulith leads.** It owns the time and the clock. The simulator answers and never speaks first.
3. **The cut goes through signals of one clock.** Outputs are sampled just before an edge, and inputs change a quarter of a period behind it. So neither side ever
   sees half of the other one's step.
4. **An unknown value is never a 0.** An `x` or `z` where Semulith samples is an error.
5. **The same requests give the same answers.** That is tested before anything is compared.
6. **Agreement is evidence about the model, not about a chip.** A record of it names both programs, their versions, and the list of accesses.

## Why

- A library in the same process would tie the two projects together: their languages, their licences, their releases and their crashes. Text between processes
  can be read, kept and repeated, and any other simulator can take the place.
- Only one side can own the time. Semulith can stop between any two cycles, and a simulator runs to a given time, so the simulator follows.
- A model and a design that were built from the same text by two sides show each other's mistakes only if a mistake cannot hide, neither in an unknown value
  nor in the order of two changes at one time.

## How to apply

- A model does not know what stands at the other end. What is special to a simulator stays behind the messages.
- Nobody writes a model from the RTL that is to judge it, nor the other way round.
- The slow way comes first. A request for many cycles at once comes only when the comparison stands, and is compared with the slow way.
