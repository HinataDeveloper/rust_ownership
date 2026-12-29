// main.rs
// Date: Tue Dec 29 2026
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

    let message_one = String::from("Rust is excellent language for system programming.");
    let length = calc_length(&message_one);

    println!("content of message is: {message_one}");
    println!("length of the message is: {length}");

    println!("\nThe End ...\n");
}

#[must_use]
const fn calc_length(data: &str) -> usize {
    data.len()
}
