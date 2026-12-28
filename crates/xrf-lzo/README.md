# xrf-lzo

Compresses and decompresses LZO1X, the codec of compressed entries in archive volumes. The engine reads these entries
with `rtc_decompress`; xrCompress writes them with `lzo1x_999_compress`.

```rust
use xrf_lzo::{LzoDecoder, LzoEncoder};

let source = b"[wpn_ak74]\r\nclass = WP_AK74\r\n[wpn_ak74u]\r\nclass = WP_AK74\r\n";
let mut encoder = LzoEncoder::new();
let stream = encoder.compress(source);
let mut target = vec![0; source.len()];

assert_eq!(LzoDecoder::decompress_into(&stream, &mut target).unwrap(), source.len());
assert_eq!(target, source);
```

- The caller stores the uncompressed size and any checksum; the stream holds neither. An archive keeps both in the
  entry descriptor ([xray-archive](../xray-archive/README.md)).
- Keep one `LzoEncoder` per worker and reuse it. It holds about 260 KB of tables. Each stream is independent of earlier
  ones.
- `compress` panics on a source of 4 GiB or more. Data with no repeats compresses to a stream longer than the source.
- `decompress_into` writes into the start of `target` and returns the number of bytes produced. It may write to bytes
  past that count. It returns an error when the stream ends early, has a malformed end marker or bytes after it,
  refers to a byte before the start, or does not fit in `target`.
- Streams are standard LZO1X: any LZO1X decoder reads them, the engine's included, though another encoder may produce
  different bytes.
- A volume's file list and a thumbnail's preview use LZHUF, not LZO ([xray-lzhuf](../xray-lzhuf/README.md)).

The instruction encoding is in [lzo_constants.rs](src/lzo_constants.rs). Match finding and copying come from
[xrf-lz77](../xrf-lz77/README.md).

Run `cargo test --locked -p xrf-lzo` from the repository root. `cargo bench -p xrf-lzo` measures its speed.
