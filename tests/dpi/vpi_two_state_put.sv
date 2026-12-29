// §6.11.2, §38.34: x and z bits that vpi_put_value writes into a 2-state
// object (`bit`, `int`, `byte`, `shortint`) become 0, in every value format
// and for immediate, inertial, transport and force writes. A 4-state `logic`
// keeps them. tests/dpi/vpi_two_state_put.c makes the puts at time 0 and
// checks the VPI reads; this module checks what SV code sees.
module top;
  bit [1:0] v_bits;
  int s_int;
  bit [3:0] sel_bits = 4'b1111;
  byte f_byte;
  byte i_byte;
  shortint t_short;
  logic [1:0] v_logic;
  initial begin
    #3;
    if (v_bits !== 2'b00) $display("SV FAIL v_bits=%b", v_bits);
    if (s_int !== 0) $display("SV FAIL s_int=%b", s_int);
    if (sel_bits !== 4'b1101) $display("SV FAIL sel_bits=%b", sel_bits);
    if (f_byte !== 8'h00) $display("SV FAIL f_byte=%b", f_byte);
    if (i_byte !== 8'h00) $display("SV FAIL i_byte=%b", i_byte);
    if (t_short !== 16'h0000) $display("SV FAIL t_short=%b", t_short);
    if (v_logic !== 2'bxz) $display("SV FAIL v_logic=%b", v_logic);
    $display("SV checks done");
  end
endmodule
