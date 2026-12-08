# xrf-units

The workspace's units: durations as whole milliseconds on the wire, sizes as bytes, both rendered the way the UI's
`@xrf/format` renders them, and the wall clock.

## Durations

Runtime durations are `Duration`. A serialized one is whole `u64` milliseconds, through
`#[serde(with = "xrf_units::duration_ms")]`, `optional_duration_ms` (`null` when unmeasured) or `duration_ms_vec`.
[A workspace scan](src/tests/duration_wire_format.rs) fails for a `Duration` or `Option<Duration>` field of a
`Serialize` type without one of these.

```rust
use std::time::Duration;

use serde::Serialize;
use xrf_units::format_duration;

#[derive(Serialize)]
struct Measured {
  #[serde(with = "xrf_units::duration_ms")]
  duration: Duration,
}

assert_eq!(
  serde_json::to_string(&Measured { duration: Duration::from_millis(742) }).unwrap(),
  r#"{"duration":742}"#
);
assert_eq!(format_duration(Duration::from_millis(3240)), "3.2 s");
```

- `duration_to_millis` saturates at `u64::MAX`.
- `format_duration` renders `742 ms`, `3.2 s` or `1 m 12 s`.

## Sizes

Sizes are `u64` bytes. `BYTES_PER_KILOBYTE` and its siblings are binary (1024); `megabytes_to_bytes` saturates.

- `format_bytes` renders `512 B`, `1.5 KB` or `1.17 GB`.
- `format_bytes_pair` renders two sizes for comparison in the larger one's unit.

## The wall clock

`wall_clock_millis` is the wall clock in milliseconds since the Unix epoch, or zero for a clock set before it.

## Checks

Run `cargo test --locked -p xrf-units`; `cargo bench -p xrf-units --bench units` times the formatters.
