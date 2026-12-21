---
name: rmp-rattle
description: Use rmp-rattle to read and write MessagePack binary and UTF-8 values, length headers and container counts in Rattle, and prove that following bytes survive.
license: GPL-3.0-only
---

Read the [API](../../README.md#api) and [proof boundary](../../SOUNDNESS.md). Use the dependency label
`@rmp_rattle//rmp:rmp` in a consumer that already declares rmp_rattle. With the Awesome Rattle package tool
use `rattle-pkg add rmp` in an initialized project. Keep one shared compiler module.

- Use `rmp::read_bin` or `rmp::read_str_from_slice` for a complete borrowed value. The second result is the
  unconsumed input. Pass that exact slice to the next reader. Require emptiness if the input must end there.
- For headers alone, `read_map_len` counts pairs, `read_array_len` counts values, and `read_bin_len` and
  `read_str_len` count bytes. Confirm that a body is present and apply local limits before allocating.
- The length writers return fresh vectors. `write_bin` and `write_str` return an option because the byte
  length could exceed u32. Readers accept wider lengths than the writers choose.
- For proofs see [the recovery lemmas](../../rmp/specs/Laws.antt) and [checked caller](../../example/src/main.rt).
  A UTF-8 result needs the standard library predicate for the payload only. Arrays and maps need their own
  element parsers and bounds.

Run the [quickstart](../../README.md#quickstart) on x86-64 Linux. Keep proof verdicts separate from comparison
counts. This port is unaudited research software.
