use std::{env, path::PathBuf};

fn main() {
    if env::var("TARGET").is_ok_and(|target| target.ends_with("windows-msvc")) {
        // The platform tests load TaskDialogIndirect from Common Controls v6.
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../rustui-gpui-fast/resources/windows/gpui.manifest.xml");
        println!("cargo:rerun-if-changed={}", manifest.display());
        println!("cargo:rustc-link-arg-tests=/MANIFEST:EMBED");
        println!(
            "cargo:rustc-link-arg-tests=/MANIFESTINPUT:{}",
            manifest.display()
        );
    }
}
