#![doc = include_str!("../README.md")]

mod bench_calls;
mod bench_corpus;
mod bench_runner;
mod corpus_file;
mod synthetic_config;
mod synthetic_config_tree;
mod synthetic_picture;

pub use criterion::measurement::WallTime;
pub use criterion::{BatchSize, BenchmarkGroup, BenchmarkId, Criterion, Throughput};

pub use crate::bench_calls::BenchCalls;
pub use crate::bench_corpus::BenchCorpus;
pub use crate::bench_runner::BenchRunner;
pub use crate::corpus_file::CorpusFile;
pub use crate::synthetic_config::SyntheticConfig;
pub use crate::synthetic_config_tree::SyntheticConfigTree;
pub use crate::synthetic_picture::SyntheticPicture;

/// Declares a bench's `main`: each function named runs in turn against one [`BenchRunner`] of this crate and bench.
#[macro_export]
macro_rules! bench_main {
  ($($bench:path),+ $(,)?) => {
    fn main() {
      let mut criterion: $crate::Criterion =
        $crate::BenchRunner::create(::core::env!("CARGO_PKG_NAME"), ::core::env!("CARGO_CRATE_NAME"));

      $($bench(&mut criterion);)+
      criterion.final_summary();
    }
  };
}
