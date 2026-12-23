// Copyright 2026 The raptorq-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark of ../src, compiled against the Rust crate.

#[path = "../../src/codec.rs"]
mod codec;

fn main() {
    codec::all();
}
