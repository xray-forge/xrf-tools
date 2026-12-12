use crate::input::overlay_holds::OverlayHolds;
use crate::input::overlay_view::OverlayView;
use crate::part::overlay_loading::OverlayLoading;

/// What one build shows of the host's own parts over `view`: a `loading` view over everything, an optional `notice`
/// beside the top left corner, the paused banner while `is_paused`, and what `holds` input, which keeps view clicks
/// and toasts and lets fields keep the keyboard.
#[derive(Clone, Copy, Debug)]
pub struct OverlayBuild<'a> {
  pub view: OverlayView,
  pub holds: OverlayHolds,
  pub loading: Option<&'a OverlayLoading>,
  /// Persistent game notice, such as window input being off; never a toast's answer. Shown over a load too.
  pub notice: Option<&'a str>,
  /// Whether the game stands paused, which a banner at the screen's centre says; never shown over a load.
  pub is_paused: bool,
}

impl OverlayBuild<'_> {
  /// Creates a bare build over `view`: nothing holding, no loading, notice or pause.
  pub fn over(view: OverlayView) -> Self {
    Self {
      view,
      holds: OverlayHolds::default(),
      loading: None,
      notice: None,
      is_paused: false,
    }
  }
}
