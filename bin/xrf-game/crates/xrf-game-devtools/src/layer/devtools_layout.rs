/// Where the last build showed the tools' strips, from the top: the menu bar in tools mode, the drawer when open, and
/// the console's suggestion popup over its field, within the drawer's height so it never covers a readout or a panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DevtoolsLayout {
  pub menu_bar: Option<egui::Rect>,
  pub drawer: Option<egui::Rect>,
  pub suggestions: Option<egui::Rect>,
}
