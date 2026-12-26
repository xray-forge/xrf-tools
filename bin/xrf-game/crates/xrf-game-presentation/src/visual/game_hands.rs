use std::sync::Arc;

use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader};
use xrf_game_weapons::HandsMotions;

/// First-person hands from their section, as `player_hud::load` reads it: the model, and the bones a weapon hangs from.
///
/// A weapon picks its bone by `attach_place_idx`, in the order of the `ancor_*` keys.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct GameHands {
  pub(crate) visual: Option<Arc<str>>,
  pub(crate) anchors: Vec<Arc<str>>,
}

impl GameHands {
  /// Prefix of the keys that name a bone a weapon hangs from.
  const ANCHOR_PREFIX: &'static str = "ancor_";

  /// Reads the hands from `system`'s `[actor_hud_05]`; without the section there are none.
  ///
  /// Issues are not reported here, since `GameWeaponConfigs` reads the same section and reports them.
  pub(crate) fn of_system(system: &ConfigFile) -> Self {
    let mut said_by_weapons: ConfigIssues = ConfigIssues::default();

    system
      .require_section(HandsMotions::DEFAULT_SECTION, &mut said_by_weapons)
      .map(|mut section| Self::read(&mut section))
      .unwrap_or_default()
  }

  /// Reads the hands' model and their anchor bones, in key order as `player_hud::load` does.
  fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    // The keys come sorted, as X-Ray's ini sections keep their lines.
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
