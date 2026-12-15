use std::sync::atomic::{AtomicUsize, Ordering};

use xrf_error::{XrfError, XrfResult};
use xrf_job::parallel::prelude::*;

use crate::compile::compile_pipeline::CompilePipeline;

#[test]
fn gives_each_part_once_in_order_with_parallel_work_inside() -> XrfResult {
  for count in [0, 1, 2, 50] {
    let begun: AtomicUsize = AtomicUsize::new(0);
    let sums: Vec<usize> = CompilePipeline::run(count, |part| {
      begun.fetch_add(1, Ordering::Relaxed);

      Ok((0..=part * 100).into_par_iter().sum())
    })?;

    assert_eq!(
      sums,
      (0..count).map(|part| (0..=part * 100).sum()).collect::<Vec<usize>>()
    );
    assert_eq!(begun.into_inner(), count);
  }

  Ok(())
}

#[test]
fn begins_no_part_after_one_fails() {
  let begun: AtomicUsize = AtomicUsize::new(0);
  let failed: XrfResult<Vec<()>> = CompilePipeline::run(10_000, |_| {
    begun.fetch_add(1, Ordering::Relaxed);

    Err(XrfError::internal("refused"))
  });

  assert!(failed.is_err());
  // Those in flight with the first to fail may have begun.
  assert!(begun.into_inner() <= CompilePipeline::IN_FLIGHT);
}
