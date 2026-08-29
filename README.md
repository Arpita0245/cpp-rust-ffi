# Rust FFI Wrapper for C++ String Utilities

## Overview

This project demonstrates interoperability between Rust and C++ using Foreign Function Interface (FFI). A C++ library provides basic string utility functions, while Rust exposes a safe and idiomatic API for applications to use those functions.

The project uses the `cc` crate to compile the C++ implementation and the `bindgen` crate to automatically generate Rust FFI bindings from a C-compatible header.

## Features

The C++ library provides four string utility functions:

* `str_length()` — Calculates the length of a string.
* `str_reverse()` — Reverses a string and returns a newly allocated C string.
* `count_vowels()` — Counts vowels in a string.
* `to_uppercase()` — Converts a string to uppercase.

A fifth function, `free_string()`, releases memory allocated by the C++ string-returning functions.

## Project Structure

```text
cpp-rust-ffi/
│
├── cpp/
│   ├── lib.cpp
│   └── wrapper.h
│
├── src/
│   ├── lib.rs
│   ├── main.rs
│   └── bindings.rs
│
├── tests/
│   └── string_utils_test.rs
│
├── build.rs
├── Cargo.toml
├── Cargo.lock
└── README.md
```

## Technologies Used

* Rust
* C++
* Cargo
* `cc` crate
* `bindgen` crate
* C-compatible FFI using `extern "C"`

## Build Requirements

The project requires:

* Rust toolchain
* Cargo
* A C++ compiler compatible with the Rust MSVC toolchain
* LLVM/Clang for `bindgen`

Verify Rust:

```bash
rustc --version
cargo --version
```

Verify Clang:

```bash
clang --version
```

On Windows, LLVM/Clang must be installed and its `bin` directory must be available to the environment used by `bindgen`.

## Building the Project

From the project directory, run:

```bash
cargo build
```

Cargo executes `build.rs`, which:

1. Compiles `cpp/lib.cpp` using the `cc` crate.
2. Includes the `cpp` directory.
3. Generates Rust bindings from `cpp/wrapper.h` using `bindgen`.
4. Writes the generated bindings to `src/bindings.rs`.
5. Links the compiled C++ library with the Rust crate.

The build script also uses `cargo:rerun-if-changed` for the C++ source and header so changes to either file cause the build script to run again.

## Running the Example

Run:

```bash
cargo run
```

Example output:

```text
Input: Hello Rust and C++
String length: 18
Number of vowels: 4
Reversed string: ++C dna tsuR olleH
Uppercase string: HELLO RUST AND C++
```

## Safe Rust API

The public API is implemented in `src/lib.rs`.

Example:

```rust
use cpp_rust_ffi::{
    string_length,
    count_vowels,
    reverse_string,
    to_uppercase,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = "Hello Rust";

    println!("Length: {}", string_length(input)?);
    println!("Vowels: {}", count_vowels(input)?);
    println!("Reverse: {}", reverse_string(input)?);
    println!("Uppercase: {}", to_uppercase(input)?);

    Ok(())
}
```

The public functions use normal Rust types and do not require callers to write `unsafe` code.

## Memory Management

The C++ implementation allocates memory for the results of `str_reverse()` and `to_uppercase()` using `new[]`.

Rust receives the returned pointer and converts the C string into an owned Rust `String`. After the conversion, Rust calls the C++ `free_string()` function.

The C++ `free_string()` function uses `delete[]` to release memory allocated by C++.

Therefore, memory allocated by C++ is also released by C++, avoiding mismatched allocation and deallocation.

The ownership flow is:

```text
C++ allocates char*
        ↓
Rust receives pointer
        ↓
Rust converts to String
        ↓
Rust calls free_string()
        ↓
C++ performs delete[]
```

## Error Handling

The Rust wrapper defines `FfiError` for FFI-related failures.

The wrapper handles:

* Input strings containing embedded null bytes.
* Null pointers returned by C++.
* Invalid UTF-8 returned by C++.

Rust's `CString::new()` is used to safely convert Rust strings into null-terminated C strings.

## Unicode Considerations

Rust strings are UTF-8 encoded, while the C++ implementation operates on `char` sequences.

The current C++ implementation therefore performs byte-oriented operations for functions such as reversal. Standard C/C++ character conversion functions are used for uppercase conversion, so full Unicode-aware character transformations are not guaranteed.

The tests include Unicode input to verify that the FFI boundary handles Unicode input without crashes or undefined behavior.

## Testing

Integration tests are located in:

```text
tests/string_utils_test.rs
```

Run all tests with:

```bash
cargo test
```

The test suite covers:

* Basic string length
* Empty strings
* Single-character strings
* Vowel counting
* String reversal
* Uppercase conversion
* Special characters
* Unicode input
* Embedded null-byte input
* Error handling

The current test suite contains nine integration tests, all of which pass successfully.

## Design Decisions

The project separates the unsafe C++ FFI layer from the safe public Rust API. The C++ functions are exposed through a C-compatible header using `extern "C"` linkage, which prevents C++ name mangling and allows Rust to link with the compiled library reliably.

The `cc` crate is used in `build.rs` to compile the C++ implementation, while `bindgen` generates Rust declarations from `wrapper.h`. The build script also uses `cargo:rerun-if-changed` directives so that changes to the C++ source or header trigger the build process again.

The generated `bindings.rs` file contains the low-level FFI declarations and is kept separate from the public API. All calls to these declarations are contained inside `src/lib.rs`, while public functions use safe Rust types such as `&str`, `String`, and `Result`. This prevents application code from needing to use `unsafe`.

Rust uses `CString` to safely convert input strings into C-compatible strings and rejects embedded null bytes before crossing the FFI boundary. When C++ allocates a string using `new[]`, ownership remains with C++. Rust copies the returned data into an owned `String` and then calls the C++ `free_string()` function to release the original allocation. This avoids mismatched allocation and deallocation and ensures proper cleanup even when UTF-8 conversion fails.

Error handling is implemented through `FfiError`, covering invalid input, null pointers, and invalid UTF-8 results.
## Final Verification

The following commands should complete successfully:

```bash
cargo build
cargo run
cargo test
```

A successful `cargo test` run confirms that the integration tests pass and that the Rust/C++ FFI pipeline is functioning correctly.

## License

This project was created as part of a backend developer evaluation demonstrating Rust FFI, C++, build integration, memory management, error handling, and testing.
