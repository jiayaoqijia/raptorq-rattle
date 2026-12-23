// Copyright 2026 The raptorq-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark. bench/rust compiles this same file against the Rust crate `raptorq`, with which it compares.

mod codec;

fn main() {
    codec::all();
}
