use xrf_collections::HashMap;
use xrf_renderer_contract::{RenderRetainId, RenderViewportId};

/// The window each attached viewport draws into, and each retain was taken for, by the label its page named.
#[derive(Default)]
pub(crate) struct ViewportWindows {
  viewports: HashMap<RenderViewportId, String>,
  retains: HashMap<RenderRetainId, String>,
}

impl ViewportWindows {
  /// Records that a viewport draws into a window.
  pub(crate) fn insert(&mut self, viewport: RenderViewportId, window: &str) {
    self.viewports.insert(viewport, window.to_string());
  }

  /// Forgets a viewport, answering the window it drew into, if any held it.
  pub(crate) fn remove(&mut self, viewport: RenderViewportId) -> Option<String> {
    self.viewports.remove(&viewport)
  }

  /// Records that a window's page retains the renderer.
  pub(crate) fn insert_retain(&mut self, retain: RenderRetainId, window: &str) {
    self.retains.insert(retain, window.to_string());
  }

  /// Whether the page of the window labelled `window` took `retain`.
  pub(crate) fn is_retained_by(&self, retain: RenderRetainId, window: &str) -> bool {
    self.retains.get(&retain).is_some_and(|label| label == window)
  }

  /// Forgets a retain, answering the window it was taken for, if any retained it.
  pub(crate) fn remove_retain(&mut self, retain: RenderRetainId) -> Option<String> {
    self.retains.remove(&retain)
  }

  /// Forgets every viewport drawn into a window, answering them in the order they were attached.
  pub(crate) fn take_window(&mut self, window: &str) -> Vec<RenderViewportId> {
    Self::take_where(&mut self.viewports, |label| label == window)
  }

  /// Forgets every retain a window's page took, answering them in the order they were taken.
  pub(crate) fn take_window_retains(&mut self, window: &str) -> Vec<RenderRetainId> {
    Self::take_where(&mut self.retains, |label| label == window)
  }

  /// Forgets every viewport and retain, answering each in the order it was attached or taken.
  pub(crate) fn take_all(&mut self) -> (Vec<RenderViewportId>, Vec<RenderRetainId>) {
    (
      Self::take_where(&mut self.viewports, |_| true),
      Self::take_where(&mut self.retains, |_| true),
    )
  }

  fn take_where<K: Copy + Ord>(entries: &mut HashMap<K, String>, is_taken: impl Fn(&str) -> bool) -> Vec<K> {
    let mut taken: Vec<K> = Vec::new();

    entries.retain(|key, label| {
      let is_taken: bool = is_taken(label);

      if is_taken {
        taken.push(*key);
      }

      !is_taken
    });

    taken.sort();

    taken
  }
}
