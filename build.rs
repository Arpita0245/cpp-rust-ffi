fn main() {
    println!("cargo:rerun-if-changed=cpp/lib.cpp");
    println!("cargo:rerun-if-changed=cpp/wrapper.h");

    cc::Build::new()
        .cpp(true)
        .file("cpp/lib.cpp")
        .include("cpp")
        .compile("cpp_lib");

    let bindings = bindgen::Builder::default()
        .header("cpp/wrapper.h")
        .generate()
        .expect("Unable to generate bindings");

    bindings
        .write_to_file("src/bindings.rs")
        .expect("Couldn't write bindings!");
}