// SPDX-License-Identifier: MIT
// Author:  Giovanni Santini
// Mail:    giovanni.santini@proton.me
// Github:  @San7o

// This script gets executed AFTER building the dependencies, but
// BEFORE building the project

fn main() {
    
    // Build scripts communicate with Cargo by printing to
    // stdout. Cargo will interpret each line that starts with cargo::
    // as an instruction that will influence compilation of the
    // package. All other lines are ignored.

    // Tell cargo to rerun the build script when the C cource changes
    println!("cargo:rerun-if-changed=libhello/libhello.c");
    println!("cargo:rerun-if-changed=libhello/libhello.h");

    // Note: you can only build static libraries with CC, use Command
    // instead to build shared libraries
    cc::Build::new()
        .file("libhello/libhello.c")
        .compile("libhello");

    // Use the following commands to link to shared libraries
    //println!("cargo:rustc-link-search=native=libhello"); // directory
    //println!("cargo:rustc-link-lib=hello");
    
    // Generate bindings with bindgen
    let bindings = bindgen::Builder::default()
        .header("libhello/libhello.h")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("Unable to generate bindings");
    // Write bindings to bindings.rs
    let out_path = std::path::PathBuf::from("./src");
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write bindings!");
}
