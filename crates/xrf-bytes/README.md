# xrf-bytes

The numbers, counts and lengths a binary file stores: little-endian numbers in a byte slice, and the checks a count read
from a file and a length written to one need. It knows no format.

```rust
use xrf_bytes::{DeclaredCount, FormatWidth, LittleEndian};

# fn main() -> xrf_error::XrfResult {
let names = ["bip01", "bip01_head"];
let mut header = [0; 4];

LittleEndian::write_u32(&mut header, u32::narrow(names.len(), "bones")?);

let count = LittleEndian::read_u32(&header);
let bones: Vec<String> = DeclaredCount::new(count.into(), "bones").reserve(16, 1)?;

assert_eq!(bones.capacity(), 2);
# Ok(())
# }
```

## Numbers

`LittleEndian` reads and writes `u16`, `i16`, `u24`, `u32`, `f32` and a number of any width up to eight bytes at the
front of a slice. It panics on a slice shorter than the number, so check a file's length first.

## Counts and lengths

- `DeclaredCount` checks a count read from a file against the bytes left to hold its records. Reserving memory for a
  hostile count aborts the process instead of failing the parse. Understate the minimum record size: overstating it
  rejects valid input. `allocate_zeroed` returns a buffer to read that many bytes into, or an error when it cannot be
  allocated.
- `u8::narrow`, `u16::narrow` and `u32::narrow(value, what)`, from the `FormatWidth` trait, narrow a length on write. A
  bare `as` would silently truncate it.

Run `cargo test --locked -p xrf-bytes` from the repository root. `cargo bench -p xrf-bytes --bench bounds` measures the
checks.
