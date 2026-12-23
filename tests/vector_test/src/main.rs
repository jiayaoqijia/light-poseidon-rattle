// Copyright 2026 The light-poseidon-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and does each case again with this library.
// The first lines of tests/oracle/src/main.rs say what a line holds.

use light_poseidon::{Fr, Poseidon, PoseidonError};

fn value(digit: u8) -> u8 {
    if digit <= b'9' { digit - b'0' } else { digit - b'a' + 10 }
}

fn unhex(text: &str) -> Vec<u8> {
    let digits = text.as_bytes();
    let mut bytes = Vec::new();
    if text == "-" {
        return bytes;
    }
    let mut i = 0;
    while i < digits.len() {
        bytes.push(value(digits[i]) << 4 | value(digits[i + 1]));
        i += 2;
    }
    bytes
}

fn hex(bytes: &[u8]) -> String {
    let mut text = String::new();
    for byte in bytes {
        text.push(char::from(b"0123456789abcdef"[(*byte >> 4) as usize]));
        text.push(char::from(b"0123456789abcdef"[(*byte & 15) as usize]));
    }
    text
}

fn array(text: &str) -> [u8; 32] {
    let bytes = unhex(text);
    let mut array = [0; 32];
    array.copy_from_slice(&bytes);
    array
}

fn element(text: &str) -> Fr {
    Fr::from_be_bytes(&array(text)).unwrap()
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
        PoseidonError::VecToArray => "!Other VecToArray".to_string(),
        PoseidonError::U64Tou8 => "!Other U64Tou8".to_string(),
        PoseidonError::BytesToBigInt => "!Other BytesToBigInt".to_string(),
    }
}

fn hasher(n: usize, tag: &str) -> Result<Poseidon, PoseidonError> {
    let tag = element(tag);
    if tag.to_be_bytes() == [0u8; 32] { Poseidon::new_circom(n) } else { Poseidon::with_domain_tag_circom(n, tag) }
}

fn answer(words: &[&str]) -> String {
    if words[0] == "C" {
        return answer(&words[1..]);
    }
    let n: usize = words[1].parse().unwrap();
    if words[0] == "N" {
        return match Poseidon::new_circom(n) {
            Ok(_) => "=".to_string(),
            Err(e) => error(e),
        };
    }
    let mut h = match hasher(n, words[2]) {
        Ok(h) => h,
        Err(e) => return error(e),
    };
    let inputs = &words[3..];
    let found = match words[0] {
        "H" => {
            let xs: Vec<Fr> = inputs.iter().map(|x| element(x)).collect();
            h.hash(&xs).map(|y| y.to_be_bytes())
        }
        _ => {
            let bytes: Vec<Vec<u8>> = inputs.iter().map(|x| unhex(x)).collect();
            let xs: Vec<&[u8]> = bytes.iter().map(|x| &x[..]).collect();
            if words[0] == "L" { h.hash_bytes_le(&xs) } else { h.hash_bytes_be(&xs) }
        }
    };
    match found {
        Ok(y) => format!("={}", hex(&y)),
        Err(e) => error(e),
    }
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read_to_string(&path) {
        Ok(data) => data,
        Err(error) => {
            println!("can't read {}: {}", path, error);
            std::process::exit(2);
        }
    };
    let (mut passed, mut failed) = (0, 0);
    let (mut hashes, mut errors, mut published) = (0, 0, 0);
    for line in data.lines() {
        let words: Vec<&str> = line.split(' ').collect();
        let count = words.iter().position(|w| w.starts_with('=') || w.starts_with('!')).unwrap();
        let expected = words[count..].join(" ");
        let found = answer(&words[..count]);
        if found == expected {
            passed += 1;
        } else {
            failed += 1;
            if failed <= 20 {
                println!("{}\n  here:  {}\n  there: {}", words[..count].join(" "), found, expected);
            }
        }
        if words[0] == "C" {
            published += 1;
        } else if expected.starts_with('!') {
            errors += 1;
        } else if words[0] != "N" {
            hashes += 1;
        }
    }
    println!("{} hashes, {} errors, {} values from the crate's tests", hashes, errors, published);
    println!("{} passed, {} failed", passed, failed);
    if failed > 0 || passed == 0 {
        std::process::exit(1);
    }
}
