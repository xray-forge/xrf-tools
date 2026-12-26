use std::ops::RangeInclusive;

use crate::panel::devtools_held_input::DevtoolsHeldInput;
use crate::panel::devtools_slider_change::DevtoolsSliderChange;

/// Slider of a panel. While dragged or typed into it shows the held value, and returns a changed value once, on
/// release. A double click on the rail returns a reset.
pub(crate) struct DevtoolsSlider<'a> {
  /// Key of the held value, unique in the panel.
  pub key: &'a str,
  pub value: f32,
  pub range: RangeInclusive<f32>,
  /// Whether only whole values are taken.
  pub is_integer: bool,
  /// Rail width in points.
  pub width: f32,
}

impl DevtoolsSlider<'_> {
  /// Draws the slider into `ui`, keeping its value in `held` while in use. Returns the change once released.
  pub(crate) fn show(self, ui: &mut egui::Ui, held: &mut DevtoolsHeldInput<f32>) -> Option<DevtoolsSliderChange> {
    let mut value: f32 = held.get(self.key).copied().unwrap_or(self.value);
    let is_integer: bool = self.is_integer;
    let slider = ui
      .scope(|ui| {
        ui.spacing_mut().slider_width = self.width;

        let slider: egui::Slider<'_> = egui::Slider::new(&mut value, self.range).clamping(egui::SliderClamping::Always);

        ui.add(if is_integer { slider.integer() } else { slider })
      })
      .inner;
    let is_held: bool = slider.dragged() || slider.has_focus();

    // A reset even when `value` looks unchanged: the first of the two clicks moved it, and the host may not show that
    // yet.
    if Self::is_rail_double_clicked(ui, &slider, self.width) {
      return Some(DevtoolsSliderChange::Reset);
    }

    // A released drag, a typed value left, or a click on the rail, which moves the slider without holding it.
    if slider.drag_stopped() || slider.lost_focus() || (slider.changed() && !is_held) {
      return ((value - self.value).abs() > f32::EPSILON).then_some(DevtoolsSliderChange::Value(value));
    }

    if is_held {
      held.hold(self.key, value);
    }

    None
  }

  /// Returns whether the rail, the first `width` points of `slider`, was double-clicked.
  ///
  /// egui reports no double click for a widget that takes only drags, so the pointer is read here. A triple click
  /// counts too, since egui reports one when any earlier click came just before. The value box takes its own clicks,
  /// and egui gives a click in the gap to the nearer of the two.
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
