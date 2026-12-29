// main.rs
// Date: Tue Dec 29 2026
// Educational and Practice Rust Programming Language Code

// Project: Learning Ownership and Borrowing
// Goal: ...
// Dependency: ...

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

    let mut message = String::from("Do your best to achieve your dreams.");
    change_message(&mut message);

    println!("content of message is: {}", message);

    println!("\nThe End ...\n");
}

fn change_message(data: &mut String) {
    (*data).push_str(" I whish you best.");

    // Above line rewritten like below
    // it use auto dereference
    // data.push_str(" I whish you best.");
}
