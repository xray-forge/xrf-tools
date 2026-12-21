# xrf-lz4

Compresses and decompresses raw LZ4 blocks: no frame, size or checksum around the data.

```rust
use xrf_lz4::{Lz4Decoder, Lz4Encoder};

let source = b"[wpn_ak74]\r\nclass = WP_AK74\r\n[wpn_ak74u]\r\nclass = WP_AK74\r\n";
let mut encoder = Lz4Encoder::new();
let block = encoder.compress(source);
let mut target = vec![0; source.len()];

assert_eq!(Lz4Decoder::decompress_into(&block, &mut target).unwrap(), source.len());
assert_eq!(target, source);
```

- The caller stores the uncompressed size and any checksum; the block holds neither.
- Keep one `Lz4Encoder` per worker and reuse it. It holds about 260 KB of tables. Each block is independent of earlier
  ones.
- The encoder trades compression speed for smaller blocks that decode faster. It skips matches shorter than 6 bytes,
  although the format allows 4.
- `compress` panics on a source of 4 GiB or more. Data with no repeats compresses to a block longer than the source.
- `decompress_into` writes into the start of `target` and returns the number of bytes produced. It may write to bytes
  past that count. It returns an error when the block ends early, refers to a byte before the start, or does not fit
  in `target`.
- Blocks are standard LZ4: any LZ4 decoder reads them, though another encoder may produce different bytes.

The format constants are in [lz4_constants.rs](src/lz4_constants.rs). Match finding and copying come from
[xrf-lz77](../xrf-lz77/README.md).

Run `cargo test --locked -p xrf-lz4` from the repository root. `cargo bench -p xrf-lz4` measures its speed.
