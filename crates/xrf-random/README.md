# xrf-random

Repeatable random numbers for simulations: the same seed gives the same numbers on every machine and run, on any
number of threads, in any draw order.

`RandomStream::new(seed, address)` creates the stream at a `RandomAddress`: what the numbers decide (`domain`), for
which entity, and at which step. Draws (`next_u64`, `next_u32`, `next_f32` and `next_f64` in `[0, 1)`, unbiased
`below`, and `chance`) use exact integer arithmetic. Streams keep no shared state, so a save stores only the seed and a
stream is created where it is needed:

```rust
use xrf_random::{RandomAddress, RandomStream};

const MOVEMENT: u64 = RandomAddress::domain("alife.movement");

let mut stream = RandomStream::new(0x5eed, RandomAddress { domain: MOVEMENT, entity: 412, step: 9_120 });
let turn: u64 = stream.below(3);
```

The generator is counter-based, Philox4x64-10 (`Philox4x64`), so each draw depends only on seed and address, not on
the order of other draws. It is checked against Random123's known answers and C++26's `std::philox4x64` check. It is
not cryptographic.

## Checks

Run `cargo test --locked -p xrf-random` from the repository root.
