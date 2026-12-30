//! IEEE 1800-2023 §5.6.1, §21.7, §38.21: a net named `\u.q ` beside an
//! instance `u` is an object of its own for VPI and in a VCD file. The escape
//! in `t.\u.q ` tells it from the net `t.u.q`.

use std::path::{Path, PathBuf};
use std::process::Command;

const DRIVER_C: &str = r#"
#include <stdio.h>
#include "vpi_user.h"

static void show(const char *name) {
    s_vpi_value v;
    char own[64];
    vpiHandle h = vpi_handle_by_name((PLI_BYTE8 *)name, NULL);
    if (!h) {
        printf("T|%s none\n", name);
        return;
    }
    v.format = vpiIntVal;
    vpi_get_value(h, &v);
    snprintf(own, sizeof own, "%s", vpi_get_str(vpiName, h));
    printf("T|%s: %s|%s|%d\n", name, own, vpi_get_str(vpiFullName, h), v.value.integer);
}

static PLI_INT32 done(p_cb_data cb) {
    vpiHandle it, h;
    (void)cb;
    show("t.u.q");
    show("t.\\u.q ");
    it = vpi_iterate(vpiNet, vpi_handle_by_name("t", NULL));
    while (it && (h = vpi_scan(it)))
        printf("T|net %s\n", vpi_get_str(vpiName, h));
    return 0;
}

static void boot(void) {
    s_cb_data cb = {0};
    cb.reason = cbEndOfSimulation;
    cb.cb_rtn = done;
    vpi_register_cb(&cb);
}

void (*vlog_startup_routines[])(void) = {boot, 0};
"#;

const TOP_SV: &str = r#"
module c(output [3:0] q);
  reg [3:0] r = 4'd5;
  assign q = r;
endmodule
module t;
  wire [3:0] \u.q , w;
  c u (.q(w));
  assign \u.q = 4'd9;
  initial begin
    $dumpfile("t.vcd");
    $dumpvars(0, t);
    #5 $finish;
  end
endmodule
"#;

/// A scratch directory holding the compiled driver and `top.sv`.
fn setup() -> (PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!("xezim_vpi_escaped_dot_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let c = dir.join("drv.c");
    let so = dir.join("drv.so");
    std::fs::write(&c, DRIVER_C).unwrap();
    std::fs::write(dir.join("top.sv"), TOP_SV).unwrap();
    let include = Path::new(env!("CARGO_MANIFEST_DIR")).join("include");
    let mut cc = Command::new("cc");
    cc.args(["-shared", "-fPIC", "-Wall", "-I"]).arg(&include);
    if cfg!(target_os = "macos") {
        cc.arg("-Wl,-undefined,dynamic_lookup");
    }
    let ok = cc
        .arg(&c)
        .arg("-o")
        .arg(&so)
        .status()
        .expect("failed to launch cc")
        .success();
    assert!(ok, "cc failed for {}", c.display());
    (dir, so)
}

#[test]
fn an_escaped_net_named_like_a_path_is_its_own_object() {
    let (dir, so) = setup();
    let out = Command::new(env!("CARGO_BIN_EXE_xezim"))
        .arg("--vpi-lib")
        .arg(&so)
        .args(["--no-cache", "--wave", "-s", "t", "top.sv"])
        .current_dir(&dir)
        .output()
        .expect("failed to run xezim");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
    let mut lines: Vec<&str> = text.lines().filter(|l| l.starts_with("T|")).collect();
    lines.sort();
    assert_eq!(
        lines,
        [
            r"T|net u.q",
            r"T|net w",
            r"T|t.\u.q : u.q|t.u.q|9",
            r"T|t.u.q: q|t.u.q|5",
        ],
        "{text}"
    );

    // One `\u.q` in the scope `t`, and the `q` of the scope `u` below it.
    let vcd = std::fs::read_to_string(dir.join("t.vcd")).unwrap();
    let decls: Vec<&str> = vcd
        .lines()
        .filter(|l| l.starts_with("$var") || l.starts_with("$scope"))
        .collect();
    let has = |what: &str| decls.iter().filter(|l| l.contains(what)).count();
    assert_eq!(has(r" \u.q "), 1, "{decls:?}");
    assert_eq!(has("$scope module u "), 1, "{decls:?}");
    assert_eq!(has(" q "), 1, "{decls:?}");
    let _ = std::fs::remove_dir_all(&dir);
}
