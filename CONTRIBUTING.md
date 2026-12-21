# Contributing

Send security reports through the [private channel](SECURITY.md). Use only synthetic examples in issues.

1. Identify the relevant rule in
   [the MessagePack specification](https://github.com/msgpack/msgpack/blob/8aa09e2a6a9180a49fc62ecfefe149f063cc5e4b/spec.md)
   and its model definition.
2. Include a positive case, a malformed case and a suffix that should remain untouched. Document any Rust difference.
3. Preserve the contracts and the round-trip theorem. Explain changes in the scope of the API.
4. Run the [quickstart](README.md#quickstart) on x86-64 Linux and report the build exit and test count.
   For performance changes, run both timing drivers on the same host.

Contribute under GPL-3.0-only. Record third-party material and licenses in [THIRD_PARTY.md](THIRD_PARTY.md).
