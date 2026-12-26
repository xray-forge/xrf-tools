use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;

use xrf_collections::HashMap;

use crate::vfs::cache::XrayCacheKey;
use crate::vfs::cache::flight::{XrayCacheFlight, XrayCacheFlightClaim, XrayCacheFlightGuard};

/// Loads in progress by key. It only coordinates them; [`XrayAssetCache`] decides which keys to coordinate, the
/// statistics, and what a released waiter does.
///
/// [`XrayAssetCache`]: crate::vfs::cache::xray_asset_cache::XrayAssetCache
#[derive(Debug, Default)]
pub(crate) struct XrayCacheFlights {
  in_progress: Mutex<HashMap<XrayCacheKey, Arc<XrayCacheFlight>>>,
}

impl XrayCacheFlights {
  /// Claims a key for this caller, with exactly one owner per key at a time.
  pub(crate) fn claim(&self, key: &XrayCacheKey) -> XrayCacheFlightClaim<'_> {
    let mut in_progress = self.lock();

    match in_progress.get(key) {
      // Waiting on a flight this thread owns would deadlock, so a nested load of the same key runs uncoordinated.
      Some(flight) if flight.owner == thread::current().id() => XrayCacheFlightClaim::Reentrant,
      Some(flight) => XrayCacheFlightClaim::Waiting(Arc::clone(flight)),
      None => {
        in_progress.insert(key.clone(), Arc::new(XrayCacheFlight::new()));

        XrayCacheFlightClaim::Owned(XrayCacheFlightGuard {
          flights: self,
          key: key.clone(),
        })
      }
    }
  }

  /// Ends one flight and releases its waiters, after unlocking the map so that a woken waiter can claim at once.
  pub(super) fn release(&self, key: &XrayCacheKey) {
    let flight: Option<Arc<XrayCacheFlight>> = self.lock().remove(key);

    if let Some(flight) = flight {
      flight.finish();
    }
  }

  fn lock(&self) -> MutexGuard<'_, HashMap<XrayCacheKey, Arc<XrayCacheFlight>>> {
    self.in_progress.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
