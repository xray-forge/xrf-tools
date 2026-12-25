use std::borrow::Cow;

use xrf_collections::{BTreeMap, HashMap};
use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader};

use crate::config::shooter_accuracy::ShooterAccuracy;
use crate::config::weapon_config::WeaponConfig;
use crate::definition::ammo_definition::AmmoDefinition;
use crate::definition::weapon_definitions::WeaponDefinitions;
use crate::hud::hands_motions::HandsMotions;
use crate::hud::weapon_hud_config::WeaponHudConfig;

/// Every firearm a game defines by section, the hud sections they name, each round by its ammo section, and the
/// player's own accuracy, read once at a new game.
#[derive(Clone, Debug, Default)]
pub struct WeaponConfigs {
  weapons: HashMap<String, WeaponConfig>,
  huds: HashMap<String, WeaponHudConfig>,
  ammo: BTreeMap<String, AmmoDefinition>,
  accuracy: ShooterAccuracy,
}

impl WeaponConfigs {
  /// The player's section, whose dispersion keys `CActor::Load` reads.
  const ACTOR_SECTION: &'static str = "actor";

  /// Reads every firearm of `definitions`, what a definition does not say yet from its section in `system`, each hud
  /// section they name with its motions timed by `hands`, and `[actor]`'s accuracy. A missing key keeps its default,
  /// and is an issue in `issues`, as is a hud section that does not exist, said of the key naming it. A firearm with no
  /// section is an issue and is left out.
  pub fn read(
    system: &ConfigFile,
    definitions: &WeaponDefinitions,
    hands: &HandsMotions,
    issues: &mut ConfigIssues,
  ) -> Self {
    let mut weapons: HashMap<String, WeaponConfig> = HashMap::new();
    let mut huds: HashMap<String, WeaponHudConfig> = HashMap::new();
    let accuracy: ShooterAccuracy = system
      .require_section(Self::ACTOR_SECTION, issues)
      .map(|mut section| ShooterAccuracy::read(&mut section))
      .unwrap_or_default();

    for (name, definition) in definitions.get_weapons() {
      let Some(mut section): Option<ConfigReader<'_, '_>> = system.require_section(name, issues) else {
        continue;
      };
      let config: WeaponConfig = WeaponConfig::read(
        &mut section,
        definition,
        definitions.get_ammo_classes(name),
        system.get_ltx(),
      );

      if !config.hud.is_empty() && !system.has_section(&config.hud) {
        section.push_key("hud", format!("names [{}], which no config declares", config.hud));
      }

      if !config.hud.is_empty()
        && !huds.contains_key(&config.hud)
        && let Some(mut hud) = system.read_section(&config.hud, issues)
      {
        huds.insert(config.hud.clone(), WeaponHudConfig::read(&mut hud, hands));
      }

      weapons.insert(name.clone(), config);
    }

    log::info!(
      "Weapons: {} firearm sections and {} hud sections over {} hands motions",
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

  /// The hud section `name`, as a firearm's `hud` names it.
  pub fn get_hud(&self, name: &str) -> Option<&WeaponHudConfig> {
    self.huds.get(name)
  }

  /// Returns every sound the firearms' lines may play, one several name each time.
  pub fn list_sounds(&self) -> impl Iterator<Item = &str> {
    self
      .weapons
      .values()
      .flat_map(|config| config.sounds.values())
      .flat_map(|sound| sound.layers.iter().flatten())
      .map(|variant| variant.reference.as_str())
  }

  pub fn len(&self) -> usize {
    self.weapons.len()
  }

  pub fn is_empty(&self) -> bool {
    self.weapons.is_empty()
  }
}
