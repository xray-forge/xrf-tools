use crate::control::server::events::audio_event::AudioEvent;

/// Receiver of [`AudioEvent`]s, called on the control thread, so it must return quickly.
pub trait AudioEventSink: Send + 'static {
  fn send(&mut self, event: AudioEvent);
}

impl<F: FnMut(AudioEvent) + Send + 'static> AudioEventSink for F {
  fn send(&mut self, event: AudioEvent) {
    self(event);
  }
}
