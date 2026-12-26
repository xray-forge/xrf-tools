use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::feature::image::resolve::render_upscaling_settings::RenderUpscalingSettings;

/// Resolution of a view's frame and its upscaling.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderViewOutput {
  /// Drawing size as a share of the output, and the upscaling to it. It is the only setting here; the output size
  /// belongs to the view.
  pub upscaling: RenderUpscalingSettings,
  /// Height the frame is resolved at in device pixels, with the width following the viewport's shape.
  ///
  /// `None` uses the viewport's size times `output_scale`.
  #[setting(skip)]
  pub output_height: Option<u32>,
  /// Share of the viewport's width and height the frame is resolved at when `output_height` is `None`.
  #[setting(skip)]
  pub output_scale: f32,
}

impl Default for RenderViewOutput {
  fn default() -> Self {
    Self {
      upscaling: RenderUpscalingSettings::default(),
      output_height: None,
      output_scale: 1.0,
    }
  }
}

impl RenderViewOutput {
  /// Allowed range of `output_scale`.
  pub const SCALES: (f32, f32) = (0.5, 2.0);

  /// Returns the size the frame is resolved at for a viewport of the given size.
  ///
  /// `output_height` is held to twice the viewport's height, and `output_scale` to `SCALES`.
  pub fn get_output_size(&self, (width, height): (u32, u32)) -> (u32, u32) {
    let ratio: f32 = match self.output_height {
      Some(rows) => (rows as f32 / height.max(1) as f32).min(Self::SCALES.1),
      None => self.output_scale.clamp(Self::SCALES.0, Self::SCALES.1),
    };

    (
      ((width as f32 * ratio).round() as u32).max(1),
      ((height as f32 * ratio).round() as u32).max(1),
    )
  }
}
