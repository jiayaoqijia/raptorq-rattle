// Copyright 2026 The raptorq-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote from the Rust crate, works out each case with
// this library, and compares. The first lines of tests/oracle/src/main.rs say how to read a case.

use raptorq::{partition, Decoder, Encoder, ObjectTransmissionInformation, PayloadId};

struct Gen {
    state: u64,
}

impl Gen {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.state >> 33
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn data(seed: u64, len: usize) -> Vec<u8> {
    let mut g = Gen { state: seed };
    let mut out = Vec::new();
    let mut i = 0;
    while i < len {
        out.push(g.next() as u8);
        i += 1;
    }
    out
}

fn unhex(token: &[u8]) -> Vec<u8> {
    let value = |c: u8| if c <= b'9' { c - b'0' } else { c - b'a' + 10 };
    let mut bytes = Vec::new();
    let mut i = 1;
    while i + 1 < token.len() {
        bytes.push(value(token[i]) * 16 + value(token[i + 1]));
        i += 2;
    }
    bytes
}

fn number(token: &[u8]) -> u64 {
    let mut n: u64 = 0;
    for &b in token {
        n = n * 10 + (b - b'0') as u64;
    }
    n
}

fn words(line: &[u8]) -> Vec<&[u8]> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i <= line.len() {
        if i == line.len() || line[i] == b' ' {
            if i > start {
                out.push(&line[start..i]);
            }
            start = i + 1;
        }
        i += 1;
    }
    out
}

fn main() {
    let file = match std::env::args().nth(1) {
        Some(f) => f,
        None => {
            println!("usage: vector_test tests/vectors/cases.txt");
            std::process::exit(2);
        }
    };
    let text = match std::fs::read(&file) {
        Ok(t) => t,
        Err(_) => {
            println!("cannot read {}", file);
            std::process::exit(2);
        }
    };
    let mut lines: Vec<&[u8]> = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i < text.len() {
        if text[i] == b'\n' {
            lines.push(&text[start..i]);
            start = i + 1;
        }
        i += 1;
    }
    // Cases by kind, and those that disagree
    let kinds: [u8; 7] = [b'P', b'I', b'D', b'O', b'N', b'E', b'W'];
    let mut counts = [0usize; 8];
    let mut wrong = [0usize; 8];
    let mut packets_compared = 0usize;
    let mut decoded = 0usize;
    let mut failed = 0usize;
    let mut n = 0;
    while n < lines.len() {
        let w = words(lines[n]);
        n += 1;
        let kind = w[0][0];
        let mut slot = 7;
        let mut k = 0;
        while k < 7 {
            if kinds[k] == kind {
                slot = k;
            }
            k += 1;
        }
        let good = match kind {
            b'P' => {
                let got = partition(number(w[1]) as u32, number(w[2]) as u32);
                got == (number(w[3]) as u32, number(w[4]) as u32, number(w[5]) as u32, number(w[6]) as u32)
            }
            b'I' => {
                let id = PayloadId::new(number(w[1]) as u8, number(w[2]) as u32);
                id.serialize().to_vec() == unhex(w[3])
            }
            b'D' => {
                let b = unhex(w[1]);
                let id = PayloadId::deserialize(&[b[0], b[1], b[2], b[3]]);
                id.source_block_number() as u64 == number(w[2]) && id.encoding_symbol_id() as u64 == number(w[3])
            }
            b'O' => {
                let o = ObjectTransmissionInformation::with_defaults(number(w[1]), number(w[2]) as u16);
                o.serialize().to_vec() == unhex(w[3])
            }
            b'N' => {
                let b = unhex(w[1]);
                let mut a = [0u8; 12];
                let mut x = 0;
                while x < 12 {
                    a[x] = b[x];
                    x += 1;
                }
                let o = ObjectTransmissionInformation::deserialize(&a);
                o.transfer_length() == number(w[2])
                    && o.symbol_size() as u64 == number(w[3])
                    && o.source_blocks() as u64 == number(w[4])
                    && o.sub_blocks() as u64 == number(w[5])
                    && o.symbol_alignment() as u64 == number(w[6])
                    && o.serialize()[0..5] == a[0..5]
            }
            b'E' | b'W' => {
                let seed = number(w[1]);
                let len = number(w[2]) as usize;
                let d = data(seed, len);
                let (encoder, config) = if kind == b'E' {
                    let config = ObjectTransmissionInformation::new(len as u64, number(w[3]) as u16, number(w[4]) as u8,
                        number(w[5]) as u16, number(w[6]) as u8);
                    (Encoder::new(&d, config), config)
                } else {
                    let e = Encoder::with_defaults(&d, number(w[3]) as u16);
                    let c = e.get_config();
                    (e, c)
                };
                let repair = number(if kind == b'E' { w[7] } else { w[4] }) as u32;
                let count = number(if kind == b'E' { w[8] } else { w[5] }) as usize;
                let packets = encoder.get_encoded_packets(repair);
                let mut same = packets.len() == count;
                let mut p = 0;
                while p < count {
                    let want = unhex(lines[n + p]);
                    if p < packets.len() {
                        packets_compared += 1;
                        if packets[p].serialize() != want {
                            same = false;
                        }
                    }
                    p += 1;
                }
                n += count;
                // The decoding cases that follow an encoding
                while kind == b'E' && n < lines.len() && lines[n][0] == b'X' {
                    let x = words(lines[n]);
                    n += 1;
                    counts[7] += 1;
                    let loss = number(x[8]);
                    let want = number(x[9]) as usize;
                    let mut lose = Gen { state: seed * 7 + (if loss == 0 { 0 } else if loss == 10 { 1 } else { 2 }) };
                    let mut decoder = Decoder::new(config);
                    let mut fed = 0;
                    let mut done = 0;
                    let mut q = 0;
                    while q < packets.len() {
                        if lose.below(100) < loss {
                            q += 1;
                            continue;
                        }
                        fed += 1;
                        let packet = packets[q].clone();
                        if let Some(back) = decoder.decode(packet) {
                            if back != d {
                                done = usize::MAX;
                            } else {
                                done = fed;
                            }
                            break;
                        }
                        q += 1;
                    }
                    if want == 0 {
                        failed += 1;
                    } else {
                        decoded += 1;
                    }
                    if done != want {
                        wrong[7] += 1;
                        println!("decoding differs: {} gives {}", core::str::from_utf8(lines[n - 1]).unwrap(), done);
                    }
                }
                same
            }
            _ => true,
        };
        counts[slot] += 1;
        if !good {
            wrong[slot] += 1;
            println!("differs: {}", core::str::from_utf8(lines[n - 1]).unwrap_or("?"));
        }
    }
    let names = ["partition", "PayloadId serialize", "PayloadId deserialize", "with_defaults", "OTI deserialize",
        "Encoder::new", "Encoder::with_defaults", "decoding"];
    let mut all_wrong = 0;
    let mut s = 0;
    while s < 8 {
        println!("{:<24} {:>5} cases, {} differ", names[s], counts[s], wrong[s]);
        all_wrong += wrong[s];
        s += 1;
    }
    println!("{} packets compared byte for byte; the crate decoded {} times and failed {} times", packets_compared,
        decoded, failed);
    let mut repeats = 0;
    let mut row = 0;
    while row < 477 {
        if !raptorq::testing::lt_rows_distinct(row) {
            repeats += 1;
            println!("an LT row repeats an index at row {} of the table", row);
        }
        row += 1;
    }
    println!("LT rows of all 477 K': {} repeat an index", repeats);
    let mut singular = 0;
    let mut checked = 0;
    let mut row = 0;
    while row < 477 && raptorq::testing::k_prime(row) <= 1500 {
        checked += 1;
        if !raptorq::testing::encoder_full_rank(row) {
            singular += 1;
            println!("the encoder's system is singular at row {}", row);
        }
        row += 1;
    }
    println!("encoder's system of the {} K' up to 1500: {} singular", checked, singular);
    all_wrong += singular;
    all_wrong += repeats;
    if all_wrong > 0 {
        std::process::exit(1);
    }
    println!("all agree");
}
