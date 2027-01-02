use xrf_math::glam::Vec3;
use xrf_renderer_contract::{RenderFog, RenderLighting, RenderLightningStrike, RenderSkyKind};

use crate::host::weather::world_thunderbolt_settings::WorldThunderboltSettings;

/// Effect of a strike on a frame: the colour added to sky, sun and fog, the direction of its light, and the bolt drawn.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ThunderFlash {
  /// Current colour of the bolt's `color_anim`, each channel in `[0, 1]`.
  pub color: Vec3,
  /// Direction from the bolt to the view in renderer space, used for the sun during the strike.
  pub direction: Vec3,
  pub strike: RenderLightningStrike,
}

impl ThunderFlash {
  /// Applies the strike to `lighting`, as `CEffect_Thunderbolt::OnFrame` does.
  ///
  /// Its colour is added to the sky (clamped), the sun and the fog, the sun is turned to come from the bolt, and the
  /// bolt is drawn.
  pub(crate) fn light(&self, lighting: &RenderLighting, settings: &WorldThunderboltSettings) -> RenderLighting {
    let added = |base: Vec3, by: f32| base + self.color * by;
    let mut thundered: RenderLighting = lighting.clone();

    thundered.fog = lighting.fog.map(|fog| RenderFog {
      color: added(fog.color, settings.fog_color),
      ..fog
    });
    let RenderSkyKind::Cubes(cubes) = &mut thundered.sky.kind;

    cubes.color = added(cubes.color, settings.sky_color).clamp(Vec3::ZERO, Vec3::ONE);
    thundered.sun_color = added(lighting.sun_color, settings.sun_color);
    thundered.sun_direction = self.direction;
    thundered.lightning_strike = Some(self.strike.clone());

    thundered
  }
}
