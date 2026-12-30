// §7.4.1, §37.17: vpi_handle_by_index on a vector with several packed
// dimensions selects in the outermost dimension left, down to a bit:
// logic, ascending and negative ranges, and packed arrays of enums and
// structs, inside an unpacked array too. Reads, writes and value-change
// callbacks go through the sub-handles. See tests/dpi/vpi_packed_dims.c.
typedef enum logic [1:0] { RED, GREEN, BLUE, WHITE } color_e;
typedef struct packed { logic [1:0] a; logic [2:0] b; } s_t;
module top;
  logic [7:0][3:0] p2 = 32'h76543210;
  logic [1:0][2:0][3:0] p3 = 24'hABCDEF;
  logic [5:4][0:2][1:-1] pm = 18'h2A5A5;
  color_e [1:0][3:0] pe = 16'h1B1B;
  s_t [1:0] ps = 10'h2AB;
  logic [1:0][3:0] um [2] = '{8'h12, 8'h34};
  logic [3:0] o2;
  assign o2 = p2[1];
  initial begin
    #1 p2[0][3] = 1'b1;
    #2;
    if (o2 !== 4'hD) $display("SV FAIL o2=%h", o2);
    if (p3 !== 24'hABCD6F) $display("SV FAIL p3=%h", p3);
    $display("SV checks done");
  end
endmodule
