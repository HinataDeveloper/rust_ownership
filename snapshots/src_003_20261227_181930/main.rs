// main.rs
// Date: Sun Dec 27 2026
// Educational and Practice Rust Programming Language Code

// Project: Learning Ownership and Borrowing
// Goal: ...
// Dependency: ...

// Kernel Version: 7.3.11-300.fc45.x86_64

// rustc 1.103.0-nightly (087137af9 2026-12-26)
// binary: rustc
// commit-hash: 087137af9877bea8fb2762d1d50d3930e220acb5
// commit-date: 2026-12-26
// host: x86_64-unknown-linux-gnu
// release: 1.103.0-nightly
// LLVM version: 23.1.8

// cargo 1.103.0-nightly (02e765c49 2026-12-25)
// release: 1.103.0-nightly
// commit-hash: 02e765c49a633093da82bc47b357e958fe0e7137
// commit-date: 2026-12-25
// host: x86_64-unknown-linux-gnu
// libgit2: 1.9.6 (sys:0.21.0 vendored)
// libcurl: 8.21.0-DEV (sys:0.4.90+curl-8.21.0 vendored ssl:OpenSSL/3.6.3)
// ssl: OpenSSL 3.6.3 9 Jun 2026
// os: Fedora 45.0.0 [64-bit]

fn main() {
    println!("\n");

    let message_one = String::from("Rust is a fantastic language");
    let message_two = String::from("C++ is a fantastic language too");

    //----------------------------

    println!("content of message one is: {message_one}");
    println!("content of message two is: {message_two}");

    //----------------------------

    let result_one = concatenate(message_one, message_two);

    //----------------------------

    println!("result of concatenate is: {result_one}");

    //----------------------------


    // both following line encounter with compile time error.
    // because message_one and message_two variables was moved
    // into the concatenate() function.
    println!("content of message one is: {message_one}");
    println!("content of message two is: {message_two}");

    println!("\nThe End ...\n");
}

// concatenate two string as input arguments
fn concatenate(str_one: String, str_two: String) -> String {
    str_one + ". " + &str_two + "."
}
