use xrf_collections::HashMap;

use crate::host::weather::flares::render_lens_flare::RenderLensFlare;
use crate::host::weather::render_rain::RenderRain;
use crate::host::weather::render_wet_surfaces::RenderWetSurfaces;
use crate::host::weather::thunder::render_thunder::RenderThunder;

/// Assets shared by every weather cycle of an open level.
#[derive(Clone, Debug, Default)]
pub struct RenderLevelWeather {
  /// Rain, or `None` for a level that draws none.
  pub rain: Option<RenderRain>,
  /// Textures of surfaces wet with rain.
  pub wet: Option<RenderWetSurfaces>,
  /// Thunderbolts.
  pub thunder: Option<RenderThunder>,
  /// Lens flares by section name, which a keyframe selects by `sun`.
  pub suns: HashMap<String, RenderLensFlare>,
}
