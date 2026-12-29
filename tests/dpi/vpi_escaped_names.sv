// §5.6.1, §38.21: VPI names escaped identifiers in their escaped form,
// backslash and terminating space included (`\weird.signal[1] `), and
// vpi_handle_by_name finds them by that name, absolute or relative to a
// scope. An escaped identifier that is also a legal simple identifier
// (`\bus$x `) is the same name as `bus$x`. See tests/dpi/vpi_escaped_names.c.
module top;
  logic \weird.signal[1] ;
  logic [3:0] \bus$x ;
  logic plain;
  assign plain = \weird.signal[1] ;
  sub u (.\p.q (plain));
  initial begin
    #2;
    if (\weird.signal[1] !== 1'b1) $display("SV FAIL weird.signal[1]=%b", \weird.signal[1] );
    if (plain !== 1'b1) $display("SV FAIL plain=%b", plain);
    if (\bus$x !== 4'h9) $display("SV FAIL bus$x=%h", \bus$x );
    $display("SV checks done");
  end
endmodule

module sub(input logic \p.q );
  parameter \w-idth = 3;
  logic \in[0] ;
endmodule
