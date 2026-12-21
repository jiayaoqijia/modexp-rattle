// Copyright 2026 The modexp-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `aurora-engine-modexp` 1.3.0.
//!
//! A case is a line `KIND WORD … = WORD …`. Before the `=` are the arguments, and after it is what comes out. A word is a
//! list of bytes in hexadecimal digits, and `-` is an empty one. A flag is `00` or `01`. The kinds are:
//!
//! - `m`: `modexp` of a base, an exponent and a modulus
//!
//! The crate leaves out the zeros in front of a result, and for a modulus of 0 it gives no bytes. This library gives as
//! many bytes as the modulus has, as Ethereum's contract does, so the oracle puts the zeros in front. It also asks the
//! crate `num-bigint` for each answer that isn't too slow there, and stops if the two differ.

use num_bigint::BigUint;
use std::io::Write;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: usize) -> usize {
        (self.next() % end as u64) as usize
    }

    fn bytes(&mut self, len: usize) -> Vec<u8> {
        (0..len).map(|_| self.next() as u8).collect()
    }
}

impl Random {
    /// A number in bytes, and often one with zeros in front or behind, with ones, or a power of two
    fn number(&mut self, len: usize) -> Vec<u8> {
        let mut bytes = self.bytes(len);
        if len == 0 {
            return bytes;
        }
        match self.below(10) {
            0 => bytes.fill(255),
            1 => {
                bytes.fill(0);
                bytes[self.below(len)] = 1 << self.below(8);
            }
            2 => bytes[..self.below(len + 1)].fill(0),
            3 => bytes[self.below(len + 1)..].fill(0),
            4 => {
                let (a, b) = (self.below(len + 1), self.below(len + 1));
                bytes[a.min(b)..a.max(b)].fill(255);
            }
            5 => {
                let (a, b) = (self.below(len + 1), self.below(len + 1));
                bytes[a.min(b)..a.max(b)].fill(0);
            }
            _ => {}
        }
        bytes
    }
}

struct Cases {
    file: std::io::BufWriter<std::fs::File>,
    count: usize,
}

fn word(bytes: &[u8]) -> String {
    if bytes.is_empty() { "-".to_string() } else { bytes.iter().map(|b| format!("{b:02x}")).collect() }
}

impl Cases {
    fn write(&mut self, kind: char, arguments: &[&[u8]], results: &[Vec<u8>]) {
        let left: Vec<String> = arguments.iter().map(|it| word(it)).collect();
        let right: Vec<String> = results.iter().map(|it| word(it)).collect();
        writeln!(self.file, "{kind} {} = {}", left.join(" "), right.join(" ")).unwrap();
        self.count += 1;
    }
}

impl Cases {
    fn ask(&mut self, base: &[u8], exponent: &[u8], modulus: &[u8]) {
        let short = aurora_engine_modexp::modexp(base, exponent, modulus);
        let digits: Vec<u8> = short.into_iter().skip_while(|&b| b == 0).collect();
        let mut result = vec![0; modulus.len() - digits.len()];
        result.extend_from_slice(&digits);
        let m = BigUint::from_bytes_be(modulus);
        if m != BigUint::ZERO && exponent.len() <= 128 {
            let power = BigUint::from_bytes_be(base).modpow(&BigUint::from_bytes_be(exponent), &m);
            assert!(power == BigUint::from_bytes_be(&result), "{base:?} {exponent:?} {modulus:?}");
        }
        self.write('m', &[base, exponent, modulus], &[result]);
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("name the file to write");
    let file = std::io::BufWriter::new(std::fs::File::create(&path).unwrap());
    let mut cases = Cases { file, count: 0 };
    let mut random = Random { state: 20261221 };
    // All small numbers, and the ones of no bytes
    let small: [&[u8]; 9] = [&[], &[0], &[1], &[2], &[3], &[255], &[0, 0], &[0, 1], &[1, 0]];
    for base in small {
        for exponent in small {
            for modulus in small {
                cases.ask(base, exponent, modulus);
            }
        }
    }
    for base in 0..24 {
        for exponent in 0..12 {
            for modulus in 0..24 {
                cases.ask(&[base], &[exponent], &[modulus]);
            }
        }
    }
    // Every length of the modulus up to 80 bytes
    for len in 0..81 {
        for _ in 0..24 {
            let (b, e) = (random.below(100), random.below(20));
            let (base, exponent, modulus) = (random.number(b), random.number(e), random.number(len));
            cases.ask(&base, &exponent, &modulus);
        }
    }
    // A base that is the modulus, or next to it
    for len in 1..81 {
        let modulus = random.number(len);
        let m = BigUint::from_bytes_be(&modulus);
        let e = random.below(12);
        let exponent = random.number(e);
        for base in [m.clone(), &m + 1u32, &m * 2u32 + 1u32, if m > BigUint::ZERO { &m - 1u32 } else { m.clone() }] {
            cases.ask(&base.to_bytes_be(), &exponent, &modulus);
        }
    }
    // Longer ones, with odd moduli and with moduli that end in zeros
    for len in [96, 128, 129, 192, 255, 256, 384, 512, 1000, 1024] {
        for i in 0..12 {
            let base = random.number(len);
            let exponent = if i < 6 { vec![1, 0, 1] } else { random.number(if len < 200 { len } else { 20 }) };
            let mut modulus = random.number(len);
            if i % 3 == 0 {
                modulus[len - 1] |= 1;
            } else if i % 3 == 1 {
                modulus[len - 1 - i..].fill(0);
            }
            cases.ask(&base, &exponent, &modulus);
        }
    }
    // Every bit of a long exponent
    for bit in 0..256 {
        let mut exponent = [0; 32];
        exponent[bit / 8] = 128 >> (bit % 8);
        let modulus = random.number(32);
        cases.ask(&random.bytes(32), &exponent, &modulus);
    }
    println!("{} cases in {}", cases.count, path);
}
