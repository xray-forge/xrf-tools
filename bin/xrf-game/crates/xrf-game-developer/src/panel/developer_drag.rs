use std::ops::RangeInclusive;

use crate::panel::developer_dragged::DeveloperDragged;

/// Panel drag value, sent once: it shows `value`, or the value held from the last build while dragged or typed, and
/// returns the release value when it differs. Held state lives only while the drag value is held in a build, like field
/// drafts.
pub(crate) struct DeveloperDrag<'a> {
  /// Key of its held state among the panel's.
  pub key: &'a str,
  pub value: f32,
  pub range: RangeInclusive<f32>,
  /// Change per point dragged.
  pub speed: f64,
}

impl DeveloperDrag<'_> {
  /// Draws it into `ui`, with `last` holding the previous build's state and `next` receiving this build's; returns the
  /// changed release value.
  pub(crate) fn show(
    self,
    ui: &mut egui::Ui,
    last: Option<&DeveloperDragged>,
    next: &mut Option<DeveloperDragged>,
  ) -> Option<f32> {
    let mut value: f32 = last
      .filter(|held| held.key == self.key)
      .map_or(self.value, |held| held.value);
    let drag = ui.add(egui::DragValue::new(&mut value).range(self.range).speed(self.speed));

    if drag.drag_stopped() || drag.lost_focus() {
      return ((value - self.value).abs() > f32::EPSILON).then_some(value);
    }

    if drag.dragged() || drag.has_focus() {
      *next = Some(DeveloperDragged {
        key: self.key.to_owned(),
        value,
      });
    }

    None
  }
}
