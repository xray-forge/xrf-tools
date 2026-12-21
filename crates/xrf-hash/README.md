# xrf-hash

Provides every hash the workspace computes. It is the only crate that depends on `xxhash-rust`, `crc32fast` and
`rustc-hash`; other crates take their hashes from here.

Choose a hash by what it identifies:

| Type                             | Algorithm       | Use                                                                                    |
| -------------------------------- | --------------- | -------------------------------------------------------------------------------------- |
| `ContentKey`, `ContentKeyHasher` | XXH3-128        | Names a file, data derived from it, or a build's sources; whole, in parts, or streamed |
| `ContentGuid`                    | XXH3-128        | The GUID a build gives content it wrote                                                |
| `Crc32`, `Crc32Hasher`           | CRC-32 (IEEE)   | The checksum engine formats store beside the bytes they check                          |
| `Fnv1a`                          | 64-bit FNV-1a   | Names the tools define, computed at compile time                                       |
| `FxHasher`, `FxBuildHasher`      | `rustc-hash` Fx | Map keys and other in-memory hashing through `std::hash::Hash`                         |
| `DigestHex`                      | -               | Formats a digest as lowercase hexadecimal, two digits per byte                         |

```rust
use std::hash::BuildHasher;

use xrf_hash::{ContentKey, Crc32, DigestHex, Fnv1a, FxBuildHasher};

assert_eq!(DigestHex(&ContentKey::of(b"level.cform")).to_string().len(), 32);
assert_eq!(Crc32::of(b"123456789"), 0xCBF4_3926);

const DOMAIN: u64 = Fnv1a::of(b"alife.movement");

assert_ne!(DOMAIN, Fnv1a::of(b"alife.encounter"));
assert_eq!(FxBuildHasher.hash_one("wpn_ak74"), FxBuildHasher.hash_one("wpn_ak74"));
```

## Content keys

`ContentKey::of` returns the 16 little-endian bytes of XXH3-128. `of_parts` prefixes each part with its length, so
moving bytes between parts changes the key. `ContentKeyHasher` gives the same key as `of` for content fed in pieces.

A key costs under a tenth of SHA-256's time, but content can be crafted to collide. A key never proves what it names:
validate data read under a key as any other read.

## Content GUIDs

`ContentGuid` is the `ContentKey` of what a build wrote, so rebuilding the same input keeps the same GUID. It names
content and never vouches for it.

- Write the content with its own GUID field set to nil. The engine compares that field, not the bytes behind it.
- `ContentGuid::of(bytes)` hashes a buffer.
- As a `Write`, or through `update` and `finish`, it hashes content as a chunk writer streams it.

## In-memory and persisted hashes

Hash in-memory values with `FxHasher`. Clippy refuses `std::hash::DefaultHasher`. Fx is fast for the short names,
indices and handles the workspace uses as keys, and nothing here takes keys from an adversary. Its output may change
between `rustc-hash` versions, so never write it to a file.

A hash that a file or another process reads (a GUID, a digest, a domain constant) uses `ContentGuid`, `Fnv1a` or
`ContentKey`. Their values are fixed by the algorithm, and tests pin published reference values.

## Checks

Run `cargo test --locked -p xrf-hash` from the repository root. `cargo bench -p xrf-hash` times content keys and
GUIDs over whole and streamed input, and the checksums.

Sources: [content hashes](src/content), [checksums](src/checksum) and [exports](src/lib.rs).
