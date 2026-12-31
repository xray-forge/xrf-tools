use serde::Serialize;
use xrf_error::{XrfError, XrfResult};
use xrf_game_config::{ConfigIssueLog, ConfigIssues, ConfigSource};
use xrf_game_contract::{CreatureType, DamageTypeId};
use xrf_game_health::HealthConfigs;
use xrf_game_inventory::InventoryConfig;
use xrf_game_objects::{EntityName, ObjectVisual};
use xrf_game_weapons::{AmmoDefinition, DefinedWeapon, ShotValues, WeaponConfig};
use xrf_text::EditDistance;

use crate::spawn::config::game_start_configs::GameStartConfigs;
use crate::spawn::game_definitions::GameDefinitions;
use crate::spawn::new_game::new_game_options::NewGameOptions;
use crate::time_to_kill::shots_to_kill::ShotsToKill;
use crate::time_to_kill::time_to_kill_bullet::TimeToKillBullet;
use crate::time_to_kill::time_to_kill_creature::TimeToKillCreature;
use crate::time_to_kill::time_to_kill_hits::TimeToKillHits;
use crate::time_to_kill::time_to_kill_request::TimeToKillRequest;
use crate::time_to_kill::time_to_kill_round::TimeToKillRound;
use crate::time_to_kill::time_to_kill_row::TimeToKillRow;
use crate::time_to_kill::time_to_kill_target_zone::TimeToKillTargetZone;
use crate::time_to_kill::time_to_kill_zone::TimeToKillZone;

/// Shots and seconds that guns take to kill a creature, by gun, round, gear and zone of the body.
///
/// Every shot is one at the muzzle of a new gun with nothing fitted, all its bullets hit, and each is weighed on an
/// unhurt target in new gear, a stalker one of the lowest rank. So the distance, the wear of armour, bleeding, the last
/// chance, the difficulty and scripts are left out. Only what fires bullets is there: no launched round, throw or
/// strike.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimeToKillTable {
  pub target: EntityName,
  /// Visual of the target, whose clothes protect it.
  pub visual: Option<String>,
  /// Rows by gear, then gun, then round.
  pub rows: Vec<TimeToKillRow>,
}

impl TimeToKillTable {
  /// Weighs what `request` asks for by `definitions`, and by the rank factors of `configs`. Starts no game.
  ///
  /// # Errors
  ///
  /// Returns an error for a name that the definitions lack, a weapon that fires no bullets, a target that takes no
  /// hits, gear that it cannot wear, and a game with no one actor when no target is named.
  pub fn read(
    definitions: &GameDefinitions,
    configs: &dyn ConfigSource,
    request: &TimeToKillRequest,
  ) -> XrfResult<Self> {
    let mut issues: ConfigIssues = ConfigIssues::default();
    let health: HealthConfigs = definitions.create_health_configs(GameStartConfigs::read_ranks(configs, &mut issues));
    let inventory: InventoryConfig = definitions.create_inventory_config();

    ConfigIssueLog {
      target: module_path!(),
      subject: "Config",
    }
    .log(&issues);

    let target: EntityName = match &request.target {
      Some(target) => target.clone(),
      None => Self::find_actor(definitions)?,
    };
    let visual: Option<ObjectVisual> = request
      .visual
      .as_deref()
      .map(|name| Self::find_visual(definitions, &health, &target, name))
      .transpose()?;

    let create = |worn: &[EntityName]| {
      TimeToKillCreature::create(definitions, &health, &inventory, &target, visual.as_ref(), worn)
    };
    let shooter: TimeToKillCreature<'_> = create(&[])?;
    let guns: Vec<(&EntityName, WeaponConfig)> = Self::list_guns(definitions, &request.weapons)?;
    let zones: Vec<TimeToKillTargetZone<'_>> = Self::list_zones(definitions, &request.zones)?;
    let mut targets: Vec<(Vec<EntityName>, TimeToKillCreature<'_>)> = request
      .worn
      .iter()
      .map(|worn| Ok((worn.clone(), create(worn)?)))
      .collect::<XrfResult<_>>()?;

    let is_asked = |worn: &[EntityName]| request.worn.iter().any(|asked| asked == worn);

    if request.worn.is_empty() || (request.is_every_armor && !is_asked(&[])) {
      targets.insert(0, (Vec::new(), create(&[])?));
    }

    if request.is_every_armor {
      for armor in definitions.armors.list_entities() {
        let worn: Vec<EntityName> = vec![armor.clone()];

        if is_asked(&worn) {
          continue;
        }

        match create(&worn) {
          Ok(target) => targets.push((worn, target)),
          Err(error) => log::debug!("Time to kill leaves out the armour '{armor}': {error}"),
        }
      }
    }

    let mut bullets: Vec<TimeToKillBullet> = Vec::new();
    let mut rounds: Vec<TimeToKillRound<'_>> = Vec::new();

    for (weapon, config) in &guns {
      for (ammo, round, damage_type) in Self::list_rounds(definitions, config) {
        let shot: ShotValues = shooter.weigh_shot(config, round);
        let bullet: TimeToKillBullet = TimeToKillBullet {
          damage_type,
          power: shot.power.current,
          armor_piercing: shot.armor_piercing.current,
        };

        rounds.push(TimeToKillRound {
          weapon,
          config,
          ammo,
          pellets: round.pellets,
          bullet: bullets.iter().position(|known| *known == bullet).unwrap_or_else(|| {
            bullets.push(bullet);

            bullets.len() - 1
          }),
        });
      }
    }

    let mut rows: Vec<TimeToKillRow> = Vec::with_capacity(targets.len() * rounds.len());

    for (worn, target) in &targets {
      let hits: Vec<Vec<TimeToKillHits>> = bullets
        .iter()
        .map(|bullet| {
          zones
            .iter()
            .map(|zone| Self::count_hits(target, bullet, zone))
            .collect()
        })
        .collect();

      for round in &rounds {
        let bullet: &TimeToKillBullet = &bullets[round.bullet];

        rows.push(TimeToKillRow {
          weapon: round.weapon.clone(),
          ammo: round.ammo.clone(),
          worn: worn.clone(),
          pellets: round.pellets,
          power: bullet.power,
          armor_piercing: bullet.armor_piercing,
          zones: zones
            .iter()
            .zip(&hits[round.bullet])
            .map(|(zone, hits)| {
              TimeToKillZone::of_hits(zone.name, *hits, |hits| {
                ShotsToKill::of_hits(round.config, round.pellets, hits)
              })
            })
            .collect(),
        });
      }
    }

    Ok(Self {
      target,
      visual: visual.map(|visual| String::from(&*visual.name)),
      rows,
    })
  }

  /// Returns the hits by `bullet` on `zone` that kill `target`.
  fn count_hits(
    target: &TimeToKillCreature<'_>,
    bullet: &TimeToKillBullet,
    zone: &TimeToKillTargetZone<'_>,
  ) -> TimeToKillHits {
    let hits: Vec<Option<u32>> = zone.bones.iter().map(|bone| target.count_hits(bullet, *bone)).collect();

    TimeToKillHits::of_bones(&hits)
  }

  /// Returns the visual `name`, which protects `target`.
  fn find_visual(
    definitions: &GameDefinitions,
    health: &HealthConfigs,
    target: &EntityName,
    name: &str,
  ) -> XrfResult<ObjectVisual> {
    // Only a stalker is protected by its visual.
    if definitions.creatures.types.get(target) != Some(CreatureType::Stalker) {
      return Err(XrfError::invalid(format!(
        "'{target}' is no stalker, so no visual protects it"
      )));
    }

    ObjectVisual::of_name(name)
      .filter(|visual| health.get_visual(&visual.name).is_some())
      .ok_or_else(|| XrfError::invalid(format!("no definition says how the visual '{name}' protects")))
  }

  /// Returns the entity that the default new game is played as, else the only one that is an actor.
  fn find_actor(definitions: &GameDefinitions) -> XrfResult<EntityName> {
    if let Some(actor) = definitions.resolve_new_game(NewGameOptions::default())?.actor {
      return Ok(actor);
    }

    let actors: Vec<&EntityName> = definitions
      .entities
      .iter()
      .map(|(name, _)| name)
      .filter(|name| definitions.creatures.types.get(name) == Some(CreatureType::Actor))
      .collect();

    match actors.as_slice() {
      [actor] => Ok((*actor).clone()),
      _ => Err(XrfError::invalid(format!(
        "the game has {} actors and its default new game names none, so name a target",
        actors.len()
      ))),
    }
  }

  /// Returns the guns of `names`, or every gun with a round that fires bullets.
  fn list_guns<'a>(
    definitions: &'a GameDefinitions,
    names: &[EntityName],
  ) -> XrfResult<Vec<(&'a EntityName, WeaponConfig)>> {
    let weapons = definitions.weapons.get_weapons();
    let create = |weapon: &DefinedWeapon| {
      let config: WeaponConfig = WeaponConfig::of_definition(weapon);
      let has_rounds: bool = Self::list_rounds(definitions, &config).next().is_some();

      has_rounds.then_some(config)
    };

    if names.is_empty() {
      return Ok(
        weapons
          .iter()
          .filter_map(|(name, weapon)| Some((name, create(weapon)?)))
          .collect(),
      );
    }

    names
      .iter()
      .map(|name| {
        let (name, weapon) = weapons
          .get_key_value(name)
          .ok_or_else(|| Self::refuse("weapon", name.as_str(), weapons.keys().map(EntityName::as_str)))?;
        let config: WeaponConfig =
          create(weapon).ok_or_else(|| XrfError::invalid(format!("'{name}' fires no bullets that harm")))?;

        Ok((name, config))
      })
      .collect()
  }

  /// Returns the rounds of the gun of `config` that are bullets and harm, each with its damage type.
  fn list_rounds<'a>(
    definitions: &'a GameDefinitions,
    config: &'a WeaponConfig,
  ) -> impl Iterator<Item = (&'a EntityName, &'a AmmoDefinition, DamageTypeId)> {
    config
      .ammo_classes
      .iter()
      .filter(|_| config.is_gun())
      .filter_map(|ammo| {
        let round: &AmmoDefinition = definitions.weapons.get_ammo().get(ammo)?;
        let damage_type: &str = round.damage_type.as_ref()?.get_name();

        if round.projectile.is_some() {
          return None;
        }

        Some((ammo, round, definitions.damage_types.get_names().find(damage_type)?))
      })
  }

  /// Returns the zones of `names`, or every zone; one on no bone for a game without zones.
  fn list_zones<'a>(definitions: &'a GameDefinitions, names: &[String]) -> XrfResult<Vec<TimeToKillTargetZone<'a>>> {
    let zones: Vec<(&str, &[String])> = definitions.body_zones.iter().collect();

    if let Some(unknown) = names
      .iter()
      .find(|name| zones.iter().all(|(zone, _)| !zone.eq_ignore_ascii_case(name)))
    {
      return Err(Self::refuse("body zone", unknown, zones.iter().map(|(zone, _)| *zone)));
    }

    if zones.is_empty() {
      return Ok(vec![TimeToKillTargetZone {
        name: None,
        bones: vec![None],
      }]);
    }

    Ok(
      zones
        .into_iter()
        .filter(|(zone, _)| names.is_empty() || names.iter().any(|name| name.eq_ignore_ascii_case(zone)))
        .map(|(zone, bones)| TimeToKillTargetZone {
          name: Some(zone),
          bones: bones.iter().map(|bone| Some(bone.as_str())).collect(),
        })
        .collect(),
    )
  }

  /// Returns the error that no `kind` is named `name`, with the nearest of `names`.
  fn refuse<'a>(kind: &str, name: &str, names: impl IntoIterator<Item = &'a str>) -> XrfError {
    let closest: String = EditDistance::find_closest(name, names)
      .map(|closest| format!("; did you mean '{closest}'?"))
      .unwrap_or_default();

    XrfError::invalid(format!("no definition declares the {kind} '{name}'{closest}"))
  }
}
