use xray_spawn::{AlifeClass, ClsId};
use xrf_collections::BTreeMap;
use xrf_game_config::SectionNames;

use crate::import::config_reader::ConfigReader;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::object_sections::ObjectSections;
use crate::weapon::firearm_class::FirearmClass;

/// Projectile that each round of a launcher launches, whether X-Ray has the round name it (`CWeaponRG6`) or the
/// launcher (`CWeaponRPG7`).
#[derive(Clone, Debug, Default)]
pub(crate) struct LaunchedProjectiles {
  /// Definition name of the projectile, by that of the round.
  projectiles: BTreeMap<String, String>,
}

impl LaunchedProjectiles {
  /// Key by which a round names its projectile.
  const ROUND_KEY: &'static str = "fake_grenade_name";

  /// Key by which a rocket launcher names the projectile of all its rounds.
  const LAUNCHER_KEY: &'static str = "rocket_class";

  /// Reads the projectiles that the rounds and the rocket launchers of `items` name. A name that is no projectile's is
  /// noted, and so is a launcher whose round has another projectile already.
  pub(crate) fn read(
    config: &ConfigReader<'_>,
    items: &ObjectSections<'_>,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> Self {
    let mut projectiles: BTreeMap<String, String> = BTreeMap::new();

    for round in items
      .iter()
      .filter(|item| item.alife_class == AlifeClass::CseAlifeItemAmmo)
    {
      if let Some(name) = round.section.get(Self::ROUND_KEY).map(str::trim)
        && let Some(projectile) = Self::find_projectile(config, round.name, Self::ROUND_KEY, name, notes)
      {
        projectiles.insert(round.definition_name.clone(), projectile);
      }
    }

    for launcher in items
      .iter()
      .filter(|item| FirearmClass::of_cls_id(&item.class) == Some(FirearmClass::RocketLauncher))
    {
      let name: &str = launcher.section.get(Self::LAUNCHER_KEY).unwrap_or_default().trim();
      let Some(projectile) = Self::find_projectile(config, launcher.name, Self::LAUNCHER_KEY, name, notes) else {
        continue;
      };

      for round in launcher
        .section
        .get("ammo_class")
        .unwrap_or_default()
        .split(',')
        .filter_map(|round| items.find(round.trim()))
      {
        let first: &String = projectiles
          .entry(round.definition_name.clone())
          .or_insert_with(|| projectile.clone());

        if *first != projectile {
          notes.push(DefinitionImportNote::of_key(
            launcher.name,
            Self::LAUNCHER_KEY,
            format!("is not used for [{}], which launches '{first}'", round.name),
          ));
        }
      }
    }

    Self { projectiles }
  }

  /// Returns the definition name of what the round `round`, a definition name, launches, or `None` for one that fires
  /// bullets.
  pub(crate) fn find(&self, round: &str) -> Option<&str> {
    self.projectiles.get(round).map(String::as_str)
  }

  /// Returns whether objects of `class` are what launchers launch.
  pub(crate) const fn is_projectile(class: &ClsId) -> bool {
    matches!(class, ClsId::GFake | ClsId::GRpg7)
  }

  /// Returns the definition name of the projectile `name`, or notes that `key` of the section `owner` names none.
  fn find_projectile(
    config: &ConfigReader<'_>,
    owner: &str,
    key: &str,
    name: &str,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> Option<String> {
    let is_projectile: bool = config
      .get_system()
      .section(name)
      .and_then(|section| ClsId::from_class_name(section.get("class")?.trim()))
      .is_some_and(|class| Self::is_projectile(&class));

    if !is_projectile {
      notes.push(DefinitionImportNote::of_key(
        owner,
        key,
        format!("'{name}' is no projectile, so nothing is launched"),
      ));
    }

    is_projectile.then(|| SectionNames::get_name(name).into_owned())
  }
}
