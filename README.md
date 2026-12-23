<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">raptorq-rattle</h1>

<p align="center">
  <strong>The RaptorQ fountain code of RFC 6330, with a proof that what the decoder gives back is the source block</strong>
  <br />
  The Rust crate <a href="https://github.com/cberner/raptorq/tree/f5fa585754806e369b0311a23e93a5a98eb97a66"><code>raptorq</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20raptorq%202.0.2-16%2C752%20packets-blue" alt="tested against raptorq 2.0.2: 16,752 packets" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/cberner/raptorq"><img src="https://img.shields.io/badge/port%20of-raptorq-dea584?logo=rust&amp;logoColor=white" alt="port of: raptorq" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **Proved:** the arithmetic of GF(256); the generators Rand, Deg and Tuple of RFC 6330 and the parameters of each
> K'; the LDPC, HDPC and LT rows of the matrix A; that the encoder's intermediate symbols solve the system of section
> 5.3.3.4 and that each encoding symbol is the sum that its tuple names; and the central theorem: **if the decoder of a
> block gives an answer from packets that the encoder made, that answer is the source block**. The decoder gives an
> answer whenever every source symbol is among its packets. The splitting of an object into blocks
> (`partition`), the bytes of `PayloadId`, `EncodingPacket` and `ObjectTransmissionInformation`, and their parsing,
> are proved against definitions of the RFC's formats. **Tested, but not proved:** `Encoder` and `Decoder` over a
> whole object, sub-blocks, the choice of blocks and sub-blocks in `with_defaults`, and how often the decoder succeeds
> from fewer source packets; these are compared with the crate packet by packet. That the decoder's system has full
> rank is checked when it runs, not proved, as RFC 6330 itself leaves it. Those parts are in
> Rattle's Rust dialect, which checks overflow and bounds when it runs and stops the program: so does a packet whose block
> number the object doesn't have. **Missing:** the crate's sparse matrices, its
> cached plans, and its Python and serde features. **Limits:** the matrix is kept dense, so a block of K symbols
> takes memory in K², and this port is 9 to 18 times slower than the crate for blocks of 100 to 1,000 symbols. The
> [whole list](#what-is-missing) is below.

`raptorq` is the Rust crate for RaptorQ, the fountain code of RFC 6330. An encoder splits an object into blocks of
symbols and makes as many packets as you ask for: the source symbols themselves, then repair symbols, each the sum of a
few intermediate symbols. A decoder takes any packets, in any order, and gets each block back from a few more packets
than the block has symbols. Here the core of that is proved for every input: the intermediate symbols are a solution
of the RFC's system, every packet is the RFC's sum of them, and a decoder that answers gives the block that was sent.

```rust
use raptorq::{Decoder, Encoder, EncodingPacket};

let encoder = Encoder::with_defaults(&message, 1280);                   // symbols that fit packets of 1,280 bytes
let packets = encoder.get_encoded_packets(15);                           // source packets, and 15 repair a block
let mut decoder = Decoder::new(encoder.get_config());
for packet in packets {
    let wire = packet.serialize();                                       // 4 bytes of PayloadId, then the symbol
    if let Some(back) = decoder.decode(EncodingPacket::deserialize(&wire)) {
        // back == message
    }
}
```

| Claim | Basis |
|:--|:--|
| A block's decoder, given packets that the encoder of that block made, gives either nothing or the source block | **Proved**, for every block and every set of packets, in [`raptorq/specs/Decode.antt`](raptorq/specs/Decode.antt) |
| It gives an answer when every source symbol is among the packets | **Proved** |
| The encoder's intermediate symbols solve the system A C = D of section 5.3.3.4, and every packet is `enc` of them | **Proved** |
| Rand, Deg, Tuple, the parameters of the 477 K' and the rows of A are those of the RFC, as [`raptorq/specs/Rfc.antt`](raptorq/specs/Rfc.antt) defines them | **Proved** |
| `partition`, and the bytes of `PayloadId`, `EncodingPacket` and the 12 bytes of `ObjectTransmissionInformation`, written and read | **Proved** |
| The arithmetic of GF(256) is that of the polynomial 0x11d | **Proved**, in reed-solomon-erasure-rattle, and copied here with its proofs |
| Nothing overflows or reads out of bounds, in every function | **Proved**; the parts in the Rust dialect check it when they run |
| It makes the same packets as the Rust crate, byte for byte, and decodes from the same number of packets | **Tested**, in 16,752 packets and 213 decodings |
| It takes 9 to 18 times as long as the Rust crate | **Measured**, on one machine |

**Related work.** A search on GitHub found no other port of `raptorq` to Rattle. The field arithmetic comes from
[reed-solomon-erasure-rattle](https://github.com/jiayaoqijia/reed-solomon-erasure-rattle), copied here with its
proofs.

## Features

- **RFC 6330 over a whole object**: the crate's split into source blocks and sub-blocks, the symbol alignment, and
  its 12-byte `ObjectTransmissionInformation`.
- **As many repair packets as you ask for**, with the crate's encoding symbol ids, so its decoder and this one read
  each other's packets.
- **A decoder that takes packets in any order**, ignores those it has seen, and answers as soon as a block is solved.
- **Every K' of the RFC**, from 10 to 56,403 symbols in a block, as far as memory allows.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more. The comparison with the crate needs Rust 1.85 or newer, since `raptorq` 2.0.2 is of edition 2024.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository beside it: check every proof, and run the example
git clone https://github.com/jiayaoqijia/raptorq-rattle.git
cd raptorq-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate (Rust 1.85 or newer), and replay them with the proved program
(cd tests/oracle && cargo run --release)
bazel run //tests/vector_test -- $PWD/tests/vectors/cases.txt
```

The first build also checks the proofs of Rattle's standard library, which took about 25 minutes on 8 cores. This
library's own proofs take some minutes more. The test cases fill about 2.5 MB.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "raptorq_rattle")
local_path_override(module_name = "raptorq_rattle", path = "../raptorq-rattle")
```

Then add `"@raptorq_rattle//raptorq"` to the `deps` of your target, beside `"@rattle//library/std"`.

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The definitions in
[`raptorq/specs`](raptorq/specs) say what RFC 6330 asks for, in lists of whole numbers. A block's symbols are one list
of bytes, T to a symbol, and a matrix is a function from row and column to a byte. The central theorem is stated over
them:

```
-- C is the intermediate symbols of the source block: L symbols of T bytes that solve the encoder's system
Intermediate k t source c =
    (length source ≡ k * t) × (length c ≡ l * t) × Bytes c
      × Solves (matrix (s + h + kp) l (system_entry kp (range kp))) (encoder_d k t source) c (s + h + kp) l t

-- block::decode, given packets that the encoder of C made
ensures { (source c out) → Intermediate k t source c → Made k t c esis datas
    → result ≡ Some out → out ≡ source }
```

`Made` says that each packet's symbol is `enc kp c t esi`, the sum of the intermediate symbols that the tuple of its
internal symbol id names. The proof goes through the decoder's own system: its rows are the constraint rows and the LT
rows of the packets it holds, C solves it, the elimination keeps the set of solutions, and when it ends in a unit
matrix the solution is unique, so it is C, and the source symbols are read from it. The elimination is proved step by
step: each row operation that the planner proposes is checked when it runs, and is proved to keep the solutions.

```mermaid
flowchart LR
    src["<b>raptorq/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>raptorq/specs</b><br/>RFC 6330, as definitions"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>raptorq/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `block::decode` (inside `SourceBlockDecoder::decode`) | The central theorem above; and `Some` whenever each of the K source ids is among the packets |
| `block::intermediate` (inside `SourceBlockEncoder::new`) | Where it gives `Some c`, `Intermediate k t source c` |
| `block::symbol` (inside `repair_packets`) | The T bytes of `enc`: the sum of the intermediate symbols that `Tuple` names |
| `params::Params::new`, `rand`, `deg`, `tuple`, `enc_indices` | S, H, W, P, P1, B, L and J of the RFC's table for K', and its `Rand`, `Deg` and `Tuple` |
| `matrix::system` | The LDPC rows of 5.3.3.3, the HDPC rows of the matrix product with `GAMMA`, and the LT rows |
| `solve::solve`, with `rows::add_row`, `scale_row` and `fma_row` | Each operation keeps the solutions of A C = D; an answer is a solution, and the only one |
| `partition` | The RFC's `Partition[I, J]`: (ceil(I/J), floor(I/J), I - floor(I/J) J, J - (I - floor(I/J) J)) |
| `PayloadId`, `EncodingPacket` | `serialize` writes the 8-bit SBN, the 24-bit ESI big end first, then the symbol; `deserialize` reads them back |
| `ObjectTransmissionInformation` | `serialize` and `deserialize`: the 40-bit transfer length, the symbol size, Z, N and the alignment; `with_defaults` keeps the length, the alignment 8 or 1 of the crate, and the symbol size |
| The field's `mul`, `inv` and `power` | From reed-solomon-erasure-rattle |
| The rest of the `.rt` files | That it ends without overflow or an index out of bounds. The `.rs` files (`Encoder`, `Decoder`, their block types and the planner) check that when they run, and stop the program |

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. The definitions follow the RFC's text, and the tests show that they give the crate's answers.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The parts in the Rust dialect.** The planner, `Encoder`, `Decoder` and their block types are written in Rattle's
  Rust dialect: they are checked for overflow and bounds when they run, not proved, and they promise nothing about the
  content. They can make a decoding fail, but not make `block::decode` give a wrong block.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The theorem is about packets that the encoder made. A decoder fed with packets that were changed on the way, or made
for another block, may give a wrong answer, as the crate's does: RaptorQ corrects losses, not errors, and a packet
needs a checksum of its own. The proofs say nothing about how long a call takes or how much memory it uses either.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones, in `raptorq` alone. The code counts the RFC's tables, about 280 lines:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 1,983 | 1,661 | 1,525 |

Most of the proof is linear algebra over GF(256): that adding a multiple of one row to another keeps the solutions of
a system, that a unit matrix has one solution, and that the decoder's system holds the encoder's C. The encoding and
the formats were proved by Rattle's default tactic once each loop had its invariant.

## Design

**A planner proposes, a checker applies.** The inactivation decoding of section 5.4 picks pivots by the number of
nonzeros, inactivates columns, and solves the dense part with Gaussian elimination. Its choices are hard to state as a
contract and need not be: [`planner.rs`](raptorq/src/planner.rs) only proposes row operations, and
[`solve.rt`](raptorq/src/solve.rt) checks each one when it runs (that the rows are in bounds and the factor is not
zero) and applies it to both sides. The proof is about the checker alone. A wrong plan makes a decoding fail; it can't
make one wrong.

```mermaid
flowchart LR
    obj["object"] --> part["blocks and sub-blocks<br/>(partition <b>proved</b>)"]
    part --> enc["intermediate symbols C<br/><b>proved</b> a solution"]
    enc --> pk["packets<br/><b>proved</b> enc of C"]
    pk --> wire["bytes on the wire<br/><b>proved</b>"]
    wire --> dec["block decoder<br/><b>proved</b>: the answer is the block"]
    dec --> out["object"]
    classDef step fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class part,enc,pk,wire,dec step
```

**Dense rows.** The matrix is a flat vector, row by row, with the right side beside it. The crate keeps the sparse
part in sparse rows and the dense part in bit-packed and byte rows, and it caches each K' plan. Here each operation
goes over a whole row, which is the main reason for the [time it takes](#benchmarks).

**The object level in the Rust dialect.** `Encoder` and `Decoder` follow the crate's code: they pad the last block,
interleave sub-blocks, and keep the packets of each block. They call the proved block functions, and assert their
requirements first.

## API

| Part | Available |
|:--|:--|
| `Encoder` | `new`, `with_defaults`, `get_config`, `get_encoded_packets`, `get_block_encoders` |
| `SourceBlockEncoder` | `new`, `source_packets`, `repair_packets` |
| `Decoder` | `new`, `decode`, `add_new_packet`, `get_result` |
| `SourceBlockDecoder` | `new`, `decode` |
| `ObjectTransmissionInformation` | `new`, `with_defaults`, `generate_encoding_parameters`, `serialize`, `deserialize`, `transfer_length`, `symbol_size`, `source_blocks`, `sub_blocks`, `symbol_alignment` |
| `EncodingPacket`, `PayloadId` | `new`, `serialize`, `deserialize`, `payload_id`, `data`, `split`, `source_block_number`, `encoding_symbol_id` |
| Functions | `partition`, `calculate_block_offsets` |

### What is missing

- The crate's sparse matrix types, its cached operation plans, and its `benchmarking` feature with the types it
  makes public.
- `SourceBlockEncoderCache`, `SourceBlockEncodingPlan` and `SourceBlockEncoder::with_encoding_plan`.
- The `python` and `serde_support` features.
- Proofs for the object level: that `Encoder` and `Decoder` split, pad and join blocks and sub-blocks as the crate
  does is tested, not proved.

### How it differs

- `SourceBlockDecoder::decode` takes a `Vec<EncodingPacket>`, where the crate takes any iterator of packets.
- `ObjectTransmissionInformation::new` refuses a symbol alignment of 0, where the crate would divide by it later.

## Use it with an AI model

[`skills/raptorq-rattle`](skills/raptorq-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/raptorq-rattle
/plugin install raptorq-rattle@raptorq-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/raptorq-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Send this file over UDP as RaptorQ packets with 10% repair, and prove that the receiver's answer is the file.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`raptorq/src`](raptorq/src) | The code, with its contracts |
| [`raptorq/specs`](raptorq/specs) | The definitions: the field, the RFC's tables and generators, the matrix, the formats, and the theorem |
| [`raptorq/proofs`](raptorq/proofs) | The proofs |
| [`example`](example) | A small program to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays the cases that the Rust crate 2.0.2 wrote, and compares each answer:

- 2,000 calls of `partition`, 500 `PayloadId`s written and 500 read, 2,000 `with_defaults` of transfer lengths up to
  942 GB and packet sizes up to 65,535 bytes, written as 12 bytes, and 500 of those read back;
- 71 objects encoded with `Encoder::new`, with 1 to 4 blocks, 1 to 4 sub-blocks, alignments 1 to 8, and up to 11
  repair packets a block, one of them a block of 1,000 symbols; and 30 objects of up to 20,000 bytes with
  `with_defaults`. That is 16,752 packets, compared byte for byte as they go on the wire;
- 213 decodings of those packets, with none, 10% and 25% of them lost: the crate decoded 95 times and failed 118
  times, and this port decoded and failed in the same cases, from the same number of packets;
- the LT rows of all 477 K', none of which names an intermediate symbol twice, and the encoder's system for each of the
  146 K' up to 1,500, all of full rank.

The [quickstart](#quickstart) has the commands.

<details>
<summary><b>17 planted bugs, and the build refused each of them</b></summary>

| Planted bug | What refused it |
|:--|:--|
| `block::decode` always gives `None` | `decode`: the clause `complete`, that every source symbol present gives an answer |
| `first_seen` points at the packet after the one with the id | `first_seen`: its loop invariant, at the value m + 1 |
| `symbol` flips one bit of each byte | `symbol`: its loop invariant, at that byte |
| `intermediate` pads the block with ones | `encoder_d`: the padding, at the value 1 where 0 is due |
| `solve` adds the right sides of two rows the other way | `apply`: the step keeps the solutions, at the two rows |
| `fma_row` doesn't keep the destination row | `fma_row`, at a row of width 1 |
| `partition` swaps the two counts | `partition`: `Partition[I, J]` |
| `PayloadId::serialize` shifts the middle byte by 9 | `serialize`: `payload_bytes` |
| `PayloadId::deserialize` shifts the middle byte by 7 | `deserialize`: `payload_esi` |
| `EncodingPacket::serialize` writes the id where the symbol goes | `serialize`: the id, then the symbol |
| `EncodingPacket::deserialize` reads the symbol from byte 3 | `deserialize`: `drop 4` |
| `ObjectTransmissionInformation::serialize` halves the low byte of the symbol size | `serialize`: `oti_bytes` |
| `ObjectTransmissionInformation::deserialize` reads the blocks from the sub-block byte | `deserialize`: byte 8 |
| `ObjectTransmissionInformation::new` keeps one sub-block | `new`: the sub-blocks given |
| `with_defaults` aligns to 8 from 63 bytes | `generate_encoding_parameters`: the call of `kl`, whose symbol size can be 0 |
| `symbol` makes one byte too many | `symbol`: the length T, at T + 1 |
| `intermediate` uses the LT rows of the K source ids, not of all K' | `intermediate`: the system of `Intermediate`, at K where K' is due |
Two more were refused, but are not counted here, since the log shows no goal or value that fails: `finish` taking a
row that is zero on the left but not on the right, and `symbol` skipping the first index of its tuple.

</details>

## Benchmarks

One call, and the lower the better. `Rust` is `raptorq` 2.0.2, compiled by rustc 1.97 with LTO. Symbols are 64 bytes.

| Operation | This port | Rust |
|:--|--:|--:|
| Encode 100 symbols, with 10 repair packets | 5.07 ms | 0.56 ms |
| Encode 1,000 symbols, with 100 repair packets | 93.3 ms | 5.35 ms |
| Decode 1,000 symbols, every tenth packet lost | 95.2 ms | 5.17 ms |
| Decode 100 symbols, every tenth packet lost | 5.50 ms | 0.53 ms |

These are the best of seven runs on a shared cloud machine (AMD EPYC 7B12) under a heavy load from other jobs, one
side right after the other; on a quieter run the times were about half, and the ratios much the same. The
time goes to the elimination, whose row operations here run over whole dense rows of L bytes: in the first phase each
pivot also clears the dense HDPC rows. The crate keeps the sparse part sparse and the HDPC rows bit-packed. A grouped
row operation and a shared table of products would cut most of it, and are the next step. `bazel run //bench` and
`cargo run --release` in `bench/rust` time the same source.

## FAQ

### Why is the decoder's success only tested?

Whether a set of packets is enough depends on the rank of a random-looking matrix, which the RFC itself gives only as
a probability. So the proof says what an answer is, and when an answer is sure (every source symbol present); for
the rest, the tests show that this decoder succeeds in the same cases as the crate's.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `raptorq` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //raptorq:raptorq.dev` is faster than a build and lists the
goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/raptorq-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

raptorq-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with
its source.

The types, the functions, their answers and the tables of the RFC follow
[`raptorq`](https://github.com/cberner/raptorq) by Christopher Berner and its contributors, under the
[Apache 2.0](licenses/raptorq/LICENSE) license. It has no part in this port. The arithmetic of GF(256) comes from
reed-solomon-erasure-rattle, after [`reed-solomon-erasure`](https://github.com/rust-rse/reed-solomon-erasure); its
license is in [`licenses`](licenses). [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
