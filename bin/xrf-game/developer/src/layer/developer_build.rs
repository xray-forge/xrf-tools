use crate::bar::developer_bar::DeveloperBar;
use crate::layer::developer_loading::DeveloperLoading;
use crate::layer::developer_view::DeveloperView;
use crate::panel::developer_panel::DeveloperPanel;

/// What one build of the developer layer draws over `view`: the `frame` lines in the top left corner and the `camera`
/// lines in the bottom right, the `panels` the game holds open, each a window, or `loading` over the whole window in
/// their place while the level loads; the `bar` as a strip across the top while tools mode is on; and a `notice`
/// standing beside the frame readout while the game has one.
pub struct DeveloperBuild<'a> {
  pub view: DeveloperView,
  pub frame: &'a [String],
  pub camera: &'a [String],
  pub loading: Option<&'a DeveloperLoading>,
  /// The open panels' views, lent for the build: the game owns each, and fills it before.
  pub panels: Vec<&'a mut dyn DeveloperPanel>,
  /// The bar, lent for the build: the game owns it, and fills it before while tools mode is on.
  pub bar: Option<&'a mut DeveloperBar>,
  /// What the game says standing until it no longer has it, as that the window's own input plays nothing: never a
  /// toast's answer, which goes in its time.
  pub notice: Option<&'a str>,
}

impl DeveloperBuild<'_> {
  /// A build over `view` of the layer alone: no readout, no panel, no bar, no load, no notice.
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
