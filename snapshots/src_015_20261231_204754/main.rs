// main.rs
// Date: Thu Dec 31 2026
// Educational and Practice Rust Programming Language Code

// Project: Learning Ownership and Borrowing
// Goal: ...
// Dependency: ...

// rustc 1.103.0-nightly (528ecff3e 2026-12-30)
// binary: rustc
// commit-hash: 528ecff3ed43d8d150d368469243e80157b8df86
// commit-date: 2026-12-30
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

    let message = String::from("Always be your best");
    let first_word = get_first_word(&message);

    println!("content of first_word is: {first_word}");

    println!("\nThe End ...\n");
}

#[must_use]
fn get_first_word(data: &str) -> &str {
    let char_arr = data.trim().chars();

    for (index, item) in char_arr.enumerate() {
        if item == ' ' {
            return &data[0..index];
        }
    }
    data
}
