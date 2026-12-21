# Security

This library is unaudited research software. Keep it out of production. Report a security concern privately via
[GitHub](https://github.com/jiayaoqijia/rmp-rattle/security/advisories/new). Include the revisions, synthetic
input and observed and expected behavior. Keep credentials, keys, personal data and live traffic out of reports.

## Handling input

- Header readers return the declared length even if there is no body. Bound lengths before allocating.
  A map count is in pairs. Check multiplication and offset arithmetic.
- Use the complete binary and string readers to check for truncation. Limit the size of text before validation.
  The string reader rejects malformed UTF-8. It does no normalization or content filtering.
- Each reader returns a suffix. Check it for emptiness if trailing bytes must be forbidden.
- More than one header can describe the same count. If an application needs shortest encodings, compare
  the consumed bytes with the corresponding writer's output.
- An array or map header says nothing about the contents. Apply appropriate depth and size limits in callers.
  No parser here checks nested items, map keys or duplicate keys.

Read the [proof boundary](SOUNDNESS.md) before relying on a contract.
