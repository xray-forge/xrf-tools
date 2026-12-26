use crate::vfs::cache::XrayCacheKey;
use crate::vfs::cache::flight::XrayCacheFlights;

/// Ends the owner's flight when dropped, also when the load panics, so waiters are never left blocked.
pub(crate) struct XrayCacheFlightGuard<'a> {
  pub(super) flights: &'a XrayCacheFlights,
  pub(super) key: XrayCacheKey,
}

impl Drop for XrayCacheFlightGuard<'_> {
  fn drop(&mut self) {
    self.flights.release(&self.key);
  }
}
