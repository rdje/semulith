// Shows what a simulator does with inputs that are set at one time, and at a time of the design's own work.
// The book's chapter "A design beside a model" has the two rules: all inputs of one time change together (3), and behind that work (2).
`timescale 1ns/1ps
module order (
  input  logic a, b,       // whoever sets them gives both the same value at the same time
  input  logic d,
  output logic apart,      // 1 for ever, once a process has seen a and b differ
  output logic beat,       // the design's own clock: it rises at 5 ns, 15 ns, 25 ns ...
  output logic taken,      // d, as it is when beat rises
  output logic follows     // d, without a clock
);
  initial apart = 0;
  always @(a or b) if (a !== b) apart = 1;

  initial begin
    beat = 0;
    forever #5 beat = ~beat;
  end
  always @(posedge beat) taken <= d;
  assign follows = d;
endmodule
