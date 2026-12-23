// Copyright 2026 The light-poseidon-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes one line for each case: what is asked, then what light-poseidon 0.5.0 answers. Words are separated by one
// space, bytes are written in hexadecimal, and "-" stands for no bytes.
//
//   N n                       new_circom(n): "=" or "!InvalidWidthCircom width 13"
//   H n tag x1 x2 ...         hash of the field elements x (32 bytes each, the highest first, below the prime)
//                             with a hasher of n inputs and that domain tag: "=" and the hash, highest byte first
//   B n tag x1 x2 ...         hash_bytes_be of the byte strings x: "=" and the 32 bytes
//   L n tag x1 x2 ...         hash_bytes_le of the byte strings x: "=" and the 32 bytes
//   C ...                     a case of the crate's own tests, with the value written there and not computed here
//
// An error is "!" and its name, with its fields in the crate's order.

use ark_bn254::Fr;
use ark_ff::{BigInteger, PrimeField};
use light_poseidon::{Poseidon, PoseidonBytesHasher, PoseidonError, PoseidonHasher};
use std::fmt::Write as _;
use std::io::Write as _;

const PRIME: [u8; 32] = [
    0x30, 0x64, 0x4e, 0x72, 0xe1, 0x31, 0xa0, 0x29, 0xb8, 0x50, 0x45, 0xb6, 0x81, 0x81, 0x58, 0x5d, 0x28, 0x33, 0xe8,
    0x48, 0x79, 0xb9, 0x70, 0x91, 0x43, 0xe1, 0xf5, 0x93, 0xf0, 0x00, 0x00, 0x01,
];

struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    fn bytes(&mut self, count: usize) -> Vec<u8> {
        (0..count).map(|_| self.next() as u8).collect()
    }

    /// A number below the prime, highest byte first: often an edge, mostly at random
    fn element(&mut self) -> [u8; 32] {
        let mut out = [0u8; 32];
        match self.below(16) {
            0 => {}
            1 => out[31] = 1,
            2 => {
                out = PRIME;
                out[31] = 0;
            }
            3 => out[31] = self.next() as u8,
            _ => loop {
                out.copy_from_slice(&self.bytes(32));
                out[0] &= 0x3f;
                if out < PRIME {
                    break;
                }
            },
        }
        out
    }

    /// 32 bytes that are not below the prime, highest byte first
    fn too_large(&mut self) -> [u8; 32] {
        match self.below(4) {
            0 => PRIME,
            1 => [0xff; 32],
            _ => loop {
                let mut out = [0u8; 32];
                out.copy_from_slice(&self.bytes(32));
                if out >= PRIME {
                    break out;
                }
            },
        }
    }
}

fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "-".to_string();
    }
    let mut text = String::new();
    for byte in bytes {
        write!(text, "{:02x}", byte).unwrap();
    }
    text
}

fn error(e: PoseidonError) -> String {
    match e {
        PoseidonError::InvalidNumberOfInputs { inputs, max_limit, width } => {
            format!("!InvalidNumberOfInputs {} {} {}", inputs, max_limit, width)
        }
        PoseidonError::EmptyInput => "!EmptyInput".to_string(),
        PoseidonError::InvalidInputLength { len, modulus_bytes_len } => {
            format!("!InvalidInputLength {} {}", len, modulus_bytes_len)
        }
        PoseidonError::InputLargerThanModulus => "!InputLargerThanModulus".to_string(),
        PoseidonError::InvalidWidthCircom { width, max_limit } => format!("!InvalidWidthCircom {} {}", width, max_limit),
        other => format!("!Other {:?}", other),
    }
}

fn hasher(n: usize, tag: &[u8; 32]) -> Result<Poseidon<Fr>, PoseidonError> {
    if tag == &[0u8; 32] {
        Poseidon::<Fr>::new_circom(n)
    } else {
        Poseidon::<Fr>::with_domain_tag_circom(n, Fr::from_be_bytes_mod_order(tag))
    }
}

fn hashed(n: usize, tag: &[u8; 32], inputs: &[[u8; 32]]) -> String {
    let mut h = match hasher(n, tag) {
        Ok(h) => h,
        Err(e) => return error(e),
    };
    let xs: Vec<Fr> = inputs.iter().map(|x| Fr::from_be_bytes_mod_order(x)).collect();
    match h.hash(&xs) {
        Ok(y) => format!("={}", hex(&y.into_bigint().to_bytes_be())),
        Err(e) => error(e),
    }
}

fn bytes_hashed(n: usize, tag: &[u8; 32], inputs: &[Vec<u8>], le: bool) -> String {
    let mut h = match hasher(n, tag) {
        Ok(h) => h,
        Err(e) => return error(e),
    };
    let xs: Vec<&[u8]> = inputs.iter().map(|x| &x[..]).collect();
    let out = if le { h.hash_bytes_le(&xs) } else { h.hash_bytes_be(&xs) };
    match out {
        Ok(y) => format!("={}", hex(&y)),
        Err(e) => error(e),
    }
}

fn words<T: AsRef<[u8]>>(xs: &[T]) -> String {
    xs.iter().map(|x| hex(x.as_ref())).collect::<Vec<_>>().join(" ")
}

fn main() {
    let path = std::env::args().nth(1).expect("name the file to write");
    if let Some(folder) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(folder).unwrap();
    }
    let mut out = String::new();
    let mut random = Random(0x6c69676874);

    // The widths, also those that it refuses
    let mut counts: Vec<usize> = (0..=40).collect();
    counts.extend([64, 1000, usize::MAX - 1, usize::MAX]);
    for n in counts {
        let found = match Poseidon::<Fr>::new_circom(n) {
            Ok(_) => "=".to_string(),
            Err(e) => error(e),
        };
        writeln!(out, "N {} {}", n, found).unwrap();
    }

    let zero = [0u8; 32];
    for n in 1..=12usize {
        // Field elements, with the domain tag 0 or another, and sometimes the wrong number of them
        for case in 0..2500 {
            let tag = if case % 5 == 4 { random.element() } else { zero };
            let count = if case % 50 == 49 { random.below(15) as usize } else { n };
            let inputs: Vec<[u8; 32]> = (0..count).map(|_| random.element()).collect();
            let found = hashed(n, &tag, &inputs);
            if inputs.is_empty() {
                writeln!(out, "H {} {} {}", n, hex(&tag), found).unwrap();
            } else {
                writeln!(out, "H {} {} {} {}", n, hex(&tag), words(&inputs), found).unwrap();
            }
        }
        // Byte strings, the highest byte first or the lowest, with the errors in different places
        for case in 0..3000 {
            let le = case % 2 == 1;
            let tag = if case % 7 == 6 { random.element() } else { zero };
            let count = if case % 40 >= 38 { random.below(15) as usize } else { n };
            let mut inputs: Vec<Vec<u8>> = (0..count)
                .map(|_| {
                    let mut x = random.element();
                    if le {
                        x.reverse();
                    }
                    x.to_vec()
                })
                .collect();
            if count > 0 && case % 8 >= 5 {
                let at = random.below(count as u64) as usize;
                inputs[at] = match random.below(4) {
                    0 => Vec::new(),
                    1 => {
                        let len = 1 + random.below(64) as usize;
                        random.bytes(len)
                    }
                    _ => {
                        let mut x = random.too_large();
                        if le {
                            x.reverse();
                        }
                        x.to_vec()
                    }
                };
                if random.below(3) == 0 {
                    let other = random.below(count as u64) as usize;
                    inputs[other] = if random.below(2) == 0 { Vec::new() } else { random.bytes(31) };
                }
            }
            let kind = if le { "L" } else { "B" };
            let found = bytes_hashed(n, &tag, &inputs, le);
            if inputs.is_empty() {
                writeln!(out, "{} {} {} {}", kind, n, hex(&tag), found).unwrap();
            } else {
                writeln!(out, "{} {} {} {} {}", kind, n, hex(&tag), words(&inputs), found).unwrap();
            }
        }
    }

    // The values in the crate's tests, tests/bn254_fq_x5.rs
    let small = |b: u8| {
        let mut x = [0u8; 32];
        x[31] = b;
        x
    };
    let flip = |mut x: Vec<u8>| {
        x.reverse();
        x
    };
    let published: Vec<(String, Vec<u8>)> = vec![
        (format!("H 2 {} {}", hex(&zero), words(&[small(1), small(1)])),
         vec![0, 122, 243, 70, 226, 211, 4, 39, 158, 121, 224, 169, 243, 2, 63, 119, 18, 148, 167, 138, 203, 112, 231,
              63, 144, 175, 226, 124, 173, 64, 30, 129]),
        (format!("H 2 {} {}", hex(&zero), words(&[[1u8; 32], [2u8; 32]])),
         vec![13, 84, 225, 147, 143, 138, 140, 28, 125, 235, 94, 3, 85, 242, 99, 25, 32, 123, 132, 254, 156, 162, 206,
              27, 38, 231, 53, 200, 41, 130, 25, 144]),
        (format!("B 2 {} {}", hex(&zero), words(&[[1u8; 32], [2u8; 32]])),
         vec![13, 84, 225, 147, 143, 138, 140, 28, 125, 235, 94, 3, 85, 242, 99, 25, 32, 123, 132, 254, 156, 162, 206,
              27, 38, 231, 53, 200, 41, 130, 25, 144]),
        (format!("L 2 {} {}", hex(&zero), words(&[[1u8; 32], [2u8; 32]])),
         vec![144, 25, 130, 41, 200, 53, 231, 38, 27, 206, 162, 156, 254, 132, 123, 32, 25, 99, 242, 85, 3, 94, 235,
              125, 28, 140, 138, 143, 147, 225, 84, 13]),
        (format!("H 2 {} {}", hex(&zero), words(&[small(1), small(2)])),
         flip(vec![154, 24, 23, 68, 122, 96, 25, 158, 81, 69, 50, 116, 242, 23, 54, 42, 207, 233, 98, 150, 107, 76,
                   246, 61, 65, 144, 214, 231, 245, 192, 92, 17])),
        (format!("H 2 {} 069c6381ac0b968e881c913c17d836067fd15f2cc79f902c8070b36d286617dd {}", hex(&zero),
                 hex(&Fr::from_be_bytes_mod_order(&[
                     0xc3, 0x3b, 0x60, 0x04, 0x2f, 0x76, 0xc7, 0xfb, 0xd0, 0x5d, 0xb7, 0x76, 0x23, 0xcb, 0x17, 0xb8,
                     0x1d, 0x49, 0x41, 0x4b, 0x82, 0xe5, 0x6a, 0x2e, 0xc0, 0x18, 0xf7, 0xa5, 0x5c, 0x3f, 0x30, 0x0b,
                 ]).into_bigint().to_bytes_be())),
         flip(vec![75, 85, 249, 42, 66, 238, 230, 151, 158, 90, 250, 51, 131, 212, 131, 18, 151, 235, 96, 103, 135,
                   243, 186, 61, 173, 135, 52, 77, 132, 173, 19, 10])),
    ];
    for (asked, value) in published {
        writeln!(out, "C {} ={}", asked, hex(&value)).unwrap();
    }

    std::fs::File::create(&path).unwrap().write_all(out.as_bytes()).unwrap();
    println!("wrote {} cases to {}", out.lines().count(), path);
}
