use xray_spawn::{Patrol, PatrolPoint};
use xrf_collections::btree_map::Entry;
use xrf_collections::{BTreeMap, BTreeSet, HashMap};
use xrf_definition::DefinitionKey;
use xrf_game_definition::{DefinitionPart, DefinitionWriter, WrittenDefinition};
use xrf_game_state::{PatrolDefinition, PatrolPointDefinition};
use xrf_math::glam::Vec3;

use crate::import::config_vector::ConfigVector;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;
use crate::import::xray_spawn::XraySpawn;
use crate::level::level_import::LevelImport;
use crate::patrol::imported_patrol::ImportedPatrol;

/// Import of the patrol paths of a spawn.
pub(crate) struct PatrolImport;

impl PatrolImport {
  /// Name of the file that each level has among its own.
  const FILE_NAME: &'static str = "patrols";

  /// Node that a point has where no ground is near it.
  const NO_GROUND: u32 = u32::MAX;

  /// Reads each patrol of `spawn` into the file of its level. One left out is noted, and so is one whose level only its
  /// name tells.
  pub(crate) fn read_all(spawn: &XraySpawn, notes: &mut Vec<DefinitionImportNote>) -> Vec<DefinitionText> {
    let levels: HashMap<u8, String> = spawn.list_level_names();
    let areas: BTreeMap<&str, BTreeSet<&str>> = Self::list_areas(spawn, &levels);
    let mut files: BTreeMap<&str, BTreeMap<String, WrittenDefinition>> = BTreeMap::new();

    for patrol in &spawn.patrols {
      let own_name: String = DefinitionKey::clean_name(&patrol.name);
      let subject: String = format!("patrol {}", patrol.name);
      let ImportedPatrol { level, definition } = match Self::read(patrol, spawn, &levels, &areas, &subject, notes) {
        Ok(read) => read,
        Err(reason) => {
          notes.push(DefinitionImportNote::of_section(
            &subject,
            &format!("is left out: {reason}"),
          ));

          continue;
        }
      };

      if PatrolDefinition::describe().has_part(&own_name) {
        notes.push(DefinitionImportNote::of_section(
          &subject,
          "is left out: its name is that of a part of a patrol, so give it another",
        ));

        continue;
      }

      match files.entry(level).or_default().entry(format!("{level}.{own_name}")) {
        Entry::Occupied(_) => notes.push(DefinitionImportNote::of_section(
          &subject,
          &format!("is left out: another patrol of '{level}' takes the name '{own_name}'"),
        )),
        Entry::Vacant(entry) => {
          if own_name != patrol.name {
            notes.push(DefinitionImportNote::of_section(
              &subject,
              &format!("is '{own_name}' here, and nothing finds it by its old name"),
            ));
          }

          entry.insert(definition);
        }
      }
    }

    files
      .into_iter()
      .map(|(level, patrols)| DefinitionText::of_definitions(LevelImport::get_path(level, Self::FILE_NAME), &patrols))
      .collect()
  }

  /// Reads `patrol`, on the level it lies on.
  ///
  /// # Errors
  ///
  /// Returns why the patrol is left out.
  fn read<'l>(
    patrol: &Patrol,
    spawn: &XraySpawn,
    levels: &'l HashMap<u8, String>,
    areas: &BTreeMap<&str, BTreeSet<&'l str>>,
    subject: &str,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> Result<ImportedPatrol<'l>, String> {
    let on: BTreeSet<&'l str> = Self::list_levels(patrol, spawn, levels);
    let area: &str = Self::get_area(&patrol.name);
    let level: &'l str = match (Self::get_only(&on), areas.get(area).and_then(Self::get_only)) {
      (Some(level), _) => level,
      (None, _) if !on.is_empty() => {
        return Err(format!("it has points on {}", Vec::from_iter(on).join(" and ")));
      }
      (None, Some(level)) => {
        notes.push(DefinitionImportNote::of_section(
          subject,
          &format!("stands on no ground, so it is put on '{level}', as every other patrol named {area}_* is"),
        ));

        level
      }
      (None, None) => {
        return Err(String::from("it stands on no ground, and its name tells no level"));
      }
    };
    let mut definition: DefinitionWriter = DefinitionWriter::new::<PatrolDefinition>();

    for (index, point) in (0..).zip(&patrol.points) {
      Self::write_point(&mut definition, patrol, index, point, subject, notes);
    }

    let definition: WrittenDefinition = definition.finish();

    if definition.get_issues().is_empty() {
      Ok(ImportedPatrol { level, definition })
    } else {
      Err(definition.get_issues().join("; "))
    }
  }

  /// Lists the levels of the patrols of each area, those whose names start with the same word.
  fn list_areas<'a>(spawn: &'a XraySpawn, levels: &'a HashMap<u8, String>) -> BTreeMap<&'a str, BTreeSet<&'a str>> {
    let mut areas: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();

    for patrol in &spawn.patrols {
      areas
        .entry(Self::get_area(&patrol.name))
        .or_default()
        .extend(Self::list_levels(patrol, spawn, levels));
    }

    areas
  }

  /// Returns the first word of a patrol's `name`, which its makers give all those of one level: `zat` of
  /// `zat_b20_walk`.
  fn get_area(name: &str) -> &str {
    name.split_once('_').map_or(name, |(area, _)| area)
  }

  /// Lists the levels that the points of `patrol` stand on. A point above no ground has any vertex, so it tells none.
  fn list_levels<'l>(patrol: &Patrol, spawn: &XraySpawn, levels: &'l HashMap<u8, String>) -> BTreeSet<&'l str> {
    patrol
      .points
      .iter()
      .filter(|point| point.level_vertex_id != Self::NO_GROUND)
      .filter_map(|point| levels.get(&spawn.find_vertex_level(point.game_vertex_id)?))
      .map(String::as_str)
      .collect()
  }

  /// Returns the level of `levels` when there is one alone.
  fn get_only<'l>(levels: &BTreeSet<&'l str>) -> Option<&'l str> {
    levels.first().copied().filter(|_| levels.len() == 1)
  }

  /// Writes `point`, the one at `index` of `patrol`, with the links out of it.
  fn write_point(
    definition: &mut DefinitionWriter,
    patrol: &Patrol,
    index: u32,
    point: &PatrolPoint,
    subject: &str,
    notes: &mut Vec<DefinitionImportNote>,
  ) {
    let path: String = format!("points.{}", index + 1);
    let mut links: Vec<String> = Vec::new();
    let mut weights: Vec<f32> = Vec::new();

    for (to, weight) in patrol
      .links
      .iter()
      .filter(|link| link.index == index)
      .flat_map(|link| &link.links)
    {
      if *to == index {
        notes.push(DefinitionImportNote::of_key(
          subject,
          &path,
          "loses a link that leads to the point itself",
        ));
      } else {
        links.push((to + 1).to_string());
        weights.push(*weight);
      }
    }

    definition.write(
      &format!("{path}.position"),
      ConfigVector::of(Vec3::from(&point.position)),
    );

    if !links.is_empty() {
      definition.write(&format!("{path}.links"), links.join(", "));
    }

    if weights
      .iter()
      .any(|weight| *weight != PatrolPointDefinition::DEFAULT_WEIGHT)
    {
      let weights: Vec<String> = weights.iter().map(f32::to_string).collect();

      definition.write(&format!("{path}.link_weights"), weights.join(", "));
    }

    // The name that X-Ray's editor gives a point only numbers it.
    if !point.name.is_empty() && point.name != format!("wp{index:02}") {
      definition.write(&format!("{path}.name"), &point.name);
    }

    if point.flags != 0 {
      let flags: Vec<String> = (0..u32::BITS)
        .filter(|flag| point.flags & (1 << flag) != 0)
        .map(|flag| flag.to_string())
        .collect();

      definition.write(&format!("{path}.flags"), flags.join(", "));
    }
  }
}
