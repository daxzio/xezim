//! IEEE 1800-2023 §5.6.1: an escaped identifier is one simple name, whatever
//! it spells. `\u.q ` of a module is not the net `q` of its instance `u`.
//! Netlists name the nets on an instance's ports this way.

use xezim::{simulate, simulate_multi};

fn messages(src: &str) -> Vec<String> {
    let sim = simulate(src, 100).expect("simulate failed");
    sim.output.iter().map(|o| o.message.clone()).collect()
}

const CHILD: &str = "
module c(output [3:0] q); reg [3:0] r = 4'd5; assign q = r; endmodule
";

#[test]
fn net_connected_to_the_port_it_is_named_after() {
    let out = messages(&format!(
        r#"{CHILD}
module t;
  wire [3:0] \u.q ;
  c u (.q(\u.q ));
  initial #5 $display("%0d %0d", u.q, \u.q );
endmodule"#
    ));
    assert_eq!(out, ["5 5"]);
}

#[test]
fn net_not_connected_to_the_port() {
    let out = messages(&format!(
        r#"{CHILD}
module t;
  wire [3:0] \v.q , w;
  c v (.q(w));
  assign \v.q = 4'd9;
  initial #5 $display("%0d %0d %0d", v.q, w, \v.q );
endmodule"#
    ));
    assert_eq!(out, ["5 5 9"]);
}

#[test]
fn net_named_after_a_generate_block() {
    let out = messages(
        r#"
module t;
  wire [3:0] \g[1].q , \h.q ;
  assign \g[1].q = 4'd9;
  assign \h.q = 4'd3;
  for (genvar i = 0; i < 2; i++) begin : g
    wire [3:0] q = 4'(i + 4);
  end
  if (1) begin : h
    wire [3:0] q = 4'd2;
  end
  initial #5 $display("%0d %0d %0d %0d", g[1].q, \g[1].q , h.q, \h.q );
endmodule"#,
    );
    assert_eq!(out, ["5 9 2 3"]);
}

#[test]
fn registers_memories_and_selects() {
    let out = messages(&format!(
        r#"{CHILD}
module t;
  wire [3:0] w;
  reg [3:0] \u.q ;
  reg [7:0] \u.mem [0:3];
  c u (.q(w));
  initial begin
    \u.q = 4'd8;
    \u.q [0] = 1'b1;
    \u.mem [2] = 8'h5a;
    \u.mem [3] <= 8'hc3;
    #1 $display("%0d %0d %h %h %h", u.q, \u.q , \u.mem [2], \u.mem [3][7:4], \u.q [3:2]);
  end
endmodule"#
    ));
    assert_eq!(out, ["5 9 5a c 2"]);
}

/// The port is declared in a file read after the one that connects it.
#[test]
fn escaped_port_connected_from_an_earlier_file() {
    let top = r#"
module t;
  wire [3:0] y;
  m i (.\u.q (y));
  initial #5 $display("%0d %0d %0d", y, i.\u.q , i.u.q);
endmodule"#
        .to_string();
    let lib = format!(
        r#"{CHILD}
module m(output [3:0] \u.q );
  wire [3:0] n;
  c u (.q(n));
  assign \u.q = n + 4'd1;
endmodule"#
    );
    let sim = simulate_multi(
        &[top, lib],
        100,
        Some("t"),
        &[],
        &[],
        None,
        false,
        None,
        None,
        &[],
        &[],
        None,
        &[],
        0,
        u64::MAX,
        None,
        &[],
        None,
        None,
        None,
        None,
        false,
    )
    .expect("simulate failed");
    let out: Vec<String> = sim.output.iter().map(|o| o.message.clone()).collect();
    assert_eq!(out, ["6 6 5"]);
}

#[test]
fn m_shows_the_name_as_written() {
    let out = messages(
        r#"
module leaf; initial $display("%m"); endmodule
module mid; leaf v (); endmodule
module t;
  mid u ();
  leaf \u.v ();
endmodule"#,
    );
    assert_eq!(out, ["t.u.v", "t.u.v"]);
}
