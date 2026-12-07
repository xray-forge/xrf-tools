use std::ops::RangeInclusive;

use crate::panel::developer_dragged::DeveloperDragged;

/// Panel slider between bounds, sent once: it shows `value`, or the value held from the last build while dragged or
/// typed into its value box, and returns the release value when it differs. Held state lives only while the slider is
/// held in a build, like `DeveloperDrag`'s.
pub(crate) struct DeveloperSlider<'a> {
  /// Key of its held state among the panel's.
  pub key: &'a str,
  pub value: f32,
  pub range: RangeInclusive<f32>,
  /// Whether it takes only whole values.
  pub is_integer: bool,
  /// Rail width in points.
  pub width: f32,
}

impl DeveloperSlider<'_> {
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
    let is_integer: bool = self.is_integer;
    let slider = ui
      .scope(|ui| {
        ui.spacing_mut().slider_width = self.width;

        let slider: egui::Slider<'_> = egui::Slider::new(&mut value, self.range).clamping(egui::SliderClamping::Always);

        ui.add(if is_integer { slider.integer() } else { slider })
      })
      .inner;
    let is_held: bool = slider.dragged() || slider.has_focus();

    // A drag released, a typed value left, or a click on the rail, which moves it without holding it.
    if slider.drag_stopped() || slider.lost_focus() || (slider.changed() && !is_held) {
      return ((value - self.value).abs() > f32::EPSILON).then_some(value);
    }

    if is_held {
      *next = Some(DeveloperDragged {
        key: self.key.to_owned(),
        value,
      });
    }

    None
  }
}
