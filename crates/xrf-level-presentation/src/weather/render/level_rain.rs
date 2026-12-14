use xrf_level_source::{LevelTextureReference, LevelWeatherSource};

use crate::report::LevelPresentationReport;
use crate::weather::render::LevelWeatherModel;

/// Rain textures and models as `dxRainRender` loads them: the streak texture and the splash model.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LevelRain {
  pub streak: LevelTextureReference,
  /// Splash model; `None` when missing or unreadable, which draws no splashes.
  pub drop: Option<LevelWeatherModel>,
}

impl LevelRain {
  /// Streak texture (`SH_Rain.create("effects\\rain", "fx\\fx_rain")`).
  pub(crate) const STREAK_TEXTURE: &'static str = "fx\\fx_rain";

  /// Splash model.
  pub(crate) const DROP_MODEL: &'static str = "meshes\\dm\\rain.dm";

  /// Locates the streak texture and reads the splash model through the level's search.
  pub(crate) fn read(source: &LevelWeatherSource<'_>) -> Self {
    Self {
      drop: Self::read_drop(source),
      streak: source.locate(Self::STREAK_TEXTURE),
    }
  }

  fn read_drop(source: &LevelWeatherSource<'_>) -> Option<LevelWeatherModel> {
    source
      .read_model(Self::DROP_MODEL)
      .inspect_err(LevelPresentationReport::undrawn_rain)
      .ok()
      .map(|model| LevelWeatherModel::of(&model, source.locate(&model.texture)))
  }
}
