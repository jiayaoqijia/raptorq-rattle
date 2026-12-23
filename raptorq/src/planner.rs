// Copyright 2026 The raptorq-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! The order of the row operations, by the inactivation decoding of RFC 6330 section 5.4. This file is in the Rust
//! dialect and has no contract: it only proposes operations, which `solve.rt` applies and checks, so a mistake here
//! can make a decoder fail but not give a wrong answer.
//!
//! The first phase picks, among the rows that are neither pivots nor HDPC rows, one with the fewest nonzeros in V,
//! takes its first such column as the pivot and makes the others inactive, and clears the pivot column in every other
//! free row. The second phase brings the inactive columns to the identity by Gaussian elimination on the free rows.
//! The third clears the inactive columns from the pivot rows of the first phase and scales them to 1.

use crate::field;
use crate::solve::Op;

pub struct Planner {
    rows: usize,
    w: usize,
    hdpc_lo: usize,
    hdpc_hi: usize,
    phase: u8,
    // For each column: 0 in V, 1 inactive, 2 a pivot of the first phase
    state: Vec<u8>,
    // For each row: 0 free, 1 a pivot of the first phase, 2 one of the second
    used: Vec<u8>,
    // For each row, its nonzeros in V
    count: Vec<u32>,
    // For each column, its pivot row
    pivot: Vec<usize>,
    order: Vec<usize>,
    inactive: Vec<usize>,
    v_left: usize,
    next2: usize,
    next3: usize,
}

impl Planner {
    /// A plan for a matrix of rows rows and width w, whose first v columns start in V, with HDPC rows from hdpc_lo to
    /// hdpc_hi
    pub fn new(a: &Vec<u8>, rows: usize, w: usize, v: usize, hdpc_lo: usize, hdpc_hi: usize) -> Planner {
        let mut state = Vec::new();
        let mut inactive = Vec::new();
        for j in 0..w {
            if j < v {
                state.push(0);
            } else {
                state.push(1);
                inactive.push(j);
            }
        }
        let mut count = Vec::new();
        for r in 0..rows {
            let mut n = 0;
            for j in 0..v {
                if a[r * w + j] != 0 {
                    n += 1;
                }
            }
            count.push(n);
        }
        Planner {
            rows,
            w,
            hdpc_lo,
            hdpc_hi,
            phase: 1,
            state,
            used: vec![0; rows],
            count,
            pivot: vec![0; w],
            order: Vec::new(),
            inactive,
            v_left: v,
            next2: 0,
            next3: 0,
        }
    }

    /// Whether the matrix has too low a rank
    pub fn failed(&self) -> bool {
        self.phase == 5
    }

    // Column j leaves V
    fn leave(&mut self, a: &Vec<u8>, j: usize) {
        for q in 0..self.rows {
            if a[q * self.w + j] != 0 && self.count[q] > 0 {
                self.count[q] -= 1;
            }
        }
        self.v_left -= 1;
    }

    /// The next operations to apply to the matrix a, or none when the plan is over
    pub fn next(&mut self, a: &Vec<u8>) -> Vec<Op> {
        let rows = self.rows;
        let w = self.w;
        loop {
            if self.phase == 1 {
                if self.v_left == 0 {
                    self.phase = 2;
                    continue;
                }
                let mut best = rows;
                let mut best_count = 0;
                for r in 0..rows {
                    if self.used[r] == 0 && !(self.hdpc_lo <= r && r < self.hdpc_hi) {
                        let c = self.count[r];
                        if c > 0 && (best == rows || c < best_count) {
                            best = r;
                            best_count = c;
                            if c == 1 {
                                break;
                            }
                        }
                    }
                }
                if best == rows {
                    for j in 0..w {
                        if self.state[j] == 0 {
                            self.state[j] = 1;
                            self.inactive.push(j);
                        }
                    }
                    self.v_left = 0;
                    self.phase = 2;
                    continue;
                }
                let r = best;
                let base = r * w;
                let mut first = w;
                let mut others = Vec::new();
                for j in 0..w {
                    if self.state[j] == 0 && a[base + j] != 0 {
                        if first == w {
                            first = j;
                        } else {
                            others.push(j);
                        }
                    }
                }
                for &j in others.iter() {
                    self.leave(a, j);
                    self.state[j] = 1;
                    self.inactive.push(j);
                }
                let j = first;
                self.leave(a, j);
                self.state[j] = 2;
                self.pivot[j] = r;
                self.order.push(j);
                self.used[r] = 1;
                let factor = field::inv(a[base + j]);
                let mut ops = Vec::new();
                for q in 0..rows {
                    if q != r && self.used[q] == 0 {
                        let x = a[q * w + j];
                        if x != 0 {
                            let f = field::mul(x, factor);
                            if f == 1 {
                                ops.push(Op::Add(q, r));
                            } else {
                                ops.push(Op::Fma(q, r, f));
                            }
                        }
                    }
                }
                if ops.is_empty() {
                    continue;
                }
                return ops;
            } else if self.phase == 2 {
                if self.next2 == self.inactive.len() {
                    self.phase = 3;
                    continue;
                }
                let c = self.inactive[self.next2];
                self.next2 += 1;
                let mut p = rows;
                for q in 0..rows {
                    if self.used[q] == 0 && a[q * w + c] != 0 {
                        p = q;
                        break;
                    }
                }
                if p == rows {
                    self.phase = 5;
                    return Vec::new();
                }
                self.used[p] = 2;
                self.pivot[c] = p;
                let mut ops = Vec::new();
                let x = a[p * w + c];
                if x != 1 {
                    ops.push(Op::Scale(p, field::inv(x)));
                }
                for q in 0..rows {
                    if q != p && self.used[q] != 1 {
                        let y = a[q * w + c];
                        if y == 1 {
                            ops.push(Op::Add(q, p));
                        } else if y != 0 {
                            ops.push(Op::Fma(q, p, y));
                        }
                    }
                }
                if ops.is_empty() {
                    continue;
                }
                return ops;
            } else if self.phase == 3 {
                if self.next3 == self.order.len() {
                    self.phase = 4;
                    continue;
                }
                let j = self.order[self.next3];
                self.next3 += 1;
                let r = self.pivot[j];
                let base = r * w;
                let mut ops = Vec::new();
                for &c in self.inactive.iter() {
                    let y = a[base + c];
                    if y == 1 {
                        ops.push(Op::Add(r, self.pivot[c]));
                    } else if y != 0 {
                        ops.push(Op::Fma(r, self.pivot[c], y));
                    }
                }
                let x = a[base + j];
                if x != 1 {
                    ops.push(Op::Scale(r, field::inv(x)));
                }
                if ops.is_empty() {
                    continue;
                }
                return ops;
            } else {
                return Vec::new();
            }
        }
    }
}
