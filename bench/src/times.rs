// Copyright 2026 The modexp-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times modular exponentiation. This file also compiles against the Rust crate `aurora-engine-modexp`, with which it
// compares: see README.md.

use crate::modexp;
use std::hint::black_box;
use std::time::Instant;

fn random(len: usize, seed: u64) -> Vec<u8> {
    let mut data: Vec<u8> = Vec::new();
    let mut state: u64 = seed;
    for _ in 0..len {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        data.push((state >> 56) as u8);
    }
    data
}

const RUNS: usize = 9;

fn one(name: &str, exponent: &[u8], len: usize, last: u8, rounds: usize) {
    let base = random(len, 1);
    let mut modulus = random(len, 2);
    if len > 0 {
        modulus[0] |= 128;
        modulus[len - 1] = last;
    }
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            black_box(modexp(black_box(&base), black_box(exponent), black_box(&modulus)));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    let hundredths = best / 10 / rounds as u64;
    println!("{:<30} {:>5} bytes {:>8}.{:02} us", name, len, hundredths / 100, hundredths % 100);
}

pub fn all() {
    one("65537, odd modulus", &[1, 0, 1], 32, 1, 2000);
    one("65537, odd modulus", &[1, 0, 1], 128, 1, 500);
    one("65537, odd modulus", &[1, 0, 1], 256, 1, 200);
    one("65537, odd modulus", &[1, 0, 1], 512, 1, 50);
    one("65537, even modulus", &[1, 0, 1], 32, 2, 1000);
    one("65537, even modulus", &[1, 0, 1], 256, 2, 50);
    one("as long, odd modulus", &random(32, 3), 32, 1, 200);
    one("as long, odd modulus", &random(128, 3), 128, 1, 10);
    one("as long, odd modulus", &random(256, 3), 256, 1, 2);
    one("as long, even modulus", &random(32, 3), 32, 2, 100);
    one("as long, even modulus", &random(256, 3), 256, 2, 1);
}
