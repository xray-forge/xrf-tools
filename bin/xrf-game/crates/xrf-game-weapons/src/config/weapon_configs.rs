use std::borrow::Cow;

use xrf_collections::HashMap;
use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader};
use xrf_spawn::ClsId;

use crate::config::ammo_config::AmmoConfig;
use crate::config::shooter_accuracy::ShooterAccuracy;
use crate::config::weapon_config::WeaponConfig;
use crate::config::weapon_kind::WeaponKind;
use crate::hud::hands_motions::HandsMotions;
use crate::hud::weapon_hud_config::WeaponHudConfig;

/// Every firearm section of a tree's configs by name, the hud sections they name, each ammo section they load, and the
/// player's own accuracy, read once at a new game.
#[derive(Clone, Debug, Default)]
pub struct WeaponConfigs {
  weapons: HashMap<String, WeaponConfig>,
  huds: HashMap<String, WeaponHudConfig>,
  ammo: HashMap<String, AmmoConfig>,
  accuracy: ShooterAccuracy,
}

impl WeaponConfigs {
  /// The player's section, whose dispersion keys `CActor::Load` reads.
  const ACTOR_SECTION: &'static str = "actor";

  /// Configs of no player accuracy, which [`Self::with_accuracy`] sets.
  pub fn new(
    weapons: impl IntoIterator<Item = (String, WeaponConfig)>,
    huds: impl IntoIterator<Item = (String, WeaponHudConfig)>,
    ammo: impl IntoIterator<Item = (String, AmmoConfig)>,
  ) -> Self {
    Self {
      weapons: weapons.into_iter().collect(),
      huds: huds.into_iter().collect(),
      ammo: ammo.into_iter().collect(),
      accuracy: ShooterAccuracy::default(),
    }
  }

  /// Returns the configs with the player's own `accuracy`.
  #[must_use]
  pub fn with_accuracy(self, accuracy: ShooterAccuracy) -> Self {
    Self { accuracy, ..self }
  }

  /// Reads every section of `system` whose `class` makes a firearm modelled here, each hud section they name with its
  /// motions timed by `hands`, each ammo section they load, and `[actor]`'s accuracy. A missing key keeps its default,
  /// and is an issue in `issues`, as is a hud or ammo section that does not exist, said of the key naming it.
  pub fn read(system: &ConfigFile, hands: &HandsMotions, issues: &mut ConfigIssues) -> Self {
    let mut weapons: HashMap<String, WeaponConfig> = HashMap::new();
    let mut huds: HashMap<String, WeaponHudConfig> = HashMap::new();
    let mut ammo: HashMap<String, AmmoConfig> = HashMap::new();
    let accuracy: ShooterAccuracy = system
      .require_section(Self::ACTOR_SECTION, issues)
      .map(|mut section| ShooterAccuracy::read(&mut section))
      .unwrap_or_default();

    for name in system.get_section_names() {
      let Some(mut section): Option<ConfigReader<'_, '_>> = system.read_section(name, issues) else {
        continue;
      };
      let Some(kind): Option<WeaponKind> = section
        .get_text("class")
        .and_then(|class| ClsId::from_class_name(class.trim()))
        .and_then(|class| WeaponKind::from_cls_id(&class))
      else {
        continue;
      };
      let config: WeaponConfig = WeaponConfig::read(&mut section, kind, system.get_ltx());

      if !config.hud.is_empty() && !system.has_section(&config.hud) {
        section.push_key("hud", format!("names [{}], which no config declares", config.hud));
      }

      for class in &config.ammo_classes {
        if !system.has_section(class) {
          section.push_key("ammo_class", format!("names [{class}], which no config declares"));
        }
      }

      if !config.hud.is_empty()
        && !huds.contains_key(&config.hud)
        && let Some(mut hud) = system.read_section(&config.hud, issues)
      {
        huds.insert(config.hud.clone(), WeaponHudConfig::read(&mut hud, hands));
      }

      for class in &config.ammo_classes {
        if !ammo.contains_key(class)
          && let Some(mut section) = system.read_section(class, issues)
        {
          ammo.insert(class.clone(), AmmoConfig::read(&mut section));
        }
      }

      weapons.insert(String::from(name), config);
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
      ammo,
      accuracy,
    }
  }

  /// The round of ammo `section`; one changing nothing for a section not loaded.
  pub fn get_ammo(&self, section: &str) -> Cow<'_, AmmoConfig> {
    self
      .ammo
      .get(section)
      .map_or_else(|| Cow::Owned(AmmoConfig::default()), Cow::Borrowed)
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
