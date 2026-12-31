use serde::Serialize;
use xrf_error::{XrfError, XrfResult};
use xrf_game_config::{ConfigIssueLog, ConfigIssues, ConfigSource};
use xrf_game_contract::{CreatureType, DamageTypeId, Hit};
use xrf_game_health::HealthConfigs;
use xrf_game_inventory::InventoryConfig;
use xrf_game_objects::{EntityName, ObjectVisual};
use xrf_game_weapons::{AmmoDefinition, DefinedWeapon, ShotValues, WeaponConfig};
use xrf_math::glam::Vec3;
use xrf_text::EditDistance;

use crate::spawn::config::game_start_configs::GameStartConfigs;
use crate::spawn::game_definitions::GameDefinitions;
use crate::spawn::new_game::new_game_options::NewGameOptions;
use crate::time_to_kill::shots_to_kill::ShotsToKill;
use crate::time_to_kill::time_to_kill_creature::TimeToKillCreature;
use crate::time_to_kill::time_to_kill_request::TimeToKillRequest;
use crate::time_to_kill::time_to_kill_row::TimeToKillRow;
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
    let zones: Vec<(&str, &[String])> = Self::list_zones(definitions, &request.zones)?;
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

    let mut rows: Vec<TimeToKillRow> = Vec::new();

    for (worn, target) in &targets {
      for (weapon, config) in &guns {
        for (ammo, round, damage_type) in Self::list_rounds(definitions, config) {
          let shot: ShotValues = shooter.weigh_shot(config, round);
          let count = |bone: Option<&str>| -> Option<ShotsToKill> {
            let hits: u32 = target.count_hits(&Hit {
              target: target.get_id(),
              owner: target.get_id(),
              weapon: None,
              bone: bone.map(String::from),
              damage_type,
              power: shot.power.current,
              armor_piercing: shot.armor_piercing.current,
              direction: Vec3::ZERO,
              impulse: 0.0,
            })?;

            Some(ShotsToKill::of_hits(config, round.pellets, hits))
          };

          rows.push(TimeToKillRow {
            weapon: (*weapon).clone(),
            ammo: ammo.clone(),
            worn: worn.clone(),
            pellets: round.pellets,
            power: shot.power.current,
            armor_piercing: shot.armor_piercing.current,
            zones: if zones.is_empty() {
              vec![TimeToKillZone::of_shots(None, &[count(None)])]
            } else {
              zones
                .iter()
                .map(|(zone, bones)| {
                  let shots: Vec<Option<ShotsToKill>> = bones.iter().map(|bone| count(Some(bone))).collect();

                  TimeToKillZone::of_shots(Some(zone), &shots)
                })
                .collect()
            },
          });
        }
      }
    }

    Ok(Self {
      target,
      visual: visual.map(|visual| String::from(&*visual.name)),
      rows,
    })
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

  /// Returns the zones of `names`, or every zone, each with its bones; none for a game without zones, whose hits are on
  /// no bone.
  fn list_zones<'a>(definitions: &'a GameDefinitions, names: &'a [String]) -> XrfResult<Vec<(&'a str, &'a [String])>> {
    let zones: Vec<(&str, &[String])> = definitions.body_zones.iter().collect();

    if let Some(unknown) = names
      .iter()
      .find(|name| zones.iter().all(|(zone, _)| !zone.eq_ignore_ascii_case(name)))
    {
      return Err(Self::refuse("body zone", unknown, zones.iter().map(|(zone, _)| *zone)));
    }

    Ok(
      zones
        .into_iter()
        .filter(|(zone, _)| names.is_empty() || names.iter().any(|name| name.eq_ignore_ascii_case(zone)))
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

  /// Describes the rows as text: a heading for each set of gear, then a line for each gun and round, with the shots and
  /// seconds for each zone.
  pub fn describe(&self) -> String {
    let mut lines: Vec<String> = Vec::new();

    for rows in self.rows.chunk_by(|first, second| first.worn == second.worn) {
      let worn: String = if rows[0].worn.is_empty() {
        String::from("nothing")
      } else {
        rows[0]
          .worn
          .iter()
          .map(EntityName::as_str)
          .collect::<Vec<_>>()
          .join(", ")
      };
      let clothes: String = self
        .visual
        .as_ref()
        .map(|visual| format!(" as {visual}"))
        .unwrap_or_default();
      let mut cells: Vec<Vec<String>> = vec![
        ["weapon", "ammo", "power", "piercing"]
          .into_iter()
          .map(String::from)
          .chain(
            rows[0]
              .zones
              .iter()
              .map(|zone| zone.zone.clone().unwrap_or_else(|| String::from("body"))),
          )
          .collect(),
      ];

      cells.extend(rows.iter().map(|row| {
        let power: String = if row.pellets > 1 {
          format!("{}x{:.3}", row.pellets, row.power)
        } else {
          format!("{:.3}", row.power)
        };

        [
          row.weapon.to_string(),
          row.ammo.to_string(),
          power,
          format!("{:.3}", row.armor_piercing),
        ]
        .into_iter()
        .chain(row.zones.iter().map(ToString::to_string))
        .collect()
      }));

      if !lines.is_empty() {
        lines.push(String::new());
      }

      lines.push(format!("{}{clothes}, wearing {worn}", self.target));
      lines.extend(Self::align(&cells));
    }

    lines.join("\n")
  }

  /// Returns a line for each row of `cells`, with every column as wide as its widest cell.
  fn align(cells: &[Vec<String>]) -> Vec<String> {
    let columns: usize = cells.first().map_or(0, Vec::len);
    let widths: Vec<usize> = (0..columns)
      .map(|column| cells.iter().map(|row| row[column].len()).max().unwrap_or(0))
      .collect();

    cells
      .iter()
      .map(|row| {
        let line: Vec<String> = row
          .iter()
          .zip(&widths)
          .map(|(cell, width)| format!("{cell:<width$}"))
          .collect();

        String::from(line.join("  ").trim_end())
      })
      .collect()
  }
}
