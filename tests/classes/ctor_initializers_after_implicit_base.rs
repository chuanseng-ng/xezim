//! A class's property initializers run when its base constructor returns,
//! before the rest of its own constructor body, also when the base class
//! declares no `new` (IEEE 1800-2023 §8.7).
//!
//! §8.7: "after the superclass constructor call (if any) completes, each
//! property of the class shall be initialized as specified by its
//! declaration ..., and then the remaining statements of the constructor are
//! executed." When `super.new()` reached a base with only the implicit
//! constructor, the caller's initializers waited for the end of
//! construction. They then ran after every constructor body and overwrote
//! what the bodies had assigned. UVM 1.2's `uvm_line_printer` sets
//! `newline = " "` in its constructor, but kept `uvm_tree_printer`'s `"\n"`,
//! so it printed a multi-line tree (#62). The reference simulators print the
//! expected lines.

use xezim::simulate;

fn lines(src: &str) -> Vec<String> {
    simulate(src, 100)
        .expect("design runs")
        .output
        .iter()
        .map(|o| o.message.clone())
        .filter(|m| m.starts_with("T|"))
        .collect()
}

/// `super.new()` into a base with no `new`, written explicitly.
#[test]
fn initializers_run_after_explicit_super_new_of_implicit_base() {
    let src = r#"
class A; endclass
class B extends A;
  string s = "nl";
  function new(); super.new(); $display("T| B after super s=%s", s); s = "sp"; endfunction
endclass
module top; initial begin B b = new; $display("T| after s=%s", b.s); end endmodule
"#;
    assert_eq!(lines(src), ["T| B after super s=nl", "T| after s=sp"]);
}

/// Three levels: the derived constructor calls the middle one implicitly,
/// and the middle one calls the base's implicit constructor explicitly.
#[test]
fn middle_class_initializers_run_before_derived_body() {
    let src = r#"
class A; int k = 1; endclass
class B extends A;
  string s = "nl";
  function new(); super.new(); endfunction
endclass
class D extends B;
  function new(); $display("T| D start s=%s", s); s = "sp"; endfunction
endclass
module top; initial begin D d = new; $display("T| after s=%s", d.s); end endmodule
"#;
    assert_eq!(lines(src), ["T| D start s=nl", "T| after s=sp"]);
}

/// The UVM 1.2 printer shape: a virtual base whose initializers construct
/// objects, an extern middle constructor and a derived constructor that
/// overrides the middle class's initializer.
#[test]
fn printer_shaped_hierarchy_keeps_constructor_assignments() {
    let src = r#"
package pk;
  class knobs_t; int indent = 2; int size = 1; endclass
  class stack_t; endclass
  virtual class printer;
    knobs_t knobs = new;
    stack_t m_scope = new;
    string m_string;
  endclass
  class tree_printer extends printer;
    string newline = "\n";
    extern function new();
  endclass
  class line_printer extends tree_printer;
    function new();
      newline = " ";
      knobs.indent = 0;
    endfunction
  endclass
  function tree_printer::new();
    super.new();
    knobs.size = 0;
  endfunction
endpackage
module top;
  import pk::*;
  class my_tp extends tree_printer;
    function new();
      $display("T| my_tp start nl=%0d", newline == "\n");
      newline = " ";
    endfunction
  endclass
  initial begin
    my_tp a; line_printer c;
    a = new; $display("T| my_tp after space=%0d", a.newline == " ");
    c = new; $display("T| line after space=%0d indent=%0d size=%0d", c.newline == " ", c.knobs.indent, c.knobs.size);
  end
endmodule
"#;
    assert_eq!(
        lines(src),
        [
            "T| my_tp start nl=1",
            "T| my_tp after space=1",
            "T| line after space=1 indent=0 size=0"
        ]
    );
}

/// Repeated construction, past the compiled-method tier, with constructor
/// arguments and initializers at two levels.
#[test]
fn initializer_order_holds_across_repeated_construction() {
    let src = r#"
class A; int k = 1; endclass
class B extends A;
  string s = "nl";
  int seen;
  function new(); super.new(); seen = (s == "nl"); s = "sp"; endfunction
endclass
class D extends B;
  int d0 = 3;
  function new(int v); d0 = d0 + v; endfunction
endclass
module top;
  initial begin
    int ok = 0;
    for (int i = 0; i < 100; i++) begin
      D d;
      d = new(i);
      ok += (d.seen == 1 && d.s == "sp" && d.d0 == 3 + i);
    end
    $display("T| ok=%0d", ok);
  end
endmodule
"#;
    assert_eq!(lines(src), ["T| ok=100"]);
}
