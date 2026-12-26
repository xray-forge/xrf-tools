use xrf_collections::HashMap;
use xrf_visual::LightAnimatorDescription;

use crate::host::weather::thunder::render_thunder_settings::RenderThunderSettings;
use crate::host::weather::thunder::render_thunderbolt::RenderThunderbolt;
use crate::host::weather::thunder::render_thunderbolt_model::RenderThunderboltModel;

/// Thunderbolts of a level's weather (`CEffect_Thunderbolt`): collections, bolts and strike settings.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderThunder {
  /// Strike settings, or `None` when the game has none, in which case nothing strikes.
  pub settings: Option<RenderThunderSettings>,
  /// Names of each collection's bolts, in file order, by collection name.
  pub collections: HashMap<String, Vec<String>>,
  /// Bolts that a collection names and the game has, by name.
  pub bolts: HashMap<String, RenderThunderbolt>,
  pub models: Vec<RenderThunderboltModel>,
  pub animators: Vec<LightAnimatorDescription>,
}
