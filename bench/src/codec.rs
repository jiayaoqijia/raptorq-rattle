// Copyright 2026 The raptorq-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The cases of the benchmark. Each is timed RUNS times, and the best run counts.

use raptorq::{Decoder, Encoder, EncodingPacket, ObjectTransmissionInformation};
use std::hint::black_box;
use std::time::Instant;

const RUNS: usize = 7;

fn time<F: FnMut()>(name: &str, mut f: F) {
    let mut best = u64::MAX;
    let mut r = 0;
    while r < RUNS {
        let start = Instant::now();
        f();
        let took = start.elapsed().as_nanos() as u64;
        if took < best {
            best = took;
        }
        r += 1;
    }
    println!("{:<44} {:>10} us", name, best / 1000);
}

fn data(len: usize) -> Vec<u8> {
    let mut out = Vec::new();
    let mut s: u64 = 20261223;
    let mut i = 0;
    while i < len {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        out.push((s >> 56) as u8);
        i += 1;
    }
    out
}

fn decode(config: ObjectTransmissionInformation, packets: &Vec<EncodingPacket>, lose: usize) -> usize {
    let mut decoder = Decoder::new(config);
    let mut n = 0;
    while n < packets.len() {
        if n % lose != 0 {
            if let Some(back) = decoder.decode(packets[n].clone()) {
                return back.len();
            }
        }
        n += 1;
    }
    0
}

pub fn all() {
    let small = data(6400);
    let large = data(64000);
    time("encode 100 symbols of 64 bytes, 10 repair", || {
        black_box(Encoder::with_defaults(black_box(&small), 64).get_encoded_packets(10));
    });
    time("encode 1000 symbols of 64 bytes, 100 repair", || {
        black_box(Encoder::with_defaults(black_box(&large), 64).get_encoded_packets(100));
    });
    let config = Encoder::with_defaults(&large, 64).get_config();
    let packets = Encoder::with_defaults(&large, 64).get_encoded_packets(200);
    time("decode 1000 symbols, every 10th packet lost", || {
        assert!(decode(config, &packets, 10) == 64000);
    });
    let few = Encoder::with_defaults(&small, 64).get_encoded_packets(30);
    let small_config = Encoder::with_defaults(&small, 64).get_config();
    time("decode 100 symbols, every 10th packet lost", || {
        assert!(decode(small_config, &few, 10) == 6400);
    });
}
