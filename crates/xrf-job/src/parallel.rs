//! Rayon items for parallel work on the pool installed around the caller.
//!
//! Rayon is a dependency of this crate alone. Pools are built only by [`crate::ExecutionPlan`] and, in tests, by
//! `xrf_job::testing` (feature `testing`).

pub use rayon::{
  Scope, ThreadPool, broadcast, current_num_threads, current_thread_index, in_place_scope, join, prelude, scope, spawn,
};
