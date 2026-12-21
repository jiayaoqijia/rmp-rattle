# Sources and licenses

The new implementation, proofs, examples and comparison code use GPL-3.0-only.

- The [MessagePack specification](https://github.com/msgpack/msgpack/blob/8aa09e2a6a9180a49fc62ecfefe149f063cc5e4b/spec.md)
  supplies the wire format. This project models the four families independently.
- [rmp 0.8.15](https://github.com/3Hren/msgpack-rust/tree/cf880019f72e35a884659a9b29d9eb89b862670b/rmp) by
  Evgeny Safronov and contributors supplies the reference API and comparison implementation.
  Cargo fetches it for the Rust test and benchmark drivers under the [MIT license](licenses/rmp/LICENSE).
  The crate archive SHA-256 is `4ba8be72d372b2c9b35542551678538b562e7cf86c3315773cae48dfbfe7790c`.
- [Rattle and AnTT](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56)
  are separate build dependencies. Their licenses are in the linked repository.
