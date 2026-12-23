// Copyright 2026 The raptorq-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes tests/vectors/cases.txt from the Rust crate raptorq 2.0.2, one case a line, numbers in decimal and bytes in
//! hex after an x:
//!   P i j il is jl js                         partition
//!   I sbn esi bytes                           PayloadId::new(sbn, esi).serialize()
//!   D bytes sbn esi                           PayloadId::deserialize
//!   O f mtu bytes                             ObjectTransmissionInformation::with_defaults(f, mtu).serialize()
//!   N bytes f t z n al                        ObjectTransmissionInformation::deserialize
//!   E seed len t z n al repair count          Encoder::new on data(seed, len), then count packets, each on a line
//!   W seed len mtu repair count               Encoder::with_defaults(data(seed, len), mtu), then the packets
//!   X seed len t z n al repair loss fed       the packets of E, each kept unless the loss generator says, fed to a
//!                                             Decoder: fed is how many it took before the object came back, or 0
//! data(seed, len) is the bytes of the generator below, which tests/vector_test repeats.

use raptorq::{partition, Decoder, Encoder, ObjectTransmissionInformation, PayloadId};
use std::fmt::Write as _;
use std::panic::{catch_unwind, AssertUnwindSafe};

struct Gen(u64);

impl Gen {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn data(seed: u64, len: usize) -> Vec<u8> {
    let mut g = Gen(seed);
    (0..len).map(|_| g.next() as u8).collect()
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::from("x");
    for b in bytes {
        write!(s, "{:02x}", b).unwrap();
    }
    s
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut out = String::new();
    let mut g = Gen(20261223);
    for _ in 0..2000 {
        let i = match g.below(3) { 0 => g.below(100) as u32, 1 => g.below(100000) as u32, _ => g.next() as u32 };
        let j = 1 + match g.below(2) { 0 => g.below(20) as u32, _ => g.below(70000) as u32 };
        let (a, b, c, d) = partition(i, j);
        writeln!(out, "P {} {} {} {} {} {}", i, j, a, b, c, d).unwrap();
    }
    for _ in 0..500 {
        let sbn = g.below(256) as u8;
        let esi = g.below(16777216) as u32;
        writeln!(out, "I {} {} {}", sbn, esi, hex(&PayloadId::new(sbn, esi).serialize())).unwrap();
        let bytes = [g.below(256) as u8, g.below(256) as u8, g.below(256) as u8, g.below(256) as u8];
        let p = PayloadId::deserialize(&bytes);
        writeln!(out, "D {} {} {}", hex(&bytes), p.source_block_number(), p.encoding_symbol_id()).unwrap();
    }
    let mut written = 0;
    while written < 2000 {
        let f = match g.below(3) { 0 => 1 + g.below(5000), 1 => 1 + g.below(10_000_000), _ => 1 + g.below(942574504275) };
        let mtu = 1 + match g.below(3) { 0 => g.below(100), 1 => g.below(2000), _ => g.below(65535) } as u16;
        if let Ok(o) = catch_unwind(|| ObjectTransmissionInformation::with_defaults(f, mtu)) {
            writeln!(out, "O {} {} {}", f, mtu, hex(&o.serialize())).unwrap();
            written += 1;
        }
    }
    for _ in 0..500 {
        let mut bytes = [0u8; 12];
        for b in bytes.iter_mut() {
            *b = g.below(256) as u8;
        }
        let o = ObjectTransmissionInformation::deserialize(&bytes);
        writeln!(out, "N {} {} {} {} {} {}", hex(&bytes), o.transfer_length(), o.symbol_size(), o.source_blocks(),
            o.sub_blocks(), o.symbol_alignment()).unwrap();
    }
    // Encodings: small blocks, several blocks, sub-blocks, and one block of 1000 symbols
    let mut configs: Vec<(u64, usize, u16, u8, u16, u8, u32)> = Vec::new();
    for c in 0..70u64 {
        let al: u8 = [1, 2, 4, 8][g.below(4) as usize];
        let n: u16 = if g.below(3) == 0 { 1 + g.below(4) as u16 } else { 1 };
        let t = al as u16 * n * (1 + g.below(12) as u16);
        let z = 1 + g.below(4) as u8;
        let len = 1 + g.below(z as u64 * t as u64 * 120) as usize;
        configs.push((1000 + c, len, t, z, n, al, g.below(12) as u32));
    }
    configs.push((7, 64000, 64, 1, 1, 8, 20));
    let mut encodings = 0;
    for &(seed, len, t, z, n, al, repair) in configs.iter() {
        let d = data(seed, len);
        let made = catch_unwind(AssertUnwindSafe(|| {
            let config = ObjectTransmissionInformation::new(len as u64, t, z, n, al);
            Encoder::new(&d, config).get_encoded_packets(repair)
        }));
        let packets = match made { Ok(p) => p, Err(_) => continue };
        encodings += 1;
        writeln!(out, "E {} {} {} {} {} {} {} {}", seed, len, t, z, n, al, repair, packets.len()).unwrap();
        for p in packets.iter() {
            writeln!(out, "{}", hex(&p.serialize())).unwrap();
        }
        // Decoding with three loss rates, the last of which loses more than the repair packets make up for
        for (q, loss) in [0u64, 10, 25].iter().enumerate() {
            let mut lose = Gen(seed * 7 + q as u64);
            let mut decoder = Decoder::new(ObjectTransmissionInformation::new(len as u64, t, z, n, al));
            let mut fed = 0;
            let mut done = 0;
            for p in packets.iter() {
                if lose.below(100) < *loss {
                    continue;
                }
                fed += 1;
                if let Some(back) = decoder.decode(p.clone()) {
                    assert_eq!(back, d);
                    done = fed;
                    break;
                }
            }
            writeln!(out, "X {} {} {} {} {} {} {} {} {}", seed, len, t, z, n, al, repair, loss, done).unwrap();
        }
    }
    for c in 0..30u64 {
        let len = 1 + g.below(20000) as usize;
        let mtu = 8 + g.below(1500) as u16;
        let repair = g.below(6) as u32;
        let d = data(5000 + c, len);
        let packets = match catch_unwind(|| Encoder::with_defaults(&d, mtu).get_encoded_packets(repair)) {
            Ok(p) => p,
            Err(_) => continue,
        };
        writeln!(out, "W {} {} {} {} {}", 5000 + c, len, mtu, repair, packets.len()).unwrap();
        for p in packets.iter() {
            writeln!(out, "{}", hex(&p.serialize())).unwrap();
        }
    }
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../vectors");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("cases.txt"), out).unwrap();
    println!("wrote tests/vectors/cases.txt, with {} encodings", encodings);
}
