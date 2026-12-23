# Third-party sources

The new code, specifications, tests and proofs are under [GPL-3.0-only](LICENSE).

## The Rust crate raptorq

The types, the function names, the answers, the order of the decoder's steps, and the tables of RFC 6330 (V0 to V3,
the degree distribution, and the systematic indices and parameters of each K') follow
[raptorq 2.0.2](https://github.com/cberner/raptorq/tree/f5fa585754806e369b0311a23e93a5a98eb97a66) by Christopher
Berner and its contributors, under the Apache-2.0 license, whose text is in [`licenses/raptorq`](licenses/raptorq).
The tables were copied from the crate's source by a script, and a proof says that the code's tables and those of
[`raptorq/specs/Tables.antt`](raptorq/specs/Tables.antt) agree. `Encoder`, `Decoder` and their block types follow the
crate's code.

Cargo downloads this release for the oracle and the benchmark. No Rust code of the crate is included here.

## reed-solomon-erasure-rattle

[`raptorq/src/field.rt`](raptorq/src/field.rt), [`raptorq/specs/Field.antt`](raptorq/specs/Field.antt) and
[`raptorq/proofs/Field.antt`](raptorq/proofs/Field.antt), the arithmetic of GF(256) and its proofs, are copied from
[reed-solomon-erasure-rattle](https://github.com/jiayaoqijia/reed-solomon-erasure-rattle/tree/5152c309a77d0fd3d8f3717b6d176ed8fa1b65ce),
under GPL-3.0-only, with the module paths changed. [`raptorq/specs/Twice.antt`](raptorq/specs/Twice.antt) is the
definition of doubling in the field from the same repository's `specs/StripeCode.antt`. That port follows
[reed-solomon-erasure](https://github.com/rust-rse/reed-solomon-erasure), whose [MIT license](licenses/reed-solomon-erasure/LICENSE)
is included. Its field is the one of RFC 6330: the polynomial x^8 + x^4 + x^3 + x^2 + 1.

## Build tools

[Rattle and its standard library](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56)
are under Apache-2.0. They live outside this repository. Programs built here include parts of them.
