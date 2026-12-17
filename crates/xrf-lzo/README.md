# xrf-lzo

Compresses and decompresses LZO1X, the codec an archive volume's compressed entries are stored in: the engine reads one
through `rtc_decompress`, and xrCompress writes them with `lzo1x_999_compress`.

```rust
use xrf_lzo::{LzoDecoder, LzoEncoder};

let source = b"[wpn_ak74]\r\nclass = WP_AK74\r\n[wpn_ak74u]\r\nclass = WP_AK74\r\n";
let mut encoder = LzoEncoder::new();
let stream = encoder.compress(source);
let mut target = vec![0; source.len()];

assert_eq!(LzoDecoder::decompress_into(&stream, &mut target).unwrap(), source.len());
assert_eq!(target, source);
```

- A stream holds neither its size nor a checksum: whoever stores it keeps both, as an archive's descriptor does
  ([xrf-archive](../xrf-archive/README.md)).
- Keep one `LzoEncoder` per worker. It holds about 260 KB of tables, and a stream never depends on the sources before
  it.
- The decoder rejects any malformed stream with an error and never reads or writes outside its slices.
- A stream need not match another encoder's byte for byte: any LZO1X decoder, the engine's included, reads it.
- A volume's file list and a thumbnail's preview are LZHUF, not LZO ([xrf-lzhuf](../xrf-lzhuf/README.md)).

The instructions are in [lzo_constants.rs](src/lzo_constants.rs). Finding and copying matches is shared with LZHUF in
[xrf-lz77](../xrf-lz77/README.md).

Run `cargo test --locked -p xrf-lzo` from the repository root, and `cargo bench -p xrf-lzo` for its speed.
