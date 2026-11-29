use crate::bar::developer_bar::DeveloperBar;
use crate::layer::developer_loading::DeveloperLoading;
use crate::layer::developer_view::DeveloperView;
use crate::panel::developer_panel::DeveloperPanel;

/// What one build of the developer layer draws over `view`: the `frame` lines in the top left corner and the `camera`
/// lines in the bottom right, the `panels` the game holds open, each a window, or `loading` over the whole window in
/// their place while the level loads; and the `bar` as a strip across the top while tools mode is on.
pub struct DeveloperBuild<'a> {
  pub view: DeveloperView,
  pub frame: &'a [String],
  pub camera: &'a [String],
  pub loading: Option<&'a DeveloperLoading>,
  /// The open panels' views, lent for the build: the game owns each, and fills it before.
  pub panels: Vec<&'a mut dyn DeveloperPanel>,
  /// The bar, lent for the build: the game owns it, and fills it before while tools mode is on.
  pub bar: Option<&'a mut DeveloperBar>,
}

impl DeveloperBuild<'_> {
  /// A build over `view` of the layer alone: no readout, no panel, no bar, no load.
  pub fn over(view: DeveloperView) -> Self {
    Self {
      view,
      frame: &[],
      camera: &[],
      loading: None,
      panels: Vec::new(),
      bar: None,
    }
  }
}
