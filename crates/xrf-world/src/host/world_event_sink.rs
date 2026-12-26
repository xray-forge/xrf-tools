use crate::contract::world_viewport_event::WorldViewportEvent;

/// Receiver of one viewport's world events, such as the channel its page attached with.
pub trait WorldEventSink: Send + 'static {
  /// Sends an event.
  fn send(&self, event: WorldViewportEvent);
}
