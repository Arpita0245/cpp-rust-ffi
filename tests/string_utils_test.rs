use cpp_rust_ffi::{
count_vowels,
reverse_string,
string_length,
to_uppercase,
};

#[test]
fn test_string_length() {
assert_eq!(string_length("Hello").unwrap(), 5);
assert_eq!(string_length("").unwrap(), 0);
assert_eq!(string_length("A").unwrap(), 1);
}

#[test]
fn test_count_vowels() {
assert_eq!(count_vowels("Hello").unwrap(), 2);
assert_eq!(count_vowels("AEIOU").unwrap(), 5);
assert_eq!(count_vowels("xyz").unwrap(), 0);
assert_eq!(count_vowels("").unwrap(), 0);
}

#[test]
fn test_reverse_string() {
assert_eq!(reverse_string("Hello").unwrap(), "olleH");
assert_eq!(reverse_string("").unwrap(), "");
assert_eq!(reverse_string("A").unwrap(), "A");
assert_eq!(reverse_string("Rust 123!").unwrap(), "!321 tsuR");
}

#[test]
fn test_to_uppercase() {
assert_eq!(to_uppercase("hello").unwrap(), "HELLO");
assert_eq!(to_uppercase("Rust 123!").unwrap(), "RUST 123!");
assert_eq!(to_uppercase("").unwrap(), "");
assert_eq!(to_uppercase("Already Upper").unwrap(), "ALREADY UPPER");
}

#[test]
fn test_special_characters() {
assert_eq!(
reverse_string("Hello, World!").unwrap(),
"!dlroW ,olleH"
);


assert_eq!(
    to_uppercase("hello, world!").unwrap(),
    "HELLO, WORLD!"
);


}

#[test]
fn test_unicode_input() {
let input = "café";


// UTF-8 input can safely cross the Rust/C++ FFI boundary.
assert!(string_length(input).is_ok());
assert!(count_vowels(input).is_ok());

// The C++ implementation operates on char/byte sequences,
// so Unicode-aware reversal may not produce valid UTF-8.
assert!(reverse_string(input).is_err());

// ASCII characters in the UTF-8 string can still be processed.
assert!(to_uppercase(input).is_ok());


}

#[test]
fn test_invalid_input_with_null_byte() {
let input = "Hello\0World";


assert!(string_length(input).is_err());
assert!(count_vowels(input).is_err());
assert!(reverse_string(input).is_err());
assert!(to_uppercase(input).is_err());


}

#[test]
fn test_large_input() {
let input = "Rust ".repeat(1000);


assert_eq!(string_length(&input).unwrap(), 5000);
assert_eq!(count_vowels(&input).unwrap(), 1000);

let reversed = reverse_string(&input).unwrap();
assert_eq!(reversed.len(), input.len());

let uppercase = to_uppercase(&input).unwrap();
assert_eq!(uppercase, "RUST ".repeat(1000));


}

#[test]
fn test_combined_functionality() {
let input = "Hello Rust";


let length = string_length(input).unwrap();
let vowels = count_vowels(input).unwrap();
let reversed = reverse_string(input).unwrap();
let uppercase = to_uppercase(input).unwrap();

assert_eq!(length, 10);
assert_eq!(vowels, 3);
assert_eq!(reversed, "tsuR olleH");
assert_eq!(uppercase, "HELLO RUST");

}
