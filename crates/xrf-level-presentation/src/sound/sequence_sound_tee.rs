use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xrf_error::{XrfError, XrfResult};

use crate::sound::SequenceSoundFrame;

/// Copies sound frames to the one armed sequence; clones share it.
#[derive(Clone, Default)]
pub struct SequenceSoundTee {
  armed: Arc<Mutex<Option<Sender<SequenceSoundFrame>>>>,
}

impl SequenceSoundTee {
  /// Arms the tee and returns the receiver of every sequence frame until it is disarmed.
  ///
  /// # Errors
  ///
  /// Returns an error while another sequence is armed.
  pub fn arm(&self) -> XrfResult<Receiver<SequenceSoundFrame>> {
    let mut armed = self.lock();

    if armed.is_some() {
      return Err(XrfError::invalid("Another sequence records its sound"));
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
      // Sending fails only when the sequence dropped its receiver, which also disarms the tee.
      let _ = sender.send(frame);
    }
  }

  // A poisoned lock is safe to use: the slot is replaced whole.
  fn lock(&self) -> MutexGuard<'_, Option<Sender<SequenceSoundFrame>>> {
    self.armed.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
