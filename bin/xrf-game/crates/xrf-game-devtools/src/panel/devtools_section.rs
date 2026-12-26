/// Collapsible panel section; egui remembers its state for the run.
pub(crate) struct DevtoolsSection;

impl DevtoolsSection {
  /// Draws a section titled `title`, open at first when `is_open`; `add_body` runs only while it is open.
  pub(crate) fn show(ui: &mut egui::Ui, title: &str, is_open: bool, add_body: impl FnOnce(&mut egui::Ui)) {
    egui::CollapsingHeader::new(title)
      .default_open(is_open)
      .show(ui, add_body);
  }
}
