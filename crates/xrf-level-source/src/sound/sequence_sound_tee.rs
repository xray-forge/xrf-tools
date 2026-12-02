use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xrf_error::{XrfError, XrfResult};

use crate::sound::SequenceSoundFrame;

/// Copies sequence sound frames off the live scene, armed for one sequence at a time. Clones share it.
#[derive(Clone, Default)]
pub struct SequenceSoundTee {
  armed: Arc<Mutex<Option<Sender<SequenceSoundFrame>>>>,
}

impl SequenceSoundTee {
  /// Receives every sequence frame from now until disarmed.
  ///
  /// # Errors
  ///
  /// Returns an error while another sequence is armed.
  pub fn arm(&self) -> XrfResult<Receiver<SequenceSoundFrame>> {
    let mut armed = self.lock();

    if armed.is_some() {
      return Err(XrfError::new_invalid_error("Another sequence records its sound"));
    }

    let (sender, frames) = mpsc::channel();

    *armed = Some(sender);

    Ok(frames)
  }

  /// Stops sending and closes the armed sequence's receiver.
  pub fn disarm(&self) {
    *self.lock() = None;
  }

  /// Returns whether a sequence is armed; sinks copy frames only then.
  pub fn is_armed(&self) -> bool {
    self.lock().is_some()
  }

  /// Sends `frame` to the armed sequence, if any.
  pub fn send(&self, frame: SequenceSoundFrame) {
    if let Some(sender) = self.lock().as_ref() {
      // A dropped sequence's receiver is gone; it disarms as it goes.
      let _ = sender.send(frame);
    }
  }

  // The slot is replaced whole, so a poisoned one is still valid.
  fn lock(&self) -> MutexGuard<'_, Option<Sender<SequenceSoundFrame>>> {
    self.armed.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
