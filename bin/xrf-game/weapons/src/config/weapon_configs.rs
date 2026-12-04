use std::collections::HashMap;

use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader};
use xrf_spawn::ClsId;

use crate::config::weapon_config::WeaponConfig;
use crate::config::weapon_kind::WeaponKind;
use crate::hud::hands_motions::HandsMotions;
use crate::hud::weapon_hud_config::WeaponHudConfig;

/// Every firearm section of a tree's configs by name, the hud sections they name and the wear each ammo section they
/// load adds, read once at a new game.
#[derive(Clone, Debug, Default)]
pub struct WeaponConfigs {
  weapons: HashMap<String, WeaponConfig>,
  huds: HashMap<String, WeaponHudConfig>,
  /// Each loaded ammo section's wear factor (`impair`).
  impairs: HashMap<String, f32>,
}

impl WeaponConfigs {
  /// The wear factor a round adds where its section gives none.
  pub const DEFAULT_IMPAIR: f32 = 1.0;

  pub fn new(
    weapons: impl IntoIterator<Item = (String, WeaponConfig)>,
    huds: impl IntoIterator<Item = (String, WeaponHudConfig)>,
    impairs: impl IntoIterator<Item = (String, f32)>,
  ) -> Self {
    Self {
      weapons: weapons.into_iter().collect(),
      huds: huds.into_iter().collect(),
      impairs: impairs.into_iter().collect(),
    }
  }

  /// Reads every section of `system` whose `class` makes a firearm modelled here, each hud section they name with its
  /// motions timed by `hands`, and each ammo section they load. Missing keys keep their defaults and are logged at debug
  /// level under one count, as template sections never made may lack them; a hud section that does not exist is one of
  /// them.
  pub fn read(system: &ConfigFile, hands: &HandsMotions) -> Self {
    let mut weapons: HashMap<String, WeaponConfig> = HashMap::new();
    let mut huds: HashMap<String, WeaponHudConfig> = HashMap::new();
    let mut impairs: HashMap<String, f32> = HashMap::new();
    let mut issues: ConfigIssues = ConfigIssues::default();

    for name in system.get_section_names() {
      let Some(mut section): Option<ConfigReader<'_, '_>> = system.read_section(name, &mut issues) else {
        continue;
      };
      let Some(kind): Option<WeaponKind> = section
        .get_text("class")
        .and_then(|class| ClsId::from_class_name(class.trim()))
        .and_then(|class| WeaponKind::from_cls_id(&class))
      else {
        continue;
      };
      let config: WeaponConfig = WeaponConfig::read(&mut section, (kind, system.get_ltx()));

      if !config.hud.is_empty()
        && !huds.contains_key(&config.hud)
        && let Some(mut hud) = system.require_section(&config.hud, &mut issues)
      {
        huds.insert(config.hud.clone(), WeaponHudConfig::read(&mut hud, hands));
      }

      for ammo in &config.ammo_classes {
        if !impairs.contains_key(ammo)
          && let Some(mut section) = system.require_section(ammo, &mut issues)
        {
          impairs.insert(ammo.clone(), section.require_or("impair", Self::DEFAULT_IMPAIR));
        }
      }

      weapons.insert(String::from(name), config);
    }

    log::info!(
      "Weapons: {} firearm sections and {} hud sections over {} hands motions, {} keys a weapon made of one would \
       miss, listed at debug level",
      weapons.len(),
      huds.len(),
      hands.len(),
      issues.len()
    );

    for issue in &issues {
      log::debug!("Weapon config: {issue}");
    }

    Self { weapons, huds, impairs }
  }

  /// The wear factor a round of ammo `section` adds to a shot, `CCartridge`'s `impair`.
  pub fn get_impair(&self, section: &str) -> f32 {
    self.impairs.get(section).copied().unwrap_or(Self::DEFAULT_IMPAIR)
  }

  /// The firearm of `section`; `None` for a section that makes none modelled here.
  pub fn get(&self, section: &str) -> Option<&WeaponConfig> {
    self.weapons.get(section)
  }

  /// The hud section `name`, as a firearm's `hud` names it.
  pub fn get_hud(&self, name: &str) -> Option<&WeaponHudConfig> {
    self.huds.get(name)
  }

  pub fn len(&self) -> usize {
    self.weapons.len()
  }

  pub fn is_empty(&self) -> bool {
    self.weapons.is_empty()
  }
}
