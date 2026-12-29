// A device with two registers and their sum. Semulith has no model of it. The chapter "Co-simulation: a design on a board" explains it.
module adder (
  input  logic        clk,
  input  logic        rst_n,
  input  logic        req,    // the processor wants an access, and holds it until `ready`
  input  logic        we,
  input  logic [1:0]  addr,   // 0: a, 1: b, 2: a + b, which can only be read
  input  logic [31:0] wdata,
  output logic        ready,
  output logic [31:0] rdata,
  output logic        irq
);
  logic [31:0] a, b;
  logic        take;

  assign irq  = 0;            // it never interrupts
  assign take = req && !ready;

  always_ff @(posedge clk) begin
    if (!rst_n) begin
      ready <= 0;
      rdata <= 0;
      a     <= 0;
      b     <= 0;
    end else begin
      ready <= take;
      if (take && we)
        case (addr)
          0: a <= wdata;
          1: b <= wdata;
          default: ;
        endcase
      if (take && !we)
        case (addr)
          0: rdata <= a;
          1: rdata <= b;
          default: rdata <= a + b;
        endcase
    end
  end
endmodule
