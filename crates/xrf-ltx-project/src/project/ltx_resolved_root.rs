use std::sync::{Arc, Mutex, OnceLock};

use xrf_error::XrfResult;
use xrf_ltx::LtxResolution;

/// Cell of one root's resolution, produced once even when several threads ask for it together.
///
/// A [`OnceLock`] alone would keep one value but let every racing thread read and lower the whole include graph.
#[derive(Debug, Default)]
pub(crate) struct LtxResolvedRoot {
  value: OnceLock<Arc<LtxResolution>>,
  /// Lock held while a value is produced, so racing threads wait for the first.
  ///
  /// It guards no state, so its poison is ignored: a panic inside a resolution leaves nothing inconsistent.
  gate: Mutex<()>,
}

impl LtxResolvedRoot {
  /// Returns the resolved value, calling `produce` when there is none yet.
  ///
  /// # Errors
  ///
  /// Returns the error of `produce`, which is not remembered, so the next caller tries again.
  pub(crate) fn get_or_try_init<F>(&self, produce: F) -> XrfResult<Arc<LtxResolution>>
  where
    F: FnOnce() -> XrfResult<Arc<LtxResolution>>,
  {
    if let Some(resolved) = self.value.get() {
      return Ok(Arc::clone(resolved));
    }

    let _guard = self.gate.lock().unwrap_or_else(|poisoned| poisoned.into_inner());

    // The thread that held the gate before may have produced the value.
    if let Some(resolved) = self.value.get() {
      return Ok(Arc::clone(resolved));
    }

    // A failure returns before the cell is set, so the next caller tries again.
    let resolved: Arc<LtxResolution> = produce()?;

    Ok(Arc::clone(self.value.get_or_init(|| resolved)))
  }
}

#[cfg(test)]
mod test {
  use std::sync::atomic::{AtomicUsize, Ordering};
  use std::sync::{Arc, Barrier};
  use std::thread;

  use xrf_error::{XrfError, XrfResult};
  use xrf_ltx::{Ltx, LtxResolution};

  use crate::project::LtxResolvedRoot;

  #[test]
  fn produces_once_however_many_threads_ask_at_the_same_time() {
    let root: Arc<LtxResolvedRoot> = Arc::new(LtxResolvedRoot::default());
    let produced: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    // Every thread is inside `get_or_try_init` before any may finish, the race a `OnceLock` alone loses.
    let barrier: Arc<Barrier> = Arc::new(Barrier::new(8));

    let workers: Vec<_> = (0..8)
      .map(|_| {
        let (root, produced, barrier) = (Arc::clone(&root), Arc::clone(&produced), Arc::clone(&barrier));

        thread::spawn(move || {
          barrier.wait();

          root
            .get_or_try_init(|| {
              produced.fetch_add(1, Ordering::SeqCst);

              Ok(Arc::new(LtxResolution::new_plain(Ltx::read_from_str(
                "[section]\nkey = value\n",
              )?)))
            })
            .expect("the root to resolve")
        })
      })
      .collect();

    let resolved: Vec<Arc<LtxResolution>> = workers.into_iter().map(|it| it.join().expect("no panic")).collect();

    assert_eq!(
      produced.load(Ordering::SeqCst),
      1,
      "one resolution for eight racing readers"
    );

    for value in &resolved {
      assert!(Arc::ptr_eq(value, &resolved[0]), "every reader to answer one value");
      assert_eq!(value.ltx.get_from("section", "key"), Some("value"));
    }
  }

  #[test]
  fn a_failure_is_not_remembered() -> XrfResult {
    let root: LtxResolvedRoot = LtxResolvedRoot::default();

    assert!(
      root
        .get_or_try_init(|| Err(XrfError::invalid("the source was unreachable")))
        .is_err()
    );

    let resolved: Arc<LtxResolution> = root.get_or_try_init(|| {
      Ok(Arc::new(LtxResolution::new_plain(Ltx::read_from_str(
        "[later]\nkey = ok\n",
      )?)))
    })?;

    assert_eq!(resolved.ltx.get_from("later", "key"), Some("ok"));

    Ok(())
  }
}
