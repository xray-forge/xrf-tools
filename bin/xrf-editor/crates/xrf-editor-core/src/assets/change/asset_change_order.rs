use std::panic::{self, AssertUnwindSafe};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::assets::change::AssetChangeTicket;
use crate::assets::change::asset_change_order_state::AssetChangeOrderState;
use crate::assets::change::asset_change_work::AssetChangeWork;

/// Delivers change events in the order their changes were published.
///
/// An event is delivered once every earlier one was, by the thread already delivering, so no thread waits on another.
#[derive(Default)]
pub(crate) struct AssetChangeOrder {
  state: Mutex<AssetChangeOrderState>,
}

impl AssetChangeOrder {
  /// Runs `publish` and, when it returns `true` for a published change, issues the next ticket under the same lock, so
  /// tickets follow the publication order.
  ///
  /// `publish` must not wait on the worker pool, since every delivery waits on this lock.
  pub(crate) fn issue<T, E>(
    self: &Arc<Self>,
    publish: impl FnOnce() -> Result<(T, bool), E>,
  ) -> Result<(T, Option<AssetChangeTicket>), E> {
    let mut state: MutexGuard<'_, AssetChangeOrderState> = self.lock();
    let (published, is_changed) = publish()?;

    Ok((published, is_changed.then(|| self.take_place(&mut state))))
  }

  /// Issues the next ticket for an event without a change, such as a derivation finishing after its commit.
  pub(crate) fn issue_next(self: &Arc<Self>) -> AssetChangeTicket {
    self.take_place(&mut self.lock())
  }

  fn take_place(self: &Arc<Self>, state: &mut AssetChangeOrderState) -> AssetChangeTicket {
    state.issued += 1;

    AssetChangeTicket::new(Arc::clone(self), state.issued - 1)
  }

  /// Queues a delivery under `number` and runs every one whose turn has come. When another thread is already
  /// delivering, that thread runs this one too.
  pub(crate) fn file(&self, number: u64, delivery: Option<AssetChangeWork>) {
    let mut state: MutexGuard<'_, AssetChangeOrderState> = self.lock();

    state.ready.insert(number, delivery);

    if state.is_delivering {
      return;
    }

    state.is_delivering = true;

    loop {
      let next: u64 = state.delivered;
      let Some(delivery) = state.ready.remove(&next) else {
        state.is_delivering = false;

        return;
      };

      state.delivered += 1;

      drop(state);

      // A panicking delivery must not stop the later ones, which no other thread would run.
      if let Some(delivery) = delivery
        && panic::catch_unwind(AssertUnwindSafe(delivery)).is_err()
      {
        log::error!("Delivering a change event panicked");
      }

      state = self.lock();
    }
  }

  /// Locks the state, ignoring poison: no delivery runs under the lock.
  fn lock(&self) -> MutexGuard<'_, AssetChangeOrderState> {
    self.state.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
