// Two class methods the compiled-method tier hands back to the interpreter
// on each call: one with a `ref` formal bound to a static variable (§13.5.2),
// one whose type-parameter result is bound to `real` (§8.25, §13.4.1).
// Under XEZIM_FALLBACK_SITES=1 each must be named once as a call-decline.
module top;
  class cbs #(type T = int);
    static int q[$];
    static function int get_first(ref int itr, input T obj);
      for (itr = 0; itr < q.size(); ++itr)
        if (q[itr] > 1) return q[itr];
      return -1;
    endfunction
  endclass
  class box #(type T = int);
    T v;
    function T get();
      return v;
    endfunction
  endclass
  int it;
  initial begin
    box #(real) b = new;
    int found;
    real r;
    b.v = 1.5;
    repeat (3) cbs#(int)::q.push_back(2);
    repeat (100) begin
      found = cbs#(int)::get_first(it, 0);
      r = b.get();
    end
    if (found == 2 && it == 0 && r == 1.5) $display("TAG_PASS");
    else $display("TAG_FAIL found=%0d it=%0d r=%f", found, it, r);
  end
endmodule
