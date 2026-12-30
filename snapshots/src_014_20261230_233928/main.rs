// main.rs
// Date: Wed Dec 30 2026
// Educational and Practice Rust Programming Language Code

// Project: Learning Ownership and Borrowing
// Goal: ...
// Dependency: ...

// rustc 1.103.0-nightly (86e1353db 2026-12-29)
// binary: rustc
// commit-hash: 86e1353db4c8212dfaf83a171a1202b20ee1cbe6
// commit-date: 2026-12-29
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

// use rust_ownership::Words;

use rust_ownership::Words;

fn main() {
    println!("\n");

    let my_words = Words::new(
        "        You can tell how can survive hell,
        by how terrifyingly calm the stay in chaos. (2026)",
    );

    println!("The Phrase is:");
    println!("{}\n", my_words.phrase());

    println!("length is: {}", my_words.length());
    println!("byte count is: {}", my_words.byte_count());
    println!("line count is: {}", my_words.line_count());
    println!("word count is: {}", my_words.word_count());
    println!("space count is: {}", my_words.space_count());
    println!("numeric count is: {}", my_words.numeric_count());
    println!("alphabet count is: {}", my_words.alphabet_count());
    println!("punctuation count is: {}", my_words.punctuation_count());

    println!("\nThe End ...\n");
}
