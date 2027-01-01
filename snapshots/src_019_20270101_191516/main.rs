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

    let proverb = String::from("A Dog is a man's best friend.");

    let slice_one = &proverb[..7];
    let slice_two = &proverb[3..];
    let slice_three = &proverb[3..7];
    let slice_four = &proverb[..];

    println!("original proverb: {proverb}\n");
    println!("slice_one: {slice_one}");
    println!("slice_two: {slice_two}");
    println!("slice_three: {slice_three}");
    println!("slice_four: {slice_four}");

    println!("\nThe End ...\n");
}
