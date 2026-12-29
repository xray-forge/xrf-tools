use xrf_renderer_contract::{RenderFoliageSettings, RenderLighting, RenderViewOptions};

use crate::feature::scene::wind::foliage_motion::FoliageMotion;
use crate::feature::scene::wind::foliage_wind::FoliageWind;
use crate::feature::scene::wind::foliage_wind_values::FoliageWindValues;
use crate::feature::scene::wind::wind_uniform::WindUniform;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_restart::ViewRestart;
use crate::frame::view_time::ViewTime;

/// Sway amplitude the shadows are redrawn at while the flow-field foliage motion blows: its largest move per metre of
/// reach, a tall crown's trunk swing over its height.
const FOLIAGE_SHADOW_AMPLITUDE: f32 = 0.02;

/// Wind of the view's trees and grass: the flow-field foliage motion, the trees' sway read by every static draw, and
/// the amplitude the shadows sway by.
#[derive(Default)]
pub(crate) struct WindFeature {
  foliage: FoliageWind,
  values: FoliageWindValues,
  uniform: WindUniform,
  /// Sway of the last frame.
  last: Option<WindUniform>,
  /// Wind's amplitude, which decides when still shadows are redrawn.
  sway_amplitude: f32,
}

impl WindFeature {
  /// Steps the foliage motion to `time` in the weather's wind and rain, and updates this frame's sway.
  pub(crate) fn prepare(&mut self, options: &RenderViewOptions, lighting: &RenderLighting, time: ViewTime) {
    let settings: RenderFoliageSettings = options.features.grass.foliage;
    let foliage: FoliageWindValues = self.foliage.advance(
      time,
      &settings,
      lighting.wind,
      FoliageMotion::of(lighting.trees.is_some()),
      lighting.rain.map_or(0.0, |rain| rain.density.clamp(0.0, 1.0)),
    );
    let wind: WindUniform = WindUniform::new(lighting.trees.as_ref(), time.now)
      .following(self.last.as_ref())
      .with_foliage(&foliage);

    self.last = Some(wind);
    self.values = foliage;
    self.uniform = wind;
    // The flow-field motion moves a tree further than the engine's lean at the same reach, so while it blows its own
    // amplitude decides the shadows' redraws.
    self.sway_amplitude = if settings.is_flow_field() && foliage.wind.z > 0.0 {
      FOLIAGE_SHADOW_AMPLITUDE
    } else {
      wind.get_amplitude()
    };
  }

  /// Returns the trees' sway this frame, read by every static draw.
  pub(crate) fn get_uniform(&self) -> &WindUniform {
    &self.uniform
  }

  /// Returns the foliage motion's values this frame, shared by the trees and the grass.
  pub(crate) fn get_values(&self) -> &FoliageWindValues {
    &self.values
  }

  /// Returns the wind's amplitude: how far a tree leans per metre of reach.
  pub(crate) fn get_sway_amplitude(&self) -> f32 {
    self.sway_amplitude
  }
}

impl ViewFeature for WindFeature {
  /// Restarts the foliage's drift and the trees' sway on a motion restart, as at a view's first frame. A cut keeps
  /// them, since they follow time and not the camera.
  fn restart(&mut self, restart: ViewRestart) {
    if restart == ViewRestart::Motion {
      *self = Self::default();
    }
  }
}
