/// Collapsible panel section; egui remembers its state for the run.
pub(crate) struct DeveloperSection;

impl DeveloperSection {
  /// Draws a section titled `title`, initially open when `is_open`, drawing `add_body` only while open.
  pub(crate) fn show(ui: &mut egui::Ui, title: &str, is_open: bool, add_body: impl FnOnce(&mut egui::Ui)) {
    egui::CollapsingHeader::new(title)
      .default_open(is_open)
      .show(ui, add_body);
  }
}
