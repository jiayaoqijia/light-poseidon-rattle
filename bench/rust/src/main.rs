// Copyright 2026 The light-poseidon-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// What bench/src/times.rs measures, with the Rust crate `light-poseidon`

use ark_bn254::Fr;
use ark_ff::PrimeField;
use light_poseidon::{Poseidon, PoseidonBytesHasher, PoseidonHasher};
use std::hint::black_box;
use std::time::Instant;

const COUNT: usize = 64;
const RUNS: usize = 51;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.state ^ self.state >> 32
    }

    // 32 bytes below the prime, the highest first
    fn bytes(&mut self) -> [u8; 32] {
        let mut bytes = [0; 32];
        for byte in bytes.iter_mut() {
            *byte = self.next() as u8;
        }
        bytes[0] &= 0x1f;
        bytes
    }
}

// The least time of all runs, for one call.
fn report<F: FnMut()>(name: &str, mut all: F) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        all();
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    let nanos = best / COUNT as u64;
    println!("{:<34} {:>4}.{:02} us", name, nanos / 1000, nanos % 1000 / 10);
}

fn main() {
    let mut random = Random { state: 20261223 };
    for n in [1usize, 2, 4, 8, 12] {
        let mut hasher = Poseidon::<Fr>::new_circom(n).unwrap();
        let mut inputs: Vec<Vec<[u8; 32]>> = Vec::new();
        for _ in 0..COUNT {
            let mut one = Vec::new();
            for _ in 0..n {
                one.push(random.bytes());
            }
            inputs.push(one);
        }
        let elements: Vec<Vec<Fr>> =
            inputs.iter().map(|xs| xs.iter().map(|x| Fr::from_be_bytes_mod_order(x)).collect()).collect();
        report(&format!("hash, {} inputs", n), || {
            for xs in elements.iter() {
                black_box(hasher.hash(black_box(xs)).unwrap());
            }
        });
        report(&format!("hash_bytes_be, {} inputs", n), || {
            for xs in inputs.iter() {
                let bytes: Vec<&[u8]> = xs.iter().map(|x| &x[..]).collect();
                black_box(hasher.hash_bytes_be(black_box(&bytes)).unwrap());
            }
        });
    }
    report("new_circom(2)", || {
        for _ in 0..COUNT {
            black_box(Poseidon::<Fr>::new_circom(black_box(2)).unwrap());
        }
    });
}
