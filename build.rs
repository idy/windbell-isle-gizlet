use std::{env, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var_os("CARGO_FEATURE_GIZLET_OS").is_some() {
        println!("cargo:rerun-if-env-changed=GIZLET_RAYLIB_LIB");
        let runtime = PathBuf::from(
            env::var_os("GIZLET_RAYLIB_LIB")
                .expect("Set GIZLET_RAYLIB_LIB to the Runtime 1 raylib 6.0 library directory"),
        );
        let library = runtime.join("libraylib.so");
        assert!(library.is_file(), "Missing {}", library.display());
        println!("cargo:rerun-if-changed={}", library.display());
        println!("cargo:rustc-link-search=native={}", runtime.display());
    }
}
