use std::borrow::Cow;

use serde::Serialize;
use xrf_collections::{BTreeMap, HashMap};
use xrf_game_config::{ConfigFile, ConfigIssues};

use crate::config::shooter_accuracy::ShooterAccuracy;
use crate::config::weapon_config::WeaponConfig;
use crate::definition::ammo_definition::AmmoDefinition;
use crate::definition::weapon_definitions::WeaponDefinitions;
use crate::hud::hands_motions::HandsMotions;
use crate::hud::weapon_hud_config::WeaponHudConfig;

/// Every firearm a game defines by section, the huds they are drawn by, each round by its ammo section, and the
/// player's own accuracy, read once at a new game.
#[derive(Clone, Debug, Default, Serialize)]
pub struct WeaponConfigs {
  weapons: HashMap<String, WeaponConfig>,
  huds: HashMap<String, WeaponHudConfig>,
  ammo: BTreeMap<String, AmmoDefinition>,
  accuracy: ShooterAccuracy,
}

impl WeaponConfigs {
  /// The player's section, whose dispersion keys `CActor::Load` reads.
  const ACTOR_SECTION: &'static str = "actor";

  /// Makes every firearm and hud of `definitions`, the huds' motions timed by `hands`, and reads the player's accuracy
  /// from `[actor]` of `system`. A missing key keeps its default, and is an issue in `issues`, as is a motion the hands
  /// do not play.
  pub fn read(
    system: &ConfigFile,
    definitions: &WeaponDefinitions,
    hands: &HandsMotions,
    issues: &mut ConfigIssues,
  ) -> Self {
    let accuracy: ShooterAccuracy = system
      .require_section(Self::ACTOR_SECTION, issues)
      .map(|mut section| ShooterAccuracy::read(&mut section))
      .unwrap_or_default();

    let weapons: HashMap<String, WeaponConfig> = definitions
      .get_weapons()
      .iter()
      .map(|(section, weapon)| (section.clone(), WeaponConfig::of_definition(weapon)))
      .collect();
    let huds: HashMap<String, WeaponHudConfig> = definitions
      .get_huds()
      .iter()
      .map(|(name, hud)| (name.clone(), WeaponHudConfig::of_definition(name, hud, hands, issues)))
      .collect();

    log::info!(
      "Weapons: {} firearms and {} huds over {} hands motions",
      weapons.len(),
      huds.len(),
      hands.len()
    );

    Self {
      weapons,
      huds,
      ammo: definitions.get_ammo().clone(),
      accuracy,
    }
  }

  /// The round of ammo `section`; one changing nothing for a section that defines none.
  pub fn get_ammo(&self, section: &str) -> Cow<'_, AmmoDefinition> {
    self
      .ammo
      .get(section)
      .map_or_else(|| Cow::Owned(AmmoDefinition::default()), Cow::Borrowed)
  }

  /// The player's own accuracy, `[actor]`'s.
  pub fn get_accuracy(&self) -> &ShooterAccuracy {
    &self.accuracy
  }

  /// The firearm of `section`; `None` for a section that makes none modelled here.
  pub fn get(&self, section: &str) -> Option<&WeaponConfig> {
    self.weapons.get(section)
  }

  /// The hud `name`, as a firearm's `hud` names it.
  pub fn get_hud(&self, name: &str) -> Option<&WeaponHudConfig> {
    self.huds.get(name)
  }

  /// Returns every sound the firearms may play, one several name each time.
  pub fn list_sounds(&self) -> impl Iterator<Item = &str> {
    self
      .weapons
      .values()
      .flat_map(|config| config.sounds.list_lines())
      .flat_map(|line| line.layers)
      .flat_map(|layer| &layer.files)
      .map(String::as_str)
  }

  pub fn len(&self) -> usize {
    self.weapons.len()
  }

  pub fn is_empty(&self) -> bool {
    self.weapons.is_empty()
  }
}
