# xrf-bench

What the workspace's benches share: their runner, the types of [Criterion](https://docs.rs/criterion) they name, and the
generated data more than one crate measures. Add it as a dev-dependency.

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

`bench_main!` warms a bench up for one second and measures it for three; Criterion's flags change either for one run. It
saves under `target/criterion/<package>/<bench>/`. Criterion alone files a baseline by group and function, so two crates
benching a group of one name would compare against each other.

`cargo test --benches` runs every bench once, unmeasured, which checks its set-up and its assertions.

## Shared inputs

| Type                  | Input                                                                             |
| --------------------- | --------------------------------------------------------------------------------- |
| `BenchCorpus`         | Real files below the directory `XRF_BENCH_CORPUS` names; none when it is unset    |
| `SyntheticConfig`     | The text of one LTX config of any number of sections                              |
| `SyntheticConfigTree` | A `configs` tree of 8,000 sections in 362 files, written to the generated files   |
| `SyntheticPicture`    | A square picture's texels: gradients under noise, so no block is flat             |
| `BenchCalls`          | A call too short to time alone, run over a slice of inputs                        |

An input in one format belongs to the crate owning the format, behind its `fixtures` feature, where its tests and its
dependants' reach it too: a level's floor, collision form and detail grid in `xrf-level`, its hills as visuals in
`xrf-object-rawdata`, a skeleton in `xrf-ogf` and the motions it plays in `xrf-skeleton`. Files and noise come from
`xrf-testing`. An input one bench uses stays in that bench.

A crate's own benches reach its fixtures by a dev-dependency on itself, so no flag is needed to run them:

```toml
[dev-dependencies]
xrf-level = { workspace = true, features = ["fixtures"] }
```

## Checks

Run `cargo test --locked -p xrf-bench` from the repository root.

Sources: the [runner](src/bench_runner.rs), [corpus](src/bench_corpus.rs), [config](src/synthetic_config.rs),
[config tree](src/synthetic_config_tree.rs), [picture](src/synthetic_picture.rs) and [calls](src/bench_calls.rs).
