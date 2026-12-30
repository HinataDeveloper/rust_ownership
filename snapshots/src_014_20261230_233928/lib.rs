// lib.rs
// Date: Wed Dec 30 2026
// Educational and Practice Rust Programming Language Code

// Dependency: ...

// Kernel Version: 7.3.11-300.fc45.x86_64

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

#[derive(Debug, Default)]
pub struct Words {
    phrase: String,
    length: usize,
    byte_count: usize,
    line_count: usize,
    word_count: usize,
    alphabet_count: usize,
    numeric_count: usize,
    punctuation_count: usize,
    space_count: usize,
}

impl Words {
    #[must_use]
    pub fn new(phrase: impl Into<String>) -> Self {
        let mut words = Self {
            phrase: phrase.into(),
            ..Self::default()
        };

        words.calc_engin();
        words
    }

    #[inline]
    #[must_use]
    pub fn phrase(&self) -> &str {
        &self.phrase
    }

    #[inline]
    #[must_use]
    pub const fn length(&self) -> usize {
        self.length
    }

    #[inline]
    #[must_use]
    pub const fn byte_count(&self) -> usize {
        self.byte_count
    }

    #[inline]
    #[must_use]
    pub const fn line_count(&self) -> usize {
        self.line_count
    }

    #[inline]
    #[must_use]
    pub const fn word_count(&self) -> usize {
        self.word_count
    }

    #[inline]
    #[must_use]
    pub const fn alphabet_count(&self) -> usize {
        self.alphabet_count
    }

    #[inline]
    #[must_use]
    pub const fn numeric_count(&self) -> usize {
        self.numeric_count
    }

    #[inline]
    #[must_use]
    pub const fn punctuation_count(&self) -> usize {
        self.punctuation_count
    }

    #[inline]
    #[must_use]
    pub const fn space_count(&self) -> usize {
        self.space_count
    }

    #[must_use]
    pub fn word_at_index(phrase: impl Into<String>, word_no: usize) -> String {
        let result = phrase.into();
        let split: Vec<&str> = result.split_whitespace().collect();
        if word_no > (split.len() - 1) {
            String::from("Invalid word number. Out of index ...")
        } else {
            split[word_no].to_owned()
        }
    }

    fn calc_engin(&mut self) {
        self.length = self.phrase.len();
        self.byte_count = self.phrase.as_bytes().iter().count();
        self.line_count = self.phrase.lines().count();
        self.word_count = self.phrase.split_whitespace().count();

        self.alphabet_count = 0;
        self.numeric_count = 0;
        self.space_count = 0;
        self.punctuation_count = 0;

        for item in self.phrase.chars() {
            if item.is_alphabetic() {
                self.alphabet_count += 1;
            } else if item.is_numeric() {
                self.numeric_count += 1;
            } else if item.is_whitespace() {
                self.space_count += 1;
            } else if item.is_ascii_punctuation() {
                self.punctuation_count += 1;
            }
        }
    }
}
