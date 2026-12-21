# xrf-hash

Every hash the workspace computes, and the one crate that depends on `xxhash-rust`, `crc32fast` and `rustc-hash`: other
crates take their hashes from here and declare none of them.

**Start here.** Pick the hash by what it names, not by speed alone:

| Type                             | Is                                                                                                                         |
| -------------------------------- | -------------------------------------------------------------------------------------------------------------------------- |
| `ContentKey`, `ContentKeyHasher` | XXH3-128 of content, of several inputs (`of_parts`), or streamed: what names a file, its derived data or a build's sources |
| `ContentGuid`                    | The `ContentKey` of what a build wrote, the GUID it gives that content                                                     |
| `Crc32`, `Crc32Hasher`           | The CRC-32 the engine's formats record beside the bytes they check                                                         |
| `Fnv1a`                          | 64-bit FNV-1a, computed at compile time, for names the tools give                                                          |
| `FxHasher`, `FxBuildHasher`      | `rustc-hash`'s Fx, for map keys and values hashed in memory (`std::hash::Hash`)                                            |
| `DigestHex`                      | A digest written as lowercase hexadecimal digits, as names and records carry it                                            |

```rust
use std::hash::BuildHasher;

use xrf_hash::{ContentKey, Crc32, DigestHex, Fnv1a, FxBuildHasher};

assert_eq!(DigestHex(&ContentKey::of(b"level.cform")).to_string().len(), 32);
assert_eq!(Crc32::of(b"123456789"), 0xCBF4_3926);

const DOMAIN: u64 = Fnv1a::of(b"alife.movement");

assert_ne!(DOMAIN, Fnv1a::of(b"alife.encounter"));
assert_eq!(FxBuildHasher.hash_one("wpn_ak74"), FxBuildHasher.hash_one("wpn_ak74"));
```

- **Content keys.** `ContentKey` takes about 0.09 of SHA-256's time, but content can be crafted to share a key, so a key
  is never proof of what it names: what is read under it is checked as any other read.
- **Content GUIDs.** `ContentGuid` is the identity a build gives content it wrote, so a rebuild of the same input keeps
  its GUID. It names content and never vouches for it. Write the content with its own GUID field nil; the engine
  compares that field, not the bytes behind it. `ContentGuid::of(bytes)` hashes a buffer; as a `Write`, or through
  `update` and `finish`, it takes the content as a chunk writer streams it.
- **In memory.** Hash a value for a lookup with `FxHasher`, never `std::hash::DefaultHasher`, which Clippy refuses: Fx
  is built for the short names, indices and handles the workspace keys by, and nothing here chooses keys against it. Its
  output may change with `rustc-hash`'s version, so never write it to a file.
- **Written down.** A hash a file or another process reads (a GUID, a digest, a domain) is `ContentGuid`, `Fnv1a` or a
  `ContentKey`, whose values are fixed by their algorithms; each has a test pinning a published value.

## Checks

Run `cargo test --locked -p xrf-hash` from the repository root, and `cargo bench -p xrf-hash` for what a content GUID
costs whole and streamed.

Sources: [content hashes](src/content), [checksums](src/checksum) and [exports](src/lib.rs).
