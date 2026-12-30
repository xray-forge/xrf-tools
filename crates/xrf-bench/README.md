# xrf-bench

Shared support for the workspace's benches: the runner, the [Criterion](https://docs.rs/criterion) types they name, and
generated data measured by more than one crate. Add it as a dev-dependency.

## Write a bench

Copy this to `benches/<what>.rs` and name it in the manifest:

```rust
//! What tripling a run of numbers costs, over numbers made here.

use std::hint::black_box;

use xrf_bench::{Criterion, Throughput, bench_main};

fn bench_tripling(criterion: &mut Criterion) {
  let numbers: Vec<u32> = (0..4_096).collect();
  let triple = |numbers: &[u32]| numbers.iter().map(|number| number * 3).collect::<Vec<u32>>();

  assert_eq!(triple(&numbers)[4_095], 12_285, "every number tripled");

  let mut group = criterion.benchmark_group("tripling");

  group.throughput(Throughput::Elements(numbers.len() as u64));
  group.bench_function("collect", |bencher| {
    bencher.iter(|| black_box(triple(black_box(&numbers))));
  });
  group.finish();
}

bench_main!(bench_tripling);
```

```toml
[dev-dependencies]
xrf-bench = { workspace = true }

[[bench]]
name = "tripling"
harness = false
```

- The header says what is measured and over which input, with the sizes that make it like a shipped one.
- Set up and check outside the measurement: an assertion shows the code under test did its work.
- A call whose input it consumes takes a fresh one through `iter_batched`, so the copy is not timed.
- A call of milliseconds takes `group.sample_size(20)`, or 10 when it takes tens of them.

## Run

```sh
cargo bench -p xrf-ltx --bench document -- --save-baseline before
cargo bench -p xrf-ltx --bench document -- --baseline before
```

`bench_main!` warms a bench up for one second and measures it for three, unless Criterion's flags say otherwise. It
saves under `target/criterion/<package>/<bench>/`, so groups of one name in two crates do not compare against each
other.

`cargo test --benches` runs every bench once, unmeasured, which checks its set-up and its assertions.

## Shared inputs

| Type                  | Input                                                                           |
| --------------------- | ------------------------------------------------------------------------------- |
| `BenchCorpus`         | Real files below the directory `XRF_BENCH_CORPUS` names; none when it is unset  |
| `SyntheticConfig`     | The text of one LTX config of any number of sections                            |
| `SyntheticConfigTree` | A `configs` tree of 8,000 sections in 363 files, written to the generated files |
| `SyntheticPicture`    | A square picture's texels: gradients under noise, so no block is flat           |
| `BenchCalls`          | A call too short to time alone, run over a slice of inputs                      |

An input in one format belongs to the crate owning the format, behind its `fixtures` feature, where tests reach it too.
`xray-level` has a level's floor, collision form and detail grid, `xray-object-rawdata` its hills as visuals, `xray-ogf`
a skeleton and `xray-skeleton` the motions it plays. Files and noise come from `xrf-testing`. An input one bench uses
stays in that bench.

A crate's own benches reach its fixtures by a dev-dependency on itself, so no flag is needed to run them:

```toml
[dev-dependencies]
xray-level = { workspace = true, features = ["fixtures"] }
```

## Checks

Run `cargo test --locked -p xrf-bench` from the repository root.
