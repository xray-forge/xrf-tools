use xrf_collections::HashMap;

use crate::host::weather::flares::render_lens_flare::RenderLensFlare;
use crate::host::weather::lightning::render_lightning_assets::RenderLightningAssets;
use crate::host::weather::render_rain::RenderRain;
use crate::host::weather::render_wet_surfaces::RenderWetSurfaces;

/// Assets shared by every weather cycle of an open level.
#[derive(Clone, Debug, Default)]
pub struct RenderLevelWeather {
  /// Rain, or `None` for a level that draws none.
  pub rain: Option<RenderRain>,
  /// Wetting of the surfaces by rain, or `None` for a level whose surfaces stay dry.
  pub wet: Option<RenderWetSurfaces>,
  /// Lightning, or `None` for a level where none strikes.
  pub lightning: Option<RenderLightningAssets>,
  /// Lens flares by section name, which a keyframe selects by `sun`.
  pub suns: HashMap<String, RenderLensFlare>,
}
