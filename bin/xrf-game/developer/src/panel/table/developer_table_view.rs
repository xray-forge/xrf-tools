use crate::panel::table::developer_table::DeveloperTable;

/// How a panel draws a `DeveloperTable`: a line a row in monospace, the header weak, or a weak line saying nothing came
/// where it has no rows; its rows clickable where the panel asks for them so, each backed while hovered.
pub(crate) struct DeveloperTableView;

impl DeveloperTableView {
  /// Draws `table` into `ui`, `empty` said in its place where it has no rows.
  pub(crate) fn show(ui: &mut egui::Ui, table: &DeveloperTable, empty: &str) {
    Self::show_rows(ui, table, empty, egui::Sense::hover());
  }

  /// Draws `table` into `ui` as `show` does, each row clickable, answering which row was clicked, counted from the
  /// first under the header.
  pub(crate) fn show_clickable(ui: &mut egui::Ui, table: &DeveloperTable, empty: &str) -> Option<usize> {
    Self::show_rows(ui, table, empty, egui::Sense::click())
  }

  /// Draws `table`'s header and rows, each row sensing `sense`, answering the row clicked.
  fn show_rows(ui: &mut egui::Ui, table: &DeveloperTable, empty: &str, sense: egui::Sense) -> Option<usize> {
    let weak: egui::Color32 = ui.visuals().weak_text_color();

    if table.is_empty() {
      ui.label(egui::RichText::new(empty).monospace().color(weak));

      return None;
    }

    let mut lines: std::vec::IntoIter<String> = table.format_lines().into_iter();
    let mut clicked: Option<usize> = None;

    if let Some(header) = lines.next() {
      ui.add(egui::Label::new(egui::RichText::new(header).monospace().color(weak)).extend());
    }

    for (row, line) in lines.enumerate() {
      // A slot under the row, filled once the row says it is hovered, so the backing paints beneath its text.
      let backing: egui::layers::ShapeIdx = ui.painter().add(egui::Shape::Noop);
      let mut label: egui::Label = egui::Label::new(egui::RichText::new(line).monospace()).extend();

      // A clickable row is not also a text selection, which would take the press as the start of a drag.
      if sense.senses_click() {
        label = label.selectable(false).sense(sense);
      }

      let response: egui::Response = ui.add(label);

      if sense.senses_click() && response.hovered() {
        let fill: egui::Color32 = ui.visuals().widgets.hovered.weak_bg_fill;

        ui.painter()
          .set(backing, egui::Shape::rect_filled(response.rect, 2.0, fill));
      }

      if response.clicked() {
        clicked = Some(row);
      }
    }

    clicked
  }
}
