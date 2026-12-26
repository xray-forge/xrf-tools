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

/// Firearms, huds, rounds and player accuracy of a game, read once at a new game. Firearms and rounds are found by
/// their section.
#[derive(Clone, Debug, Default, Serialize)]
pub struct WeaponConfigs {
  weapons: HashMap<String, WeaponConfig>,
  huds: HashMap<String, WeaponHudConfig>,
  ammo: BTreeMap<String, AmmoDefinition>,
  accuracy: ShooterAccuracy,
}

impl WeaponConfigs {
  /// Section of the player, whose dispersion keys X-Ray's `CActor::Load` reads.
  const ACTOR_SECTION: &'static str = "actor";

  /// Creates every firearm and hud of `definitions`, and reads the player's accuracy from `[actor]` of `system`.
  ///
  /// The hands in `hands` time the hud motions. A missing key keeps its default and adds an issue, as does a motion the
  /// hands lack.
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

  /// Returns the round of ammo `section`, or a round that changes nothing for a section that defines none.
  pub fn get_ammo(&self, section: &str) -> Cow<'_, AmmoDefinition> {
    self
      .ammo
      .get(section)
      .map_or_else(|| Cow::Owned(AmmoDefinition::default()), Cow::Borrowed)
  }

  /// Returns the player's own accuracy from `[actor]`.
  pub fn get_accuracy(&self) -> &ShooterAccuracy {
    &self.accuracy
  }

  /// Returns the firearm of `section`, or `None` for a section that is no supported firearm.
  pub fn get(&self, section: &str) -> Option<&WeaponConfig> {
    self.weapons.get(section)
  }

  /// Returns the hud named `name`.
  pub fn get_hud(&self, name: &str) -> Option<&WeaponHudConfig> {
    self.huds.get(name)
  }

  /// Returns every sound the firearms may play. A sound named several times is repeated.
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
