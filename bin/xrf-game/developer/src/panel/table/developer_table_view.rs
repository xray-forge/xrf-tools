use crate::panel::table::developer_table::DeveloperTable;

/// How a panel draws a `DeveloperTable`: a line a row in monospace, the header weak, or a weak line saying nothing came
/// where it has no rows.
pub(crate) struct DeveloperTableView;

impl DeveloperTableView {
  /// Draws `table` into `ui`, `empty` said in its place where it has no rows.
  pub(crate) fn show(ui: &mut egui::Ui, table: &DeveloperTable, empty: &str) {
    let weak: egui::Color32 = ui.visuals().weak_text_color();

    if table.is_empty() {
      ui.label(egui::RichText::new(empty).monospace().color(weak));

      return;
    }

    for (index, line) in table.format_lines().into_iter().enumerate() {
      let text: egui::RichText = egui::RichText::new(line).monospace();

      ui.add(egui::Label::new(if index == 0 { text.color(weak) } else { text }).extend());
    }
  }
}
