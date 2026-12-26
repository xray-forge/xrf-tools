use crate::input::overlay_holds::OverlayHolds;
use crate::input::overlay_view::OverlayView;
use crate::part::overlay_loading::OverlayLoading;

/// Input of one build: the host's parts to show over `view`, and the holds on input.
///
/// Holds decide whether view clicks are kept, toasts show and fields keep the keyboard.
#[derive(Clone, Copy, Debug)]
pub struct OverlayBuild<'a> {
  pub view: OverlayView,
  pub holds: OverlayHolds,
  pub loading: Option<&'a OverlayLoading>,
  /// Persistent game notice, such as window input being off; also shown while a level loads.
  pub notice: Option<&'a str>,
  /// Whether to show the paused banner at the screen's centre; never shown while a level loads.
  pub is_paused: bool,
}

impl OverlayBuild<'_> {
  /// Creates a build over `view` with nothing else to show and no holds.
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
