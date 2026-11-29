use std::ops::RangeInclusive;

use crate::panel::developer_dragged::DeveloperDragged;

/// A panel's drag value, sent once: it shows `value`, or what it was dragged or typed to while held in the last build,
/// and answers the value it was let go at, by the drag ending or the typing entered, where that differs from `value`.
/// What it holds is kept only by a drag value held in the build, so it never outlives it, as a field's draft does not.
pub(crate) struct DeveloperDrag<'a> {
  /// What names it among the panel's, as what it holds is kept.
  pub key: &'a str,
  pub value: f32,
  pub range: RangeInclusive<f32>,
  /// How far it moves a point dragged.
  pub speed: f64,
}

impl DeveloperDrag<'_> {
  /// Draws it into `ui`, `last` being what the panel kept from the last build and `next` where it keeps this build's;
  /// answers the value let go at, where it changed.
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
