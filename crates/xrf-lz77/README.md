# xrf-lz77

Finds and copies the repeated bytes an LZ77 codec replaces with references to earlier ones. Three codecs build on it:
[xrf-lzhuf](../xrf-lzhuf/README.md) over a 4 KB window, [xrf-lzo](../xrf-lzo/README.md) over 48 KB and
[xrf-lz4](../xrf-lz4/README.md) over 64 KB. How a match is chosen and written is each codec's own.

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

- `MatchChains` links the positions whose next bytes hash alike, newest first: three of them, or as many as the shortest
  match its codec takes. `start` forgets an earlier source without clearing the tables, so one value serves any number
  of small files.
- `MatchBytes` compares and copies in steps of 8 to 32 bytes, which the compiler turns into vector instructions on
  every target, so neither needs code of its own per processor.

Run `cargo test --locked -p xrf-lz77` from the repository root.
