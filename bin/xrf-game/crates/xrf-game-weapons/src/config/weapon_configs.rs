use std::borrow::Cow;

use serde::Serialize;
use xrf_collections::{BTreeMap, HashMap};
use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_objects::EntityName;

use crate::config::shooter_accuracy::ShooterAccuracy;
use crate::config::weapon_config::WeaponConfig;
use crate::definition::ammo_definition::AmmoDefinition;
use crate::definition::weapon_attachment_definition::WeaponAttachmentDefinition;
use crate::definition::weapon_definitions::WeaponDefinitions;
use crate::hud::hands_motions::HandsMotions;
use crate::hud::weapon_hud_config::WeaponHudConfig;

/// Firearms, huds, rounds, attachments and player accuracy of a game, read once at a new game. Huds are found by name,
/// the others by entity.
#[derive(Clone, Debug, Default, Serialize)]
pub struct WeaponConfigs {
  weapons: HashMap<EntityName, WeaponConfig>,
  huds: HashMap<String, WeaponHudConfig>,
  ammo: BTreeMap<EntityName, AmmoDefinition>,
  attachments: BTreeMap<EntityName, WeaponAttachmentDefinition>,
  accuracy: ShooterAccuracy,
}

impl WeaponConfigs {
  /// Creates every firearm and hud of `definitions`, and reads the player's accuracy from its section `actor` of
  /// `system` (`CActor::Load`).
  ///
  /// The hands in `hands` time the hud motions. A missing key keeps its default and adds an issue, as does a motion the
  /// hands lack.
  pub fn read(
    system: &ConfigFile,
    definitions: &WeaponDefinitions,
    actor: &str,
    hands: &HandsMotions,
    issues: &mut ConfigIssues,
  ) -> Self {
    let accuracy: ShooterAccuracy = system
      .require_section(actor, issues)
      .map(|mut section| ShooterAccuracy::read(&mut section))
      .unwrap_or_default();

    let weapons: HashMap<EntityName, WeaponConfig> = definitions
      .get_weapons()
      .iter()
      .map(|(entity, weapon)| (entity.clone(), WeaponConfig::of_definition(weapon)))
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
      attachments: definitions.get_attachments().clone(),
      accuracy,
    }
  }

  /// Returns the round of ammo `entity`, or a round that changes nothing for an entity that defines none.
  pub fn get_ammo(&self, entity: &EntityName) -> Cow<'_, AmmoDefinition> {
    self
      .ammo
      .get(entity)
      .map_or_else(|| Cow::Owned(AmmoDefinition::default()), Cow::Borrowed)
  }

  /// Returns what an item of `entity` does to a weapon it is fitted in; `None` for one that does nothing.
  pub fn get_attachment(&self, entity: &EntityName) -> Option<&WeaponAttachmentDefinition> {
    self.attachments.get(entity)
  }

  /// Returns the player's own accuracy.
  pub fn get_accuracy(&self) -> &ShooterAccuracy {
    &self.accuracy
  }

  /// Returns the firearm of `entity`, or `None` for an entity that is no supported firearm.
  pub fn get(&self, entity: &EntityName) -> Option<&WeaponConfig> {
    self.weapons.get(entity)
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
