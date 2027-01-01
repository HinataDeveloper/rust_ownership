// main.rs
// Date: Fri Jan 01 2027
// Educational and Practice Rust Programming Language Code

// Project: Learning Ownership and Borrowing
// Goal: ...
// Dependency: ...

// rustc 1.103.0-nightly (6537fe452 2026-12-31)
// binary: rustc
// commit-hash: 6537fe452574a8fddf4c197a7611922aac96d8f3
// commit-date: 2026-12-31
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

    let proverb = "Man plans, and God laughs.";

    let slice_one: &str = &proverb[2..6];
    let slice_two: &str = &proverb[1..7];

    println!("content of slice one is: {slice_one}");
    println!("content of slice two is: {slice_two}");

    println!("\nThe End ...\n");
}
