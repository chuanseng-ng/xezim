// §4.4.2.3, §38.34: C code drives `clk` with zero-delay vpiInertialDelay
// puts, the way cocotb's Clock does. From the value-change callback of the
// second rising edge it writes `d` with another zero-delay inertial put; the
// flop woken by that edge samples the old `d`, and the new value reaches `q`
// one cycle later. A vpiNoDelay write of `d2` in the same callback is visible
// at once, so `q2` takes it at that edge. See tests/dpi/vpi_inertial_edge_put.c.
module top;
  logic clk = 0;
  logic [7:0] d = 0, q = 0;
  logic [7:0] d2 = 0, q2 = 0;
  always @(posedge clk) q <= d;
  always @(posedge clk) q2 <= d2;
  initial #40 $finish;
endmodule
