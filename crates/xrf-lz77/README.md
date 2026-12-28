# xrf-lz77

Finds repeated bytes and copies matches for LZ77-family codecs. Each codec decides how to choose and encode a match.

| Codec                                 | Window |
| ------------------------------------- | ------ |
| [xray-lzhuf](../xray-lzhuf/README.md) | 4 KB   |
| [xrf-lzo](../xrf-lzo/README.md)       | 48 KB  |
| [xrf-lz4](../xrf-lz4/README.md)       | 64 KB  |

```rust
use xrf_lz77::{MatchBytes, MatchChains};

let source = b"stalker stalker";
let mut chains = MatchChains::<4096>::new();

chains.start(source);

for position in 0..8 {
  chains.insert(source, position);
}

// The second word repeats the first, eight bytes back.
let start = chains.candidates(source, 8).next().unwrap();
let length = MatchBytes::common_prefix(&source[start..], &source[8..]);

assert_eq!((start, length), (0, 7));

let mut target = *b"stalker ........";

MatchBytes::copy(&mut target, start, 8, length);
assert_eq!(&target[..15], source);
```

## `MatchChains`

Hash chains of earlier positions, keyed by the next `LENGTH_MIN` bytes and returned newest first.

- `WINDOW` is the farthest distance back, a power of two up to 65,536.
- `LENGTH_MIN` is the codec's shortest match, 3 to 8 bytes, default 3.
- Candidates may share only the hash; compare each one.
- `start` switches to a new source without clearing the tables, so one value serves any number of small files. It
  panics on a source of 4 GiB or more.

## `MatchBytes`

- `common_prefix` compares 8 bytes, then 32 at a time.
- `copy` handles overlapping matches, where the length exceeds the distance. It may write up to 15 bytes past the copy,
  so the bytes after it must not be written yet. Nearer than 8 bytes it writes a repeated pattern a step at a time. It
  panics when `from` is not before `to` or the copy ends past the buffer.

Both are portable code that the compiler vectorizes on every target.

Run `cargo test --locked -p xrf-lz77` from the repository root. `cargo bench -p xrf-lz77 --bench matching` measures the
chains, comparisons and copies.
