use xrf_error::{XrfError, XrfResult};
use xrf_game_definition::{DefinitionChoice, DefinitionKind, DefinitionType, DefinitionWriter};
use xrf_game_relations::{
  Attitude, FactionDefinition, FactionKind, RelationDefinitions, RelationScaleDefinition, SpeciesDefinition,
  SpeciesKind,
};
use xrf_ltx::read_engine_float;

use crate::import::config_reader::ConfigReader;
use crate::import::config_section::ConfigSection;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;
use crate::relation::relation_defaults::RelationDefaults;
use crate::relation::relation_matrix::RelationMatrix;

/// Import of X-Ray's communities as factions, and of its monster communities as species, with how each regards the
/// others and the levels that the numbers fall into.
#[derive(Clone, Debug)]
pub(crate) struct RelationImport {
  factions: RelationMatrix,
  species: RelationMatrix,
  /// Least number of a neutral relation between two people; `None` when the config lacks it.
  neutral_from: Option<i32>,
  /// Least number of a friendly one.
  friend_from: Option<i32>,
}

impl RelationImport {
  /// File for factions with their scale, under a tree's `definitions`.
  const FACTIONS_PATH: &'static str = "game/factions.ltx";

  /// File for species with their scale.
  const SPECIES_PATH: &'static str = "game/species.ltx";

  /// Section of the factions' names and levels.
  const FACTIONS: &'static str = "game_relations";

  /// Section of how factions regard each other.
  const FACTION_RELATIONS: &'static str = "communities_relations";

  /// Section of the species' names.
  const SPECIES: &'static str = "monster_communities";

  /// Section of how species regard each other.
  const SPECIES_RELATIONS: &'static str = "monster_relations";

  /// Numbers that X-Ray's code has a level for, from the worst enemy to the friend (`CEntityAlive::tfGetRelationType`).
  const SPECIES_NUMBERS: [i32; 4] = [-2, -1, 0, 1];

  /// Sections of relations that no definition has yet, with what each holds.
  const LEFT_OUT: [(&'static str, &'static str); 5] = [
    ("rank_relations", "how ranks regard each other"),
    ("reputation_relations", "how reputations regard each other"),
    (
      "communities_sympathy",
      "how much a faction feels what is done to one of its own",
    ),
    ("action_points", "how deeds change relations"),
    ("rank_kill_points", "how a kill changes a rank"),
  ];

  /// Reads both tables, and notes the other sections of relations that say anything. A tree without the names of one
  /// has none of its definitions.
  pub(crate) fn read(reader: &ConfigReader<'_>, notes: &mut Vec<DefinitionImportNote>) -> Self {
    let factions: RelationMatrix = RelationMatrix::read(reader, Self::FACTIONS, Self::FACTION_RELATIONS, notes);
    let species: RelationMatrix = RelationMatrix::read(reader, Self::SPECIES, Self::SPECIES_RELATIONS, notes);
    let mut read_level = |key: &str| -> Option<i32> {
      let section: ConfigSection<'_> = reader.find(Self::FACTIONS)?;
      let from: Option<i32> = section.get_i32(key);

      if from.is_none() && !factions.get_names().is_empty() {
        notes.push(DefinitionImportNote::of_key(
          Self::FACTIONS,
          key,
          "is missing, so its level has no 'from' until one is written",
        ));
      }

      from
    };
    // X-Ray's own spelling.
    let neutral_from: Option<i32> = read_level("attitude_neutal_threshold");
    let friend_from: Option<i32> = read_level("attitude_friend_threshold");

    for (holder, target, number) in species.iter_cells() {
      if !Self::SPECIES_NUMBERS.contains(&number) {
        notes.push(DefinitionImportNote::of_key(
          Self::SPECIES_RELATIONS,
          holder,
          format!("regards '{target}' at {number}, which X-Ray has no level for and the game takes as the nearest"),
        ));
      }
    }

    for (name, what) in Self::LEFT_OUT {
      let has_number: bool = reader.get_system().section(name).is_some_and(|section| {
        section
          .iter()
          .flat_map(|(_, value)| value.split(','))
          .any(|item| read_engine_float(item) != 0.0)
      });

      if has_number {
        notes.push(DefinitionImportNote::of_section(
          name,
          &format!("is not imported: no definition says {what} yet"),
        ));
      }
    }

    Self {
      factions,
      species,
      neutral_from,
      friend_from,
    }
  }

  /// Writes the factions and the species, each after the scale of their kind.
  pub(crate) fn write(&self) -> [DefinitionText; 2] {
    [
      Self::write_kind::<FactionDefinition>(
        Self::FACTIONS_PATH,
        &self.factions,
        &[
          ("enemy", None, Attitude::Hostile),
          ("neutral", self.neutral_from, Attitude::Neutral),
          ("friend", self.friend_from, Attitude::Friendly),
        ],
      ),
      Self::write_kind::<SpeciesDefinition>(
        Self::SPECIES_PATH,
        &self.species,
        &[
          ("worst_enemy", None, Attitude::Hostile),
          ("enemy", Some(-1), Attitude::Hostile),
          ("neutral", Some(0), Attitude::Neutral),
          ("friend", Some(1), Attitude::Friendly),
        ],
      ),
    ]
  }

  /// Checks that the written definitions, which the game loaded as `relations`, give every number of both tables.
  ///
  /// # Errors
  ///
  /// Returns an error at the first number that they do not give.
  pub(crate) fn check(&self, relations: &RelationDefinitions) -> XrfResult {
    for (kind, matrix, table) in [
      (FactionKind::NAME, &self.factions, &relations.factions),
      (SpeciesKind::NAME, &self.species, &relations.species),
    ] {
      for (holder, target, number) in matrix.iter_cells() {
        if table.find(holder, target).map(|relation| relation.value) != Some(number as f32) {
          return Err(XrfError::invalid(format!(
            "the written definitions do not give that the {kind} '{holder}' regards '{target}' at {number}"
          )));
        }
      }
    }

    Ok(())
  }

  /// Writes the scale of `levels`, each with its least number, then each name of `matrix` as a `D`.
  fn write_kind<D: DefinitionType>(
    path: &str,
    matrix: &RelationMatrix,
    levels: &[(&str, Option<i32>, Attitude)],
  ) -> DefinitionText {
    let mut text: DefinitionText = DefinitionText::new(path);

    if matrix.get_names().is_empty() {
      return text;
    }

    let mut scale: DefinitionWriter = DefinitionWriter::new::<RelationScaleDefinition>();

    for (level, from, attitude) in levels {
      if let Some(from) = from {
        scale.write(&format!("levels.{level}.from"), from);
      }

      scale.write(&format!("levels.{level}.attitude"), attitude.get_name());
    }

    text.push(<D::Kind as DefinitionKind>::NAME, &scale.finish());

    let defaults: RelationDefaults = RelationDefaults::choose(matrix);

    for (holder, name) in matrix.get_names().iter().enumerate() {
      let mut definition: DefinitionWriter = DefinitionWriter::new::<D>();

      if let Some(number) = defaults.get_others(holder) {
        definition.write("others", number);
      }

      if let Some(number) = defaults.get_from_others(holder) {
        definition.write("from_others", number);
      }

      for (target, number) in matrix.get_row(holder).iter().enumerate() {
        if *number != defaults.get_number(holder, target) {
          definition.write(&format!("regards.{}", matrix.get_names()[target]), number);
        }
      }

      text.push(name, &definition.finish());
    }

    text
  }
}
