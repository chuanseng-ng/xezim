//! A queue member of a struct element of a class's static queue or dynamic
//! array copies whole, as for any other collection of structs (IEEE
//! 1800-2023 §7.10, §7.5, §8.9).
//!
//! `b = C::q[0].args` and `string args[$] = q[i].args;` in a method gave an
//! empty queue, while `C::q[0].args.size()` read 2. A static collection of a
//! class whose name is unique is stored under its bare name, and the
//! element-path lookup accepted a bare name only for an associative array.
//! UVM 1.2 reads `+uvm_set_severity` and `+uvm_set_action` through exactly
//! this form (`m_uvm_applied_cl_sev[i].args`), so both had no effect (#63).
//! The reference simulators print the expected lines.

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

/// From module scope, through `C::`, next to the forms that already worked.
#[test]
fn static_queue_element_member_queue_copies_whole() {
    let src = r#"
typedef struct { string arg; string args[$]; } pt;
class C;
  static pt q[$];
  static pt d[];
  static pt one;
  pt inst_q[$];
endclass
module top;
  pt mq[$];
  initial begin
    pt t; string a[$]; string b[$]; C c = new;
    a.push_back("a"); a.push_back("b");
    t.args = a;
    C::q.push_back(t); C::one = t; c.inst_q.push_back(t); mq.push_back(t);
    C::d = new[1]; C::d[0] = t;
    b = C::q[0].args;     $display("T| static queue: %0d %s", b.size(), b[1]);
    b = C::d[0].args;     $display("T| static dynamic array: %0d", b.size());
    b = C::one.args;      $display("T| static struct: %0d", b.size());
    b = c.inst_q[0].args; $display("T| instance queue: %0d", b.size());
    b = mq[0].args;       $display("T| module queue: %0d", b.size());
  end
endmodule
"#;
    assert_eq!(
        lines(src),
        [
            "T| static queue: 2 b",
            "T| static dynamic array: 2",
            "T| static struct: 2",
            "T| instance queue: 2",
            "T| module queue: 2",
        ]
    );
}

/// Inside methods, by the bare name, as a declaration initializer and an
/// assignment; the UVM 1.2 shape (class-local typedef, extern method).
#[test]
fn static_queue_element_member_queue_copies_whole_in_methods() {
    let src = r#"
class comp;
  typedef struct { string arg; string args[$]; int unsigned used; } parsed_t;
  static parsed_t applied[$];
  extern function void apply();
  function void inline_apply();
    foreach (applied[i]) begin
      string args[$] = applied[i].args;
      $display("T| inline: %0d %s", args.size(), args[0]);
    end
  endfunction
endclass
function void comp::apply();
  static bit initialized = 0;
  if (!initialized) begin
    parsed_t t;
    string args[$];
    args.push_back("uvm_test_top"); args.push_back("DEMOTE");
    t.args = args;
    t.arg = "x";
    applied.push_back(t);
    initialized = 1;
  end
  foreach (applied[i]) begin
    string args[$] = applied[i].args;
    string b[$];
    b = applied[i].args;
    applied[i].used++;
    $display("T| extern: %0d %0d %s", args.size(), b.size(), b[1]);
  end
endfunction
module top;
  initial begin
    comp c = new;
    c.apply();
    c.inline_apply();
    $display("T| used=%0d", comp::applied[0].used);
  end
endmodule
"#;
    assert_eq!(
        lines(src),
        [
            "T| extern: 2 2 DEMOTE",
            "T| inline: 2 uvm_test_top",
            "T| used=1"
        ]
    );
}
