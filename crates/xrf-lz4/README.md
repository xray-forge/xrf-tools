# xrf-lz4

Compresses and decompresses LZ4 blocks, the format every LZ4 library calls a raw block: no frame, no size and no
checksum around it.

```rust
use xrf_lz4::{Lz4Decoder, Lz4Encoder};

let source = b"[wpn_ak74]\r\nclass = WP_AK74\r\n[wpn_ak74u]\r\nclass = WP_AK74\r\n";
let mut encoder = Lz4Encoder::new();
let block = encoder.compress(source);
let mut target = vec![0; source.len()];

assert_eq!(Lz4Decoder::decompress_into(&block, &mut target).unwrap(), source.len());
assert_eq!(target, source);
```

- A block holds neither its size nor a checksum: whoever stores it keeps both.
- Keep one `Lz4Encoder` per worker. It holds about 260 KB of tables, and a block never depends on the sources before
  it.
- The encoder takes its time so that the decoder need not. It passes over matches too short to be worth a reader's
  while, and its blocks come out both smaller and faster to read than the reference library's fast mode makes them.
- The decoder rejects any malformed block with an error and never reads or writes outside its slices.
- A block need not match another encoder's byte for byte: any LZ4 decoder reads it.

The format is in [lz4_constants.rs](src/lz4_constants.rs). Finding and copying matches is shared with the X-Ray codecs
in [xrf-lz77](../xrf-lz77/README.md).

Run `cargo test --locked -p xrf-lz4` from the repository root, and `cargo bench -p xrf-lz4` for its speed.
