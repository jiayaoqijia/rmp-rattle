<p align="center"><img src="docs/logo.svg" width="112" alt="MessagePack header, payload and a checked suffix" /></p>
<h1 align="center">rmp-rattle</h1>
<p align="center"><strong>Read one MessagePack value and keep the next byte</strong><br />
Binary values, UTF-8 strings and four kinds of length headers from
<a href="https://docs.rs/rmp/0.8.15/rmp/">rmp 0.8.15</a> in
<a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56">Rattle</a></p>
<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/round%20trip-proved-18634b" alt="Round trip proved" /></a>
  <a href="#tests"><img src="https://img.shields.io/badge/test%20cases-356009-255da3" alt="356,009 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-unaudited-orange" alt="Unaudited research" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--only-blue" alt="GPL-3.0-only" /></a>
</p>
<p align="center">
  <a href="#quickstart">Quickstart</a> · <a href="#formal-verification">Proofs</a> ·
  <a href="#design">Design</a> · <a href="#api">API</a> · <a href="#tests">Tests</a> ·
  <a href="#benchmarks">Benchmarks</a>
</p>

> [!WARNING]
> This is unaudited research software. Keep it out of production. Rattle is a research preview.

In `c4 02 00 ff a3 63 61 74`, the binary value occupies the first four bytes. The next byte, `a3`,
starts a string. The [example](example/src/main.rt) proves that recovering the binary value also recovers
every byte that follows it. In this call the suffix is the encoded word “cat”.

```rust
let wire = write_str("cat").unwrap();
let pair = recover(b"\x00\xff", &wire).unwrap();
assert!(pair.0.as_slice() == b"\x00\xff");
let (text, tail) = read_str_from_slice(&pair.1).unwrap();
assert!(text == "cat" && tail.is_empty());
```

| Evidence | Scope |
|:--|:--|
| Proved | Exact encoding, decoding and rejection against the model. Recovery of lengths, payloads and suffixes. |
| Tested | 356,009 comparisons, including every 16-bit length for each header family. |
| Reviewed by hand | Correspondence to the [MessagePack format](https://github.com/msgpack/msgpack/blob/8aa09e2a6a9180a49fc62ecfefe149f063cc5e4b/spec.md). |

## Features

- Read and write map pair counts, array element counts, string byte lengths and binary byte lengths.
- Encode full strings and binary values. Borrow the payload and remaining input on a successful read.
- Reject wrong markers, incomplete headers, short payloads and ill-formed UTF-8 in complete string reads.
- Choose the shortest permitted header on output and accept wider forms on input.

## Quickstart

Use x86-64 Linux with Git, Cargo, rustup, Python 3 and Bazel 9.3.1. See the
[Rattle build guide](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md).
If you already built this revision, start at the second clone in the same parent directory.

```bash
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496bb7566637d2bacf51c67d8c984d4e56
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

git clone https://github.com/jiayaoqijia/rmp-rattle.git
cd rmp-rattle
bazel build //...
bazel run //example
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/msgpack.bin)
bazel run //tests/vector_test -- "$PWD/tests/vectors/msgpack.bin"
```

Look for a zero build exit, `2 bytes followed by cat` and `vector_test: 356009 passed, 0 failed`.

## Formal verification

For every binary value whose byte length fits in a `u32`, the checked caller returns both original byte
sequences. This includes empty payloads and suffixes that would be invalid MessagePack on their own.

```mermaid
flowchart LR
    A[Payload] --> W[write_bin]
    W --> P[Frame]
    P --> J[Append]
    S[Any suffix] --> J
    J --> R[read_bin]
    R --> X[Same payload]
    R --> Y[Same suffix]
```

### What is proved

- All twelve public functions are total and have exact [contracts](rmp/src/lib.rt) without caller preconditions.
- The [model](rmp/specs/Lib.antt) assigns a decision and remainder to every input. Each length writer and
  length reader agrees with its model. Decoding a header consumes exactly the bytes that encode the count.
- The [recovery laws](rmp/specs/Laws.antt) cover every 32-bit count and every suffix. Separate laws
  give the payload and suffix after reading a complete binary or string frame at the byte level.
- The complete string reader also verifies UTF-8. It succeeds exactly when the payload is present and valid text.

### What the proofs rest on

The format table was translated by hand. The proofs rely on Rattle, AnTT, the standard library contracts and
adequate resources. [SOUNDNESS.md](SOUNDNESS.md) explains the model, the trust boundary and the comparison limits.

### What it took

The library has 137 lines of implementation, 50 of contracts, 45 of model definitions and 40 of proofs.
Counts exclude comments, blank lines, drivers and the example. The proof count includes the recovery lemmas.

## Design

The reader knows which family to expect. An inline marker already carries the count. Otherwise the reader
checks that the length bytes are present before loading a big-endian integer. A complete value reader
performs a second check against the number of bytes still available.

```mermaid
flowchart TD
    IN[Read marker] --> F{Expected family?}
    F -->|no| N[None]
    F -->|yes| H{Inline count?}
    H -->|yes| C[Count and rest]
    H -->|no| L{Length bytes present?}
    L -->|no| N
    L -->|yes| C
    C -->|header only| DONE[Return count and rest]
    C -->|complete value| B{Enough payload bytes?}
    B -->|no| N
    B -->|yes| S[Split at byte count]
    S -->|binary| OK[Payload and suffix]
    S -->|string| U{UTF-8?}
    U -->|no| N
    U -->|yes| OK
```

## API

| Function | Argument | Result |
|:--|:--|:--|
| `write_map_len`, `write_array_len` | `u32` pairs or items | `Vec<u8>` header |
| `write_str_len`, `write_bin_len` | `u32` bytes | `Vec<u8>` header |
| `read_map_len`, `read_array_len`, `read_str_len`, `read_bin_len` | `&[u8]` | `Option<(u32, &[u8])>` |
| `write_bin`, `write_str` | `&[u8]` or `&str` | `Option<Vec<u8>>` complete frame |
| `read_bin` | `&[u8]` | `Option<(&[u8], &[u8])>` |
| `read_str_from_slice` | `&[u8]` | `Option<(&str, &[u8])>` |

The readers return the first result and all remaining bytes. A complete writer returns `None` if its payload
exceeds 4,294,967,295 bytes. The complete binary reader is a convenience operation added by this port.

## What is missing

Array and map readers stop at the end of the count. This port omits nested values, numerics, booleans, nil,
extension types, timestamps, Serde and streaming I/O. It uses slices and owned output vectors in place of
generic Rust readers and writers. Failures use one `None` outcome. No detailed error or marker enum is returned.

## AI skill

The [skill](skills/rmp-rattle/SKILL.md) explains the build label, suffix handling and proof entry points.
The repository includes plugin metadata in [.claude-plugin](.claude-plugin).

## Layout

| Path | Contents |
|:--|:--|
| [rmp](rmp) | Implementation, contracts, model and proofs |
| [example](example) | Checked caller and executable example |
| [tests](tests) | Reference generator and comparison driver |
| [bench](bench) | Shared timing loop and two drivers |

## Tests

The [Rust generator](tests/oracle/src/main.rs) uses rmp 0.8.15 to produce decisions and re-encoded bytes.
The [comparison driver](tests/vector_test/src/main.rs) checks 356,009 calls, including 298,371 successes and
57,638 rejections. Each success checks the decoded value, exact remainder and writer output.
For complete binary reads the Rust reference combines `read_bin_len` with a checked slice split.

The corpus includes every first byte at seven input lengths, every 16-bit count in each family, wider
representations of small counts, truncations, 32-bit boundaries and all two-byte string payloads.
It also exercises multibyte text, trailing invalid bytes and complete payloads through 70,000 bytes.
The comparison is finite. Oversized buffers are covered by the model and contracts only.

### Planted bugs

Each row describes two separate edits, one per public function. Each ordinary `bazel build //rmp`
left a return contract open. The unchanged sources built successfully before and after these edits.

| Functions | Writer mistake | Reader mistake |
|:--|:--|:--|
| Map count | Emit the array16 marker for map16 | Test for e0 instead of de |
| Array count | Lower the inline base by one | Accept a0 as an array |
| String length | Stop using inline lengths at 31 | Expect d8 instead of d9 |
| Binary length | Emit c5 instead of c4 | Expect c7 instead of c6 |
| Binary frame | Write a string length | Read a string length |
| String frame | Write a binary length | Read a binary length |

## Benchmarks

Nanoseconds per 1,000 calls to `read_str_from_slice`. The [shared loop](bench/src/times.rs) takes the
best of nine runs of a million reads on an AMD EPYC 7B12 Linux guest. Each input starts its payload with
a euro sign and fills the remainder with ASCII. Input construction is outside the measurement.

| Frame size | Rattle | Rust 1.97.1 + LTO | Rust + LTO + AVX2 |
|:--|--:|--:|--:|
| 11 bytes | 12,873 | 8,413 | 8,461 |
| 130 bytes | 23,004 | 14,265 | 16,643 |
| 2,051 bytes | 59,382 | 58,520 | 95,457 |

Rattle took about 53% and 61% longer than default Rust on the two smaller frames. It was within 2% of
default Rust for the large frame and faster there than Rust with AVX2 enabled. Results vary with machine load.

```bash
bazel run //bench
(cd bench/rust && cargo run --release)
(cd bench/rust && RUSTFLAGS="-C target-feature=+avx2" cargo run --release)
```

## FAQ

**Can a length reader succeed on a truncated message?** Yes. The byte `a3` announces three bytes of text.
The length reader succeeds on that byte alone. The complete string reader needs those three bytes too.

**Will the writer reproduce every input?** It always chooses a short header. An array count of one encoded as
`dc 00 01` reads back as one and writes as `91`. The recovery law starts from the value.

## Security

Review [SECURITY.md](SECURITY.md) before handling input. Bound counts before allocating or reading nested data.

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) and include the exact build result and comparison count.

## License and credits

[GPL-3.0-only](LICENSE). See [THIRD_PARTY.md](THIRD_PARTY.md) for the specification, rmp and the toolchain.
