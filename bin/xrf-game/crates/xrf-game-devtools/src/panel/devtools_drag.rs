use std::ops::RangeInclusive;

use crate::panel::devtools_drag_state::DevtoolsDragState;

/// Panel drag value, sent once: it shows `value`, or the value held from the last build while dragged or typed, and
/// returns the release value when it differs. Held state lives only while the drag value is held in a build, like field
/// drafts.
pub(crate) struct DevtoolsDrag<'a> {
  /// Key of its held state among the panel's.
  pub key: &'a str,
  pub value: f32,
  pub range: RangeInclusive<f32>,
  /// Change per point dragged.
  pub speed: f64,
}

impl DevtoolsDrag<'_> {
  /// Draws it into `ui`, showing the value `state` held from the last build and holding this build's there; returns
  /// the changed release value.
  pub(crate) fn show(self, ui: &mut egui::Ui, state: &mut DevtoolsDragState) -> Option<f32> {
    let mut value: f32 = state.get_held(self.key).unwrap_or(self.value);
    let drag = ui.add(egui::DragValue::new(&mut value).range(self.range).speed(self.speed));

    if drag.drag_stopped() || drag.lost_focus() {
      return ((value - self.value).abs() > f32::EPSILON).then_some(value);
    }

    if drag.dragged() || drag.has_focus() {
      state.hold(self.key, value);
    }

    None
  }
}
