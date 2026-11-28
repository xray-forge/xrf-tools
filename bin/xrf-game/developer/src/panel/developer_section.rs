/// A section of a panel: a header that opens or shuts what is under it, egui keeping which for the run.
pub(crate) struct DeveloperSection;

impl DeveloperSection {
  /// A section under a header named `title`, open at first where `is_open` says so, its body drawn by `add_body` only
  /// while open.
  pub(crate) fn show(ui: &mut egui::Ui, title: &str, is_open: bool, add_body: impl FnOnce(&mut egui::Ui)) {
    egui::CollapsingHeader::new(title)
      .default_open(is_open)
      .show(ui, add_body);
  }
}
