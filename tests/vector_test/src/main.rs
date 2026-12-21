// Copyright 2026 The modexp-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle say how to read it.

// What this library gives for a case.
fn answer(kind: u8, words: &Vec<Vec<u8>>) -> Vec<u8> {
    let mut out = Vec::new();
    if kind == b'm' && words.len() == 3 {
        put(&mut out, &modexp::modexp(&words[0], &words[1], &words[2]));
    }
    out
}

// The bytes that a word of the file spells in hexadecimal digits. `-` is none.
fn bytes(word: &[u8]) -> Vec<u8> {
    let mut list = Vec::new();
    let mut i = 0;
    while i + 1 < word.len() {
        list.push(digit(word[i]) * 16 + digit(word[i + 1]));
        i += 2;
    }
    list
}

fn digit(c: u8) -> u8 {
    if c <= b'9' { c - b'0' } else { c - b'a' + 10 }
}

// Writes bytes as the file does.
fn put(out: &mut Vec<u8>, bytes: &[u8]) {
    if !out.is_empty() {
        out.push(b' ');
    }
    if bytes.is_empty() {
        out.push(b'-');
    }
    for &b in bytes {
        out.push(b"0123456789abcdef"[(b / 16) as usize]);
        out.push(b"0123456789abcdef"[(b % 16) as usize]);
    }
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut from = 0;
    while from < data.len() {
        let start = from;
        let kind = data[from];
        let mut words: Vec<Vec<u8>> = Vec::new();
        from += 2;
        while data[from] != b'=' {
            let first = from;
            while data[from] != b' ' {
                from += 1;
            }
            words.push(bytes(&data[first..from]));
            from += 1;
        }
        let first = from + 2;
        while data[from] != b'\n' {
            from += 1;
        }
        let out = answer(kind, &words);
        if out.as_slice() == &data[first..from] {
            passed += 1;
        } else {
            failed += 1;
            println!("wrong: the case at byte {}", start);
        }
        from += 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed == 0 {
        std::process::exit(1);
    }
}
