use std::borrow::Cow;

use serde::Serialize;
use xrf_collections::{BTreeMap, HashMap};
use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_definition::DefinitionReference;
use xrf_game_objects::EntityName;

use crate::config::shooter_accuracy::ShooterAccuracy;
use crate::config::weapon_attacks::WeaponAttacks;
use crate::config::weapon_config::WeaponConfig;
use crate::config::weapon_config_key::WeaponConfigKey;
use crate::definition::ammo_definition::AmmoDefinition;
use crate::definition::defined_weapon::DefinedWeapon;
use crate::definition::weapon_attachment_definition::WeaponAttachmentDefinition;
use crate::definition::weapon_definitions::WeaponDefinitions;
use crate::definition::weapon_fitted_secondary::WeaponFittedSecondary;
use crate::definition::weapon_hud_kind::WeaponHudKind;
use crate::hud::hands_motions::HandsMotions;
use crate::hud::weapon_hud_config::WeaponHudConfig;

/// Firearms, huds, rounds, attachments and player accuracy of a game, read once at a new game. Huds are found by name,
/// the others by entity.
#[derive(Clone, Debug, Default, Serialize)]
pub struct WeaponConfigs {
  weapons: HashMap<EntityName, WeaponAttacks>,
  /// Attacks of each weapon with an attachment that has a second one, by the entities of the two.
  fitted: BTreeMap<EntityName, BTreeMap<EntityName, WeaponAttacks>>,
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

    let weapons: HashMap<EntityName, WeaponAttacks> = definitions
      .get_weapons()
      .iter()
      .map(|(entity, weapon)| (entity.clone(), Self::create_attacks(definitions, weapon)))
      .collect();
    let fitted: BTreeMap<EntityName, BTreeMap<EntityName, WeaponAttacks>> = definitions
      .get_weapons()
      .iter()
      .map(|(entity, weapon)| (entity.clone(), Self::create_fitted_attacks(definitions, weapon)))
      .filter(|(_, fitted)| !fitted.is_empty())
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
      fitted,
      huds,
      ammo: definitions.get_ammo().clone(),
      attachments: definitions.get_attachments().clone(),
      accuracy,
    }
  }

  /// Creates the attacks of `weapon` with nothing fitted in it.
  fn create_attacks(definitions: &WeaponDefinitions, weapon: &DefinedWeapon) -> WeaponAttacks {
    let primary: WeaponConfig = WeaponConfig::of_definition(weapon);
    let secondary: Option<WeaponConfig> = weapon
      .definition
      .secondary
      .as_ref()
      .and_then(|secondary| definitions.get_secondary(secondary))
      .map(|secondary| WeaponConfig::of_definition(secondary).held_as(&primary, None));

    WeaponAttacks { primary, secondary }
  }

  /// Creates the attacks of `weapon` with each attachment that has a second attack, by the attachment's entity. Whether
  /// it fits the weapon is the item's to say.
  fn create_fitted_attacks(
    definitions: &WeaponDefinitions,
    weapon: &DefinedWeapon,
  ) -> BTreeMap<EntityName, WeaponAttacks> {
    let WeaponFittedSecondary {
      hud,
      secondary_hud,
      sounds,
    } = &weapon.definition.fitted_secondary;
    let bare: WeaponConfig = WeaponConfig::of_definition(weapon);
    let get_name = |hud: &DefinitionReference<WeaponHudKind>| String::from(hud.get_name());

    definitions
      .get_attachments()
      .iter()
      .filter_map(|(entity, attachment)| {
        let secondary: &DefinedWeapon = definitions.get_secondary(attachment.secondary.as_ref()?)?;
        let secondary: WeaponConfig = WeaponConfig {
          // The attachment's own hud would show another weapon.
          hud: None,
          fitted_sounds: Some(sounds.clone()),
          ..WeaponConfig::of_definition(secondary)
        }
        .held_as(&bare, secondary_hud.as_ref().map(get_name));
        let primary: WeaponConfig = WeaponConfig {
          hud: hud.as_ref().map(get_name).or_else(|| bare.hud.clone()),
          ..bare.clone()
        };

        Some((
          entity.clone(),
          WeaponAttacks {
            primary,
            secondary: Some(secondary),
          },
        ))
      })
      .collect()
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

  /// Returns the own attack of the firearm of `entity`, or `None` for an entity that is no supported firearm.
  pub fn get(&self, entity: &EntityName) -> Option<&WeaponConfig> {
    self.weapons.get(entity).map(|attacks| &attacks.primary)
  }

  /// Returns the attack that `key` names, or `None` for a second one that its weapon has not.
  pub fn find(&self, key: &WeaponConfigKey) -> Option<&WeaponConfig> {
    let WeaponConfigKey {
      weapon,
      attachment,
      is_secondary,
    } = key;
    let attacks: &WeaponAttacks = match attachment {
      Some(attachment) => self.fitted.get(weapon)?.get(attachment)?,
      None => self.weapons.get(weapon)?,
    };

    attacks.get(*is_secondary)
  }

  /// Returns the ammo that an attachment of `entity`, whose row says `ammo_type`, is loaded with for its second attack.
  /// It takes the same on every weapon. `None` for one without such an attack.
  pub(crate) fn find_attachment_ammo(&self, entity: &EntityName, ammo_type: u8) -> Option<&EntityName> {
    self
      .fitted
      .values()
      .find_map(|attachments| attachments.get(entity))?
      .secondary
      .as_ref()?
      .get_loaded_ammo(ammo_type)
  }

  /// Returns whether the firearm of `entity` has a second attack built in.
  pub fn has_built_in_secondary(&self, entity: &EntityName) -> bool {
    self
      .weapons
      .get(entity)
      .is_some_and(|attacks| attacks.secondary.is_some())
  }

  /// Returns the hud named `name`.
  pub fn get_hud(&self, name: &str) -> Option<&WeaponHudConfig> {
    self.huds.get(name)
  }

  /// Returns the hud that draws the weapon during the attack of `config`.
  pub fn find_hud(&self, config: &WeaponConfig) -> Option<&WeaponHudConfig> {
    self.get_hud(config.hud.as_deref()?)
  }

  /// Returns the hud of each attack that the firearm of `entity` may have, whatever is fitted in it. One that several
  /// have is repeated.
  pub fn list_huds(&self, entity: &EntityName) -> impl Iterator<Item = &WeaponHudConfig> {
    self
      .weapons
      .get(entity)
      .into_iter()
      .chain(self.fitted.get(entity).into_iter().flat_map(BTreeMap::values))
      .flat_map(WeaponAttacks::list)
      .filter_map(|config| self.find_hud(config))
  }

  /// Returns the name of every sound the firearms may play. A sound named several times is repeated.
  pub fn list_sounds(&self) -> impl Iterator<Item = &str> {
    self
      .weapons
      .values()
      .chain(self.fitted.values().flat_map(BTreeMap::values))
      .flat_map(WeaponAttacks::list)
      .flat_map(WeaponConfig::list_sounds)
      .map(DefinitionReference::get_name)
  }

  pub fn len(&self) -> usize {
    self.weapons.len()
  }

  pub fn is_empty(&self) -> bool {
    self.weapons.is_empty()
  }
}
