use std::ops::RangeInclusive;

use crate::panel::devtools_held_input::DevtoolsHeldInput;

/// Drag value of a panel. While dragged or typed it shows the held value, and returns a changed value once, on release.
pub(crate) struct DevtoolsDrag<'a> {
  /// Key of the held value, unique in the panel.
  pub key: &'a str,
  pub value: f32,
  pub range: RangeInclusive<f32>,
  /// Change per point dragged.
  pub speed: f64,
}

impl DevtoolsDrag<'_> {
  /// Draws the drag value into `ui`, keeping its value in `held` while in use. Returns the released value when it
  /// changed.
  pub(crate) fn show(self, ui: &mut egui::Ui, held: &mut DevtoolsHeldInput<f32>) -> Option<f32> {
    let mut value: f32 = held.get(self.key).copied().unwrap_or(self.value);
    let drag = ui.add(egui::DragValue::new(&mut value).range(self.range).speed(self.speed));

    if drag.drag_stopped() || drag.lost_focus() {
      return ((value - self.value).abs() > f32::EPSILON).then_some(value);
    }

    if drag.dragged() || drag.has_focus() {
      held.hold(self.key, value);
    }

    None
  }
}
