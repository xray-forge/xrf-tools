use crate::panel::devtools_monospace::DevtoolsMonospace;
use crate::panel::property::devtools_property::DevtoolsProperty;

/// View of a panel's labelled values: weak labels, with the values in one column.
pub(crate) struct DevtoolsPropertyList;

impl DevtoolsPropertyList {
  /// Most characters of a value on one line; a longer one, such as a path, wraps.
  const VALUE_CHARS: usize = 64;

  /// Draws `properties` into `ui`, one per row.
  pub(crate) fn show(ui: &mut egui::Ui, properties: &[DevtoolsProperty]) {
    let weak: egui::Color32 = ui.visuals().weak_text_color();
    let widest: usize = properties
      .iter()
      .map(|property| property.label.chars().count())
      .max()
      .unwrap_or_default();

    for DevtoolsProperty { label, value } in properties {
      ui.horizontal_top(|ui| {
        let label: egui::RichText = egui::RichText::new(format!("{label:<widest$}")).monospace().color(weak);

        ui.add(egui::Label::new(label).extend());
        ui.vertical(|ui| {
          ui.set_max_width(DevtoolsMonospace::measure(ui, Self::VALUE_CHARS));
          ui.add(egui::Label::new(egui::RichText::new(value).monospace()).wrap());
        });
      });
    }
  }
}
