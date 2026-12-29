//! A static property of a class declared in a module, whose initializer
//! constructs an object or calls a function, runs after the initializers of
//! the package variables it reads (IEEE 1800-2023 §6.8, §8.9, §26.3).
//!
//! §6.8 runs static initializers before any procedure, and §26.3 elaborates
//! a package before the design units that import it. The reference
//! simulators and Verilator agree on this order, and UVM 1.2 relies on it:
//! `simple/phases/timeout` declares `local static tb_timer m_global =
//! new("global_timer", null);` in a module, and the `uvm_component`
//! constructor reads `uvm_pkg::uvm_cmdline_proc`. Before the fix the class
//! initializer ran first, so it read a null handle (#61).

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

const PKG: &str = r#"
package pk;
  class proc;
    string argv[$];
    static proc inst;
    static function proc get();
      if (inst == null) begin
        inst = new;
        inst.argv.push_back("+arg");
      end
      return inst;
    endfunction
  endclass
  proc g = proc::get();
  function int argc(); return g == null ? -1 : g.argv.size(); endfunction
  class comp;
    int seen;
    function new(); seen = argc(); endfunction
  endclass
endpackage
"#;

/// `static timer m = new;` in a module class: its constructor, inherited
/// from a package class, sees the package's handle set.
#[test]
fn module_class_static_new_sees_package_initializers() {
    let src = format!(
        "{PKG}
module top;
  import pk::*;
  class timer extends comp;
    static timer m = new;
    function new(); super.new(); endfunction
  endclass
  initial $display(\"T| m=%0d\", timer::m.seen);
endmodule
"
    );
    assert_eq!(lines(&src), ["T| m=1"]);
}

/// The same through a two-level module class hierarchy, and a static whose
/// initializer is a function call; the reference simulators print
/// `m=1 s=1 n=11`.
#[test]
fn module_class_static_calls_see_package_initializers() {
    let src = format!(
        "{PKG}
module top;
  import pk::*;
  class timer extends comp;
    static timer m = new;
    function new(); super.new(); endfunction
  endclass
  class slow_timer extends timer;
    static slow_timer s = new;
    function new(); super.new(); endfunction
  endclass
  class reg_once;
    static int n = argc() + 10;
  endclass
  initial $display(\"T| m=%0d s=%0d n=%0d\", timer::m.seen, slow_timer::s.seen, reg_once::n);
endmodule
"
    );
    assert_eq!(lines(&src), ["T| m=1 s=1 n=11"]);
}
