// Copyright 2026 The raptorq-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! A check for the tests, not part of the crate's interface.

use crate::params::{enc_indices, Params};
use crate::tables::K_PRIME;

/// Whether, for the K' of row `row` of the table, the LT row of every internal symbol id below K' names each
/// intermediate symbol at most once. The crate sets the entries of these rows and this library adds them up, which
/// is the same only then.
#[doc(hidden)]
pub fn lt_rows_distinct(row: usize) -> bool {
    assert!(row < 477);
    let kp = K_PRIME[row];
    let prm = Params::new(kp);
    let mut seen: Vec<u32> = Vec::new();
    let mut x = 0;
    while x < prm.l {
        seen.push(u32::MAX);
        x += 1;
    }
    let mut isi = 0;
    while isi < kp {
        let idx = enc_indices(&prm, isi);
        let mut n = 0;
        while n < idx.len() {
            let q = idx[n] as usize;
            assert!(q < seen.len());
            if seen[q] == isi {
                return false;
            }
            seen[q] = isi;
            n += 1;
        }
        isi += 1;
    }
    true
}

/// Whether the encoder's system for the K' of row `row` has full rank, so that the encoder finds C
#[doc(hidden)]
pub fn encoder_full_rank(row: usize) -> bool {
    assert!(row < 477);
    let kp = K_PRIME[row];
    let source: Vec<u8> = Vec::new();
    let mut source = source;
    let mut x = 0;
    while x < kp {
        source.push((x % 251) as u8);
        x += 1;
    }
    assert!(kp <= 56403 && source.len() == kp as usize);
    crate::block::intermediate(kp, 1, &source).is_some()
}

/// K' of row `row` of the table
#[doc(hidden)]
pub fn k_prime(row: usize) -> u32 {
    assert!(row < 477);
    K_PRIME[row]
}
