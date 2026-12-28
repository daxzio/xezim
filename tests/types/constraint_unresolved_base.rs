//! §8.13, §8.25, §18.3: the constraint of a class that extends a type
//! parameter or a typedef name reads the members of that base.
use xezim::simulate;

fn check(source: &str) {
    let sim = simulate(source, 100).unwrap_or_else(|e| panic!("{e}\n{source}"));
    let out: Vec<_> = sim.output.iter().map(|o| o.message.as_str()).collect();
    assert_eq!(out, ["ok=1 r_w=1 a=5"], "{source}");
}

const BASE: &str = "class base; rand bit r_w; rand bit [7:0] a; endclass\n";
const RUN: &str = "initial begin wr w; bit ok; w = new; ok = w.randomize();\n\
                   $display(\"ok=%0d r_w=%0d a=%0d\", ok, w.r_w, w.a); end\n";
const C: &str = "constraint c {r_w == 1; a == 5;}";

fn classes() -> Vec<String> {
    vec![
        format!("class e #(type T) extends T; {C} endclass typedef e #(base) wr;"),
        format!("class e #(type T = base) extends T; {C} endclass typedef e #() wr;"),
        format!(
            "class m #(type T) extends T; endclass \
             class e #(type T) extends m #(T); {C} endclass typedef e #(base) wr;"
        ),
        format!("class m #(type T) extends T; endclass class wr extends m #(base); {C} endclass"),
        format!("typedef base bt; class wr extends bt; {C} endclass"),
    ]
}

#[test]
fn package_class_constraints_read_members_of_an_unresolved_base() {
    for c in classes() {
        check(&format!(
            "package p;\n{BASE}{c}\nendpackage\nmodule top; import p::*;\n{RUN}endmodule\n"
        ));
    }
}

#[test]
fn module_class_constraints_read_members_of_an_unresolved_base() {
    for c in classes() {
        check(&format!("module top;\n{BASE}{c}\n{RUN}endmodule\n"));
    }
}
