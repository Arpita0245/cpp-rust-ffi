use cpp_rust_ffi::{
    count_vowels,
    reverse_string,
    string_length,
    to_uppercase,
};

fn main() {
    let input = "Hello Rust and C++";

    println!("Input: {}", input);

    match string_length(input) {
        Ok(length) => println!("String length: {}", length),
        Err(error) => println!("Error: {}", error),
    }

    match count_vowels(input) {
        Ok(count) => println!("Number of vowels: {}", count),
        Err(error) => println!("Error: {}", error),
    }

    match reverse_string(input) {
        Ok(result) => println!("Reversed string: {}", result),
        Err(error) => println!("Error: {}", error),
    }

    match to_uppercase(input) {
        Ok(result) => println!("Uppercase string: {}", result),
        Err(error) => println!("Error: {}", error),
    }
}