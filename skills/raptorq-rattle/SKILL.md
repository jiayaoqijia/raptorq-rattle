---
name: raptorq-rattle
description: "Use raptorq-rattle, the Rust crate `raptorq` rewritten in Rattle: the RaptorQ fountain code of RFC 6330, with a proof that what the decoder gives back from the encoder's packets is the source block. Use when Rattle code (.rt files) needs to send data as erasure-coded packets, rebuild it from any large enough subset, read or write RaptorQ packets and ObjectTransmissionInformation, when porting Rust code that uses `raptorq::Encoder` or `raptorq::Decoder`, or when a proof has to say what such a decoder's answer is."
license: GPL-3.0-only
---

# raptorq-rattle

`Encoder` and `Decoder`: RaptorQ over a whole object, with the packets and answers of the Rust crate `raptorq` 2.0.2.
The block decoder is proved: from packets that the encoder of a block made, an answer is the source block, and there
is an answer when every source symbol arrived. The encoder's symbols, the RFC's generators and the packet formats are
proved too. The object level (blocks, sub-blocks, padding) and how often a decoding succeeds are tested against the
crate.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `raptorq-rattle`. If there is none, clone `https://github.com/jiayaoqijia/raptorq-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "raptorq_rattle")
   local_path_override(module_name = "raptorq_rattle", path = "../raptorq-rattle")
   ```

3. Add `"@raptorq_rattle//raptorq"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) sends a message, loses a third of the packets and gets it back. Copy from it, since every
build of the library checks it.

## Call it

```rattle
use raptorq::{Decoder, Encoder, EncodingPacket, ObjectTransmissionInformation};

let encoder = Encoder::with_defaults(&data, 1280);                 // &[u8], largest packet payload
let config: ObjectTransmissionInformation = encoder.get_config();
let oti: [u8; 12] = config.serialize();                            // send this to the receiver once
let packets: Vec<EncodingPacket> = encoder.get_encoded_packets(10); // source packets, then 10 repair a block
let wire: Vec<u8> = packets[0].serialize();                        // 4 bytes of PayloadId, then the symbol

let mut decoder = Decoder::new(ObjectTransmissionInformation::deserialize(&oti));
let answer: Option<Vec<u8>> = decoder.decode(EncodingPacket::deserialize(&wire));
```

- `decode` gives `None` until it has enough packets for every block, then the whole object.
- `EncodingPacket::deserialize` asserts that it has at least 4 bytes; check the length first for input from a network.
- Packets are matched to blocks by their source block number only. A packet that was changed on the way can give a
  wrong answer: check each packet with a checksum or a MAC before you pass it on.
- The matrix of a block is dense: a block of K symbols takes about (K + 50)² bytes, and a block of 1,000 symbols about
  50 ms. Keep blocks small with `ObjectTransmissionInformation::new` if speed matters.

## Prove with it

`Rattle.raptorq.specs` has the definitions. A byte is a `ℕ` below 256, a block's symbols one `List ℕ`, T bytes to a
symbol.

| Word | Meaning |
|:--|:--|
| `k_prime_of k`, `s_of`, `h_of`, `l_of` | K' for K source symbols, and S, H and L of the RFC's table |
| `enc kp c t x b` | Byte b of the encoding symbol of internal id x, from intermediate symbols c |
| `Intermediate k t source c` | c solves the encoder's system for that source block |
| `Made k t c esis datas` | The packets with ids esis, symbols one after another in datas, are enc of c |
| `partition i j` | The RFC's `Partition[I, J]` |
| `payload_bytes sbn esi`, `oti_bytes f t z n al` | The 4 bytes of a `PayloadId` and the 12 of an OTI |

| After | The fact is |
|:--|:--|
| `partition(i, j)` | `result ≡ specs.partition i j` |
| `PayloadId::serialize`, `EncodingPacket::serialize` | The bytes `payload_bytes`, then the symbol |
| `ObjectTransmissionInformation::serialize` / `deserialize` | `oti_bytes` of its fields, and back |

The block functions (`block::decode`, `block::intermediate`, `block::symbol`) are private, and `Encoder` and
`Decoder` are in the Rust dialect, so a program outside the library can't cite the central theorem through them. A
proof that needs it works inside a copy of the library, starting from `decoded` in `specs/Decode.antt`.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
