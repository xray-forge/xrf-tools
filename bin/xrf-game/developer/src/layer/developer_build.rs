use crate::bar::developer_bar::DeveloperBar;
use crate::layer::developer_loading::DeveloperLoading;
use crate::layer::developer_view::DeveloperView;
use crate::panel::developer_panel::DeveloperPanel;

/// Inputs of one developer layer build over `view`: `frame` lines top left, `camera` lines bottom right, open `panels`
/// as windows or a `loading` view over everything, the `bar` in tools mode, and an optional `notice` beside the frame
/// readout.
pub struct DeveloperBuild<'a> {
  pub view: DeveloperView,
  pub frame: &'a [String],
  pub camera: &'a [String],
  pub loading: Option<&'a DeveloperLoading>,
  /// Open panel views lent for the build; the game owns and fills each.
  pub panels: Vec<&'a mut dyn DeveloperPanel>,
  /// Bar lent for the build; the game owns and fills it in tools mode.
  pub bar: Option<&'a mut DeveloperBar>,
  /// Persistent game notice, such as window input being off; never a toast's answer.
  pub notice: Option<&'a str>,
}

impl DeveloperBuild<'_> {
  /// Creates a bare build over `view`: no readouts, panels, bar, loading or notice.
  pub fn over(view: DeveloperView) -> Self {
    Self {
      view,
      frame: &[],
      camera: &[],
      loading: None,
      panels: Vec::new(),
      bar: None,
      notice: None,
    }
  }
}
