// main.rs
// Date: Tue Dec 29 2026
// Educational and Practice Rust Programming Language Code

// Project: Learning Ownership and Borrowing
// Goal: ...
// Dependency: ...

// Kernel Version: 7.3.11-300.fc45.x86_64

// rustc 1.103.0-nightly (543beefeb 2026-12-28)
// binary: rustc
// commit-hash: 543beefebe9b92570125380e9bdbdd8b0cf55ad1
// commit-date: 2026-12-28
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

    let mut a = 100;
    let b = &mut a;
    println!("value of b is: {}", *b);

    *b = 200;
    println!("value of b is: {}", *b);

    //---------------------------------------------

    let mut msg = String::from("This is the message");
    println!("content of msg is: {msg}");

    let msg2 = &mut msg;
    (*msg2).push_str(" and this is another message");

    println!("\nThe End ...\n");
}
