# Proof boundary

## What the model describes

The [model](rmp/specs/Lib.antt) represents a buffer by a list of natural numbers.
The [implementation](rmp/src/lib.rt) gets the byte and count bounds from `u8` and `u32`.
Lengths on the wire come from this reading of the
[MessagePack specification](https://github.com/msgpack/msgpack/blob/8aa09e2a6a9180a49fc62ecfefe149f063cc5e4b/spec.md).
Markers in the table are hexadecimal. The model uses decimal literals.

| Family | In marker | 1 extra byte | 2 extra bytes | 4 extra bytes | Unit |
|:--|:--|:--|:--|:--|:--|
| map | 80–8f | — | de | df | pairs |
| array | 90–9f | — | dc | dd | items |
| string | a0–bf | d9 | da | db | bytes |
| binary | — | c4 | c5 | c6 | bytes |

For an inline count, subtract the low marker of the row. The other forms carry an unsigned big-endian
length. Each writer selects the first applicable column from the left. Each reader accepts any width
defined for that family. The reader rejects empty input, other markers and truncated length fields.

The standard permits implementations to choose how to handle malformed strings. This port takes the
strict UTF-8 option in `read_str_from_slice`. Applications that need raw bytes can use `read_str_len`
and check the length before splitting the remainder.

## Exact decisions

All public functions are total on their declared inputs with no additional caller preconditions.

- Each length writer fixes every output byte. The four length readers specify both outcomes, including
  the exact unconsumed bytes on success. The private `wide` helper takes only widths 1, 2 and 4.
  Every caller proves this condition. Before extracting an integer the helper checks that enough bytes remain.
- `write_bin` and `write_str` give the model's `frame` result. The result is absent exactly when the byte
  count exceeds the format's 32-bit maximum.
- `body` first requires a decoded header, then checks its count against the remaining length.
  It returns the indicated prefix and the entire suffix. `read_bin` specifies this decision in both directions.
- A successful `read_str_from_slice` supplies the exact `body` split and the standard library's `IsUtf8`
  predicate on the first part. On failure, **any** successful split must have invalid text.
  Thus a complete frame with valid UTF-8 must succeed. Bytes after the first frame need no UTF-8 check.

These contracts describe slice contents. Lifetimes bind borrowed data to the input. No clause specifies pointer
identity or a cost bound.

## Recovery

The [laws](rmp/specs/Laws.antt) cover all counts from zero through 4,294,967,295 and every suffix.
They use arithmetic to recover each count from big-endian bytes. The lemmas for the four families then establish
that the corresponding reader on an encoded header followed by any bytes returns the count and those same bytes.

For strings and binary values the proof applies that header law with the payload itself at the front of the suffix.
The list laws for taking and dropping exactly the payload length then yield both original parts. The string
law covers the raw split. The public reader additionally requires the payload to be valid UTF-8 for success.
The [example](example/src/main.rt) composes the actual binary functions and proves the returned pair or
the overlength failure for every input and suffix.

## Limits

The correspondence to the format table and the crate's API was reviewed by hand. The proofs establish the
contracts against this model. The Rust comparison measures agreement on the test inputs.
Its binary reference combines the crate's length reader with an explicit checked split. Allocation failure,
I/O errors and payloads above the wire size limit are outside the comparison.

The proofs assume the compiler, AnTT checker, standard library contracts, x86-64 Linux target and adequate
resources. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
describes the trust boundary. The test and timing programs use the Rust dialect and ordinary assertions.
No proof covers their assertions, performance, resource exhaustion, message authenticity or larger application logic.
