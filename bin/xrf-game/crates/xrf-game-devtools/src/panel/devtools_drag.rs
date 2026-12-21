use std::ops::RangeInclusive;

use crate::panel::devtools_held_input::DevtoolsHeldInput;

/// Panel drag value, sent once: it shows `value`, or the value held while dragged or typed, and returns the release
/// value when it differs.
pub(crate) struct DevtoolsDrag<'a> {
  /// Key of its held value among the panel's.
  pub key: &'a str,
  pub value: f32,
  pub range: RangeInclusive<f32>,
  /// Change per point dragged.
  pub speed: f64,
}

impl DevtoolsDrag<'_> {
  /// Draws it into `ui`, keeping in `held` the value it is held at; returns the changed release value.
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
