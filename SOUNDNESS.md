# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**What the decoder gives back is the source block.** For every block of K source symbols of T bytes and every list of
packets, if each packet is one that the encoder of that block made (`Made` in
[`raptorq/specs/Block.antt`](raptorq/specs/Block.antt)) and `block::decode` gives `Some out`, then `out` is the source
block. The proof is `decoded` in [`raptorq/specs/Decode.antt`](raptorq/specs/Decode.antt): the encoder's intermediate
symbols C solve the decoder's system, every row operation keeps the solutions, and an answer is the only solution, so
it is C, from which the source symbols are read. `block::decode` gives `Some` whenever each of the K source symbol
ids is among the packets.

**The encoder is the RFC's.** `block::intermediate` gives intermediate symbols C that solve A C = D of section 5.3.3.4,
where A is the matrix of S LDPC rows, H HDPC rows and the K' LT rows of section 5.3.3.3, as
[`raptorq/specs/Rfc.antt`](raptorq/specs/Rfc.antt) and [`raptorq/specs/Matrix.antt`](raptorq/specs/Matrix.antt) define
them. `block::symbol` gives `enc`: the sum of the intermediate symbols that `Tuple` names. `Rand`, `Deg`, `Tuple` and
the parameters of each K' are proved against the RFC's text and its tables.

**The formats are the RFC's.** `partition` is `Partition[I, J]`. `PayloadId`, `EncodingPacket` and
`ObjectTransmissionInformation` write and read the bytes of sections 3.2 and 3.3, as
[`raptorq/specs/Base.antt`](raptorq/specs/Base.antt) defines them.

**Nothing overflows, and no index is out of bounds,** in every function: proved in the `.rt` files, and checked when it
runs in the `.rs` files of the Rust dialect, which stop the program instead.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with the library below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- There is no `unsafe`. No crate here calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Does a decoding succeed from fewer than all source packets? | Tested: in 213 decodings this port succeeds and fails as the crate does, from the same number of packets; the RFC gives only a probability |
| Is the encoder's system always of full rank? | Checked when it runs; tested for the 146 K' up to 1,500 |
| Do `Encoder` and `Decoder` split, pad and join blocks and sub-blocks as the crate does? | Tested: 16,752 packets of 101 objects are compared byte for byte |
| Does `with_defaults` choose the crate's blocks and sub-blocks? | Tested in 2,000 cases; its transfer length, alignment and symbol size are proved |
| Does the planner follow section 5.4? | Nothing: it only proposes row operations, which the checked solver applies |
| What if a packet was changed on the way? | Nothing. RaptorQ corrects losses, not errors: such a packet can give a wrong answer, here as in the crate |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that. The dense matrix of a block of K symbols takes about (K + 50)² bytes |

## What the proofs rest on

- **The definitions** in [`raptorq/specs`](raptorq/specs), and those of the field copied from
  reed-solomon-erasure-rattle, which are proved in the same build.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
