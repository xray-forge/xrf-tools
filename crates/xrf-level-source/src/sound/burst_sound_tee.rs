use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xrf_error::{XrfError, XrfResult};

use crate::sound::BurstSoundFrame;

/// Copies burst sound frames off the live scene, armed for one burst at a time. Clones share it.
#[derive(Clone, Default)]
pub struct BurstSoundTee {
  armed: Arc<Mutex<Option<Sender<BurstSoundFrame>>>>,
}

impl BurstSoundTee {
  /// Receives every burst frame from now until disarmed.
  ///
  /// # Errors
  ///
  /// Returns an error while another burst is armed.
  pub fn arm(&self) -> XrfResult<Receiver<BurstSoundFrame>> {
    let mut armed = self.lock();

    if armed.is_some() {
      return Err(XrfError::new_invalid_error("Another burst records its sound"));
    }

    let (sender, frames) = mpsc::channel();

    *armed = Some(sender);

    Ok(frames)
  }

  /// Stops sending and closes the armed burst's receiver.
  pub fn disarm(&self) {
    *self.lock() = None;
  }

  /// Returns whether a burst is armed; sinks copy frames only then.
  pub fn is_armed(&self) -> bool {
    self.lock().is_some()
  }

  /// Sends `frame` to the armed burst, if any.
  pub fn send(&self, frame: BurstSoundFrame) {
    if let Some(sender) = self.lock().as_ref() {
      // A dropped burst's receiver is gone; it disarms as it goes.
      let _ = sender.send(frame);
    }
  }

  // The slot is replaced whole, so a poisoned one is still valid.
  fn lock(&self) -> MutexGuard<'_, Option<Sender<BurstSoundFrame>>> {
    self.armed.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
