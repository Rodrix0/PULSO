use std::{env, fs, path::PathBuf, process::Command};
#[path = "src/badge.rs"]
mod badge;

fn main() {
    println!("cargo:rerun-if-changed=pulso.manifest");
    println!("cargo:rerun-if-changed=src/badge.rs");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    if env::var("CARGO_CFG_TARGET_ENV").unwrap() == "msvc" {
        println!("cargo:rustc-link-arg-bin=pulso=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg-bin=pulso=/MANIFESTINPUT:pulso.manifest");
        return;
    }
    // Un único icono BGRA de 32 px con máscara AND.
    let mut ico = vec![0, 0, 1, 0, 1, 0, 32, 32, 0, 0, 1, 0, 32, 0];
    for value in [4264u32, 22, 40, 32, 64, 0x200001, 0, 4096, 0, 0, 0, 0] {
        ico.extend(value.to_le_bytes());
    }
    for line in badge::pixels().chunks(32).rev() {
        for pixel in line {
            ico.extend(pixel.to_le_bytes());
        }
    }
    ico.extend([0; 128]);
    fs::write(out.join("pulso.ico"), ico).unwrap();
    fs::copy("pulso.manifest", out.join("pulso.manifest")).unwrap();
    fs::write(
        out.join("app.rc"),
        "1 24 \"pulso.manifest\"\n1 ICON \"pulso.ico\"\n",
    )
    .unwrap();
    let status = Command::new("windres")
        .current_dir(&out)
        .args(["-i", "app.rc", "-O", "coff", "-o", "app.o"])
        .status();
    if status.is_ok_and(|s| s.success()) {
        println!(
            "cargo:rustc-link-arg-bin=pulso={}",
            out.join("app.o").display()
        );
    } else {
        println!(
            "cargo:warning=Sin windres. Se usarán los controles clásicos y el icono en tiempo de ejecución."
        );
    }
}
