//! §13.5: argument binding — an argument past the last formal, or a formal
//! left without an actual and without a default, is an error; defaults and
//! named arguments still bind. Each rejected case is also rejected by the
//! reference simulator.

use xezim::simulate;

fn rejected(src: &str) -> String {
    match simulate(src, 100) {
        Ok(_) => panic!("accepted an illegal design:\n{src}"),
        Err(e) => e,
    }
}

#[test]
fn arguments_bind_to_formals() {
    let e = rejected(
        "module top; function int f(int a); return a; endfunction\n\
         initial $display(f(1, 2)); endmodule",
    );
    assert!(e.contains("too many arguments"), "{e}");
    rejected(
        "module top; function int f(int a = 1, int b = 2); return a; endfunction\n\
         initial $display(f( , , )); endmodule",
    );
    let e = rejected(
        "module top; task t(input int a, output int b); b = a; endtask\n\
         initial t(1); endmodule",
    );
    assert!(e.contains("no actual argument"), "{e}");
}

#[test]
fn defaults_and_named_arguments_bind() {
    let src = r#"
module top;
  function automatic int sum(int a, int b = 2, int c = 3);
    return a + b + c;
  endfunction
  task automatic t(input int a, output int b, input int c = 4);
    b = a + c;
  endtask
  int i, o;
  initial begin
    i = sum(1) + sum(1, 1) + sum(.a(1), .c(1)) + sum(1, , 0);
    t(1, o);
    $display("A|%0d %0d", i, o);
  end
endmodule
"#;
    let sim = simulate(src, 10).expect("legal calls must run");
    assert!(
        sim.output.iter().any(|o| o.message == "A|18 5"),
        "{:?}",
        sim.output
    );
}

/// §8.7, §13.5: a constructor call binds its actuals to the class's own
/// `new`, as any other call does; a class that declares none has the
/// implicit `new()` with no formals (#812). Each rejected case is also
/// rejected by the reference simulator.
#[test]
fn constructor_arguments_bind_to_formals() {
    let classes = "class E; int x; endclass\n\
        class B; function new(int a); endfunction endclass\n\
        class D extends B; function new(); super.new(1); endfunction endclass\n\
        class F extends B; function new(int a, int b = 2); super.new(a); endfunction endclass\n";
    for (stmt, msg) in [
        (
            "E e; e = new(1);",
            "too many arguments to 'E::new': it has 0",
        ),
        (
            "D d; d = new(5);",
            "too many arguments to 'D::new': it has 0",
        ),
        (
            "F f; f = new();",
            "no actual argument for formal 'a' of 'F::new'",
        ),
        (
            "F f; f = new(.b(3));",
            "no actual argument for formal 'a' of 'F::new'",
        ),
        (
            "B b; b = F::new(1, 2, 3);",
            "too many arguments to 'F::new': it has 2",
        ),
        (
            "B b; b = new;",
            "no actual argument for formal 'a' of 'B::new'",
        ),
        (
            "B b = new(1, 2);",
            "too many arguments to 'B::new': it has 1",
        ),
    ] {
        let src = format!("{classes}module top;\n  initial begin\n    {stmt}\n  end\nendmodule\n");
        let e = rejected(&src);
        assert!(e.contains(msg), "{stmt}: {e}");
    }
    let e = rejected(
        "class P; function new(int a); endfunction endclass\n\
         class H; P p = new(); endclass\n\
         module top; H h = new; endmodule",
    );
    assert!(
        e.contains("no actual argument for formal 'a' of 'P::new'"),
        "{e}"
    );
}

/// Defaults, named arguments, `C::new`, the implicit constructor and a
/// parameterized class's default all bind; expected values are the reference
/// simulator's.
#[test]
fn constructor_defaults_and_named_arguments_bind() {
    let src = r#"
class B; int v; function new(int a); v = a; endfunction endclass
class F extends B;
  int w;
  function new(int a, int b = 2); super.new(a); w = b; endfunction
endclass
class E; int x = 7; endclass
class G #(int W = 8); int v; function new(int a = W); v = a; endfunction endclass
module top;
  initial begin
    F f1 = new(1);
    F f2 = new(.b(3), .a(4));
    B b = F::new(5, 6);
    E e = new;
    G #(4) g = new();
    $display("A|%0d %0d %0d %0d %0d %0d %0d", f1.v, f1.w, f2.v, f2.w, b.v, e.x, g.v);
  end
endmodule
"#;
    let sim = simulate(src, 10).expect("legal constructor calls");
    assert!(
        sim.output.iter().any(|o| o.message == "A|1 2 4 3 5 7 4"),
        "{:?}",
        sim.output
    );
}

/// §8.25, §8.7, §13.5: a parameterized class body is checked with the
/// class each specialization binds to its type parameter, so `T o = new();`
/// in a specialization with a class whose constructor needs arguments is an
/// error, as for the direct call. This is the shape of a `uvm_component`
/// registered with `uvm_object_utils`. The reference simulators reject both
/// forms.
#[test]
fn constructor_arguments_bind_in_class_specializations() {
    let e = rejected(
        "class registry #(type T = int);\n\
           static function T make(); T o = new(); return o; endfunction\n\
         endclass\n\
         class c; function new(string name, int x); endfunction endclass\n\
         module top;\n\
           initial begin c o = registry#(c)::make(); end\n\
         endmodule\n",
    );
    assert!(
        e.contains("no actual argument for formal 'name' of 'c::new'")
            && e.contains("in specialization registry#(T=class c"),
        "{e}"
    );
    let e = rejected(
        "class obj_registry #(type T = int, string Tname = \"\");\n\
           static function T create(string name);\n\
             T obj;\n\
             if (name == \"\") obj = new(); else obj = new(name);\n\
             return obj;\n\
           endfunction\n\
         endclass\n\
         class comp;\n\
           typedef obj_registry#(comp, \"comp\") type_id;\n\
           function new(string name, comp parent); endfunction\n\
         endclass\n\
         module top;\n\
           initial begin comp c = comp::type_id::create(\"c\"); end\n\
         endmodule\n",
    );
    assert!(
        e.contains("no actual argument for formal 'parent' of 'comp::new'"),
        "{e}"
    );
}

/// §8.7, §13.5: constructors are not inherited, so a class that extends a
/// specialization (`extends base#(int)`, as UVM components extend
/// `uvm_sequencer#(...)`) has its own `new` checked, from outside and from
/// its own body. The second form is what `uvm_object_utils` expands to on a
/// component: `T tmp; tmp = new(name);`. The reference simulators reject both.
#[test]
fn constructor_arguments_bind_in_classes_extending_specializations() {
    let e = rejected(
        "class base #(type T = int);\n\
           function new(string name, int p); endfunction\n\
         endclass\n\
         class d extends base #(int);\n\
           function new(string name, int p); super.new(name, p); endfunction\n\
         endclass\n\
         module top; initial begin d x = new(\"a\"); end endmodule\n",
    );
    assert!(
        e.contains("no actual argument for formal 'p' of 'd::new'"),
        "{e}"
    );
    let e = rejected(
        "class base #(type T = int);\n\
           function new(string name, int p); endfunction\n\
         endclass\n\
         class comp extends base #(int);\n\
           function base#(int) create(string name = \"\");\n\
             comp tmp;\n\
             if (name == \"\") tmp = new(); else tmp = new(name);\n\
             return tmp;\n\
           endfunction\n\
           function new(string name, int parent); super.new(name, parent); endfunction\n\
         endclass\n\
         module top; initial begin comp c = new(\"c\", 0); end endmodule\n",
    );
    assert!(
        e.contains("no actual argument for formal 'parent' of 'comp::new'"),
        "{e}"
    );
}

/// §8.25: specializations whose bound class accepts the call, or that bind
/// no class, still run.
#[test]
fn constructor_calls_in_matching_specializations_run() {
    let src = r#"
class registry #(type T = int);
  static function T make(string n); T o = new(n); return o; endfunction
endclass
class box #(type T = int);
  T v;
endclass
class obj;
  string name;
  function new(string name = "anon"); this.name = name; endfunction
endclass
class sub extends box #(int);
  int k;
  function new(int k = 4); this.k = k; endfunction
  function sub dup(); sub s; s = new(); return s; endfunction
endclass
module top;
  typedef registry#(obj) obj_reg;
  initial begin
    obj o = obj_reg::make("x");
    obj p = registry#(obj)::make("y");
    box #(int) b = new;
    sub s = new;
    b.v = 3;
    s = s.dup();
    $display("A|%s %s %0d %0d", o.name, p.name, b.v, s.k);
  end
endmodule
"#;
    let sim = simulate(src, 10).expect("legal constructor calls in specializations");
    assert!(
        sim.output.iter().any(|o| o.message == "A|x y 3 4"),
        "{:?}",
        sim.output
    );
}
