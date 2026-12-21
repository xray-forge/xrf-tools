use std::ops::RangeInclusive;

use crate::panel::devtools_dragged::DevtoolsDragged;
use crate::panel::devtools_slider_change::DevtoolsSliderChange;

/// Panel slider between bounds, sent once: it shows `value`, or the value held from the last build while dragged or
/// typed into its value box, and returns the release value when it differs, or a reset for a double click on the rail.
/// Held state lives only while the slider is held in a build, like `DevtoolsDrag`'s.
pub(crate) struct DevtoolsSlider<'a> {
  /// Key of its held state among the panel's.
  pub key: &'a str,
  pub value: f32,
  pub range: RangeInclusive<f32>,
  /// Whether it takes only whole values.
  pub is_integer: bool,
  /// Rail width in points.
  pub width: f32,
}

impl DevtoolsSlider<'_> {
  /// Draws it into `ui`, with `last` holding the previous build's state and `next` receiving this build's; returns what
  /// it was left at, once it changed.
  pub(crate) fn show(
    self,
    ui: &mut egui::Ui,
    last: Option<&DevtoolsDragged>,
    next: &mut Option<DevtoolsDragged>,
  ) -> Option<DevtoolsSliderChange> {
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

    // Whatever `value` still shows: the first of the two clicks moved it, which the host may not have shown yet.
    if Self::is_rail_double_clicked(ui, &slider, self.width) {
      return Some(DevtoolsSliderChange::Reset);
    }

    // A drag released, a typed value left, or a click on the rail, which moves it without holding it.
    if slider.drag_stopped() || slider.lost_focus() || (slider.changed() && !is_held) {
      return ((value - self.value).abs() > f32::EPSILON).then_some(DevtoolsSliderChange::Value(value));
    }

    if is_held {
      *next = Some(DevtoolsDragged {
        key: self.key.to_owned(),
        value,
      });
    }

    None
  }

  /// Returns whether the rail, the first `width` points of `slider`, was double-clicked, which egui reports for no
  /// widget that takes only drags. The value box after it takes such a click for itself, and egui gives one in the gap
  /// between them to the nearer. egui counts a double click as a triple one where any click, wherever it was, came just
  /// before.
  fn is_rail_double_clicked(ui: &egui::Ui, slider: &egui::Response, width: f32) -> bool {
    let end: f32 = slider.rect.left() + width + ui.spacing().item_spacing.x / 2.0;

    slider.enabled()
      && slider.contains_pointer()
      && ui.input(|input| {
        let pointer: &egui::PointerState = &input.pointer;

        (pointer.button_double_clicked(egui::PointerButton::Primary)
          || pointer.button_triple_clicked(egui::PointerButton::Primary))
          && pointer.interact_pos().is_some_and(|at| at.x < end)
      })
  }
}
