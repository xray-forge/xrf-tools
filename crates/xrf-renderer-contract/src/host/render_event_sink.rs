use crate::viewport::render_viewport_event::RenderViewportEvent;

/// Receiver of one viewport's events.
pub trait RenderEventSink: Send + 'static {
  /// Sends an event and returns whether anyone can still receive events.
  fn send(&self, event: RenderViewportEvent) -> bool;
}
