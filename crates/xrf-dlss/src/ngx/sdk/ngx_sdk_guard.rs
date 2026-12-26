use std::ops::{Deref, DerefMut};
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::ngx::sdk::ngx_lock::NgxLock;
use crate::ngx::sdk::ngx_sdk::NgxSdk;

/// Guard for a call into a device's NGX: the SDK's own mutex, then NGX's process-wide lock, always in that order.
pub(crate) struct NgxSdkGuard<'a> {
  sdk: MutexGuard<'a, NgxSdk>,
  _ngx: MutexGuard<'static, ()>,
}

impl<'a> NgxSdkGuard<'a> {
  pub(crate) fn lock(sdk: &'a Mutex<NgxSdk>) -> Self {
    let sdk: MutexGuard<'a, NgxSdk> = sdk.lock().unwrap_or_else(PoisonError::into_inner);

    Self {
      sdk,
      _ngx: NgxLock::hold(),
    }
  }
}

impl Deref for NgxSdkGuard<'_> {
  type Target = NgxSdk;

  fn deref(&self) -> &NgxSdk {
    &self.sdk
  }
}

impl DerefMut for NgxSdkGuard<'_> {
  fn deref_mut(&mut self) -> &mut NgxSdk {
    &mut self.sdk
  }
}
