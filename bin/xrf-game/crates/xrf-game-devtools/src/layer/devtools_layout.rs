/// Places of the tools' strips in the last build, from the top: the menu bar, the open drawer, and the suggestion
/// popup, which stays within the drawer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DevtoolsLayout {
  pub menu_bar: Option<egui::Rect>,
  pub drawer: Option<egui::Rect>,
  pub suggestions: Option<egui::Rect>,
}
