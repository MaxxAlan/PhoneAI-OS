// SPDX-License-Identifier: CC0-1.0
use std::{env, path::PathBuf, process::Command};
fn checked(c: &mut Command) {
    assert!(c.status().expect("native compiler/archive tool unavailable").success(), "native module build failed");
}
fn main() {
    println!("cargo:rerun-if-changed=kernel/model/gguf.c");
    println!("cargo:rerun-if-changed=kernel/model/gguf.h");
    let target = env::var("TARGET").unwrap();
    let host = env::var("HOST").unwrap();
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let object = out.join("gguf.o");
    let archive = out.join("libphoneai_gguf.a");
    let mut cc = Command::new("clang");
    cc.args(["-std=c11", "-O2", "-Wall", "-Wextra", "-Werror"]);
    if target == "aarch64-unknown-none-softfloat" {
        cc.args(["--target=aarch64-none-elf", "-march=armv8-a", "-mgeneral-regs-only", "-ffreestanding", "-fno-builtin", "-fno-stack-protector"]);
    } else {
        assert_eq!(target, host, "unsupported native module target");
        cc.arg("-fPIC");
    }
    checked(cc.args(["-c", "kernel/model/gguf.c", "-o"]).arg(&object));
    checked(Command::new("ar").arg("crs").arg(&archive).arg(&object));
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=phoneai_gguf");
}
