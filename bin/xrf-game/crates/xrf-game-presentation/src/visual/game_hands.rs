use std::sync::Arc;

use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader};
use xrf_game_weapons::HandsMotions;

/// The first-person hands a weapon is drawn in, as `player_hud::load` reads their section: their model, and the bones a
/// weapon hangs from by its `attach_place_idx`, in their `ancor_*` keys' order.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct GameHands {
  pub(crate) visual: Option<Arc<str>>,
  pub(crate) anchors: Vec<Arc<str>>,
}

impl GameHands {
  /// The hands' keys naming a bone a weapon hangs from.
  const ANCHOR_PREFIX: &'static str = "ancor_";

  /// Reads the hands from `system`'s `[actor_hud_05]`, none where it is missing. Its issues are the weapons' to say,
  /// which read the same section's model to time their motions (`GameWeaponConfigs`), so they are said once there.
  pub(crate) fn of_system(system: &ConfigFile) -> Self {
    let mut said_by_weapons: ConfigIssues = ConfigIssues::default();

    system
      .require_section(HandsMotions::DEFAULT_SECTION, &mut said_by_weapons)
      .map(|mut section| Self::read(&mut section))
      .unwrap_or_default()
  }

  /// Reads the hands' model and their anchor bones in key order, as `player_hud::load` walks its section's lines.
  fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    // The keys come sorted, as an ini section holds its lines.
    Self {
      anchors: section
        .get_keys()
        .into_iter()
        .filter(|key| key.starts_with(Self::ANCHOR_PREFIX))
        .filter_map(|key| section.get_text(key))
        .map(Arc::from)
        .collect(),
      visual: section.require::<String>(HandsMotions::VISUAL_KEY).map(Arc::from),
    }
  }
}
