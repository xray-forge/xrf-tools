use xrf_collections::HashMap;
use xrf_renderer_contract::{RenderRetainId, RenderViewportId};

/// Window label of each attached viewport and each retain.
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

  /// Forgets a viewport and returns the window it drew into, if any.
  pub(crate) fn remove(&mut self, viewport: RenderViewportId) -> Option<String> {
    self.viewports.remove(&viewport)
  }

  /// Records that a window's page retains the renderer.
  pub(crate) fn insert_retain(&mut self, retain: RenderRetainId, window: &str) {
    self.retains.insert(retain, window.to_string());
  }

  /// Returns whether the page of the window labelled `window` took `retain`.
  pub(crate) fn is_retained_by(&self, retain: RenderRetainId, window: &str) -> bool {
    self.retains.get(&retain).is_some_and(|label| label == window)
  }

  /// Forgets a retain and returns the window it was taken for, if any.
  pub(crate) fn remove_retain(&mut self, retain: RenderRetainId) -> Option<String> {
    self.retains.remove(&retain)
  }

  /// Forgets every viewport of a window and returns them in the order they were attached.
  pub(crate) fn take_window(&mut self, window: &str) -> Vec<RenderViewportId> {
    Self::take_where(&mut self.viewports, |label| label == window)
  }

  /// Forgets every retain of a window's page and returns them in the order they were taken.
  pub(crate) fn take_window_retains(&mut self, window: &str) -> Vec<RenderRetainId> {
    Self::take_where(&mut self.retains, |label| label == window)
  }

  /// Forgets every viewport and retain, and returns each list in the order of attaching or taking.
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
