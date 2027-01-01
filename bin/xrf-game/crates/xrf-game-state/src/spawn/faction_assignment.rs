use xrf_character::Characters;
use xrf_collections::{BTreeMap, HashMap};
use xrf_game_config::{ConfigIssue, ConfigIssues, SectionNames, Severity};
use xrf_game_definition::{DefinitionKind, DefinitionReference};
use xrf_game_objects::{ObjectId, ObjectRegistry, PlacementKey};
use xrf_game_relations::{FactionId, FactionKind, RelationDefinitions};
use xrf_game_simulation::CharacterPart;
use xrf_game_world::{Persistent, Store};

use crate::spawn::entity::game_entities::GameEntities;

/// Assignment of a faction to each new person and squad: the one its placement gives, else its character's, else that
/// of its entity. X-Ray takes the spawn's and then the character's too (`CSE_ALifeTraderAbstract`).
pub(crate) struct FactionAssignment<'a> {
  pub(crate) relations: &'a RelationDefinitions,
  pub(crate) entities: &'a GameEntities,
  pub(crate) characters: &'a Characters,
}

impl FactionAssignment<'_> {
  /// Returns the faction of every creature and squad of a new game that has one, where `placed` are the characters that
  /// placements give. Logs how many have one, and each faction of a character that nothing declares.
  pub(crate) fn assign_all(
    &self,
    objects: &ObjectRegistry,
    placed: &HashMap<PlacementKey, CharacterPart>,
  ) -> Store<FactionId, Persistent> {
    let mut factions: Store<FactionId, Persistent> = Store::default();
    let mut undeclared: BTreeMap<&str, usize> = BTreeMap::new();

    if self.relations.factions.is_empty() {
      log::info!("Factions: none is defined, so species alone tell friend from foe");

      return factions;
    }

    for (id, record) in objects.get_records().iter() {
      if !objects.get_creatures().contains(id) && !objects.get_groups().contains(id) {
        continue;
      }

      let given: Option<&DefinitionReference<FactionKind>> = record
        .placement
        .as_ref()
        .and_then(|key| placed.get(key)?.faction.as_ref());

      match self.find(objects, id, given) {
        Ok(Some(faction)) => {
          factions.insert(id, faction, 0);
        }
        Ok(None) => {}
        Err(name) => *undeclared.entry(name).or_default() += 1,
      }
    }

    log::info!(
      "Factions: {} people and squads of the new game have one",
      factions.len()
    );

    for (name, count) in undeclared {
      log::warn!(
        "Factions: {count} characters are of '{name}' and get no faction: {}",
        Self::describe_undeclared(name)
      );
    }

    factions
  }

  /// Returns the faction of the new object `id`, where its placement gives it `given`, or `None` when nothing gives it
  /// one or the game has no factions.
  ///
  /// # Errors
  ///
  /// Returns the name of its character's faction when nothing declares it.
  pub(crate) fn find(
    &self,
    objects: &ObjectRegistry,
    id: ObjectId,
    given: Option<&DefinitionReference<FactionKind>>,
  ) -> Result<Option<FactionId>, &str> {
    if self.relations.factions.is_empty() {
      return Ok(None);
    }

    if let Some(given) = given {
      return Ok(self.relations.factions.find(given.get_name()));
    }

    let character: Option<&str> = objects
      .get_traders()
      .get(id)
      .and_then(|trader| trader.character.as_deref())
      .and_then(|character| self.characters.find_character(character)?.get_community());

    if let Some(name) = character {
      return Self::find_community(self.relations, name).map(Some).ok_or(name);
    }

    Ok(
      objects
        .get_entity(id)
        .and_then(|entity| self.entities.get(entity)?.faction.as_ref())
        .and_then(|faction| self.relations.factions.find(faction.get_name())),
    )
  }

  /// Adds a warning to `issues` for each of `characters` that names no faction or one that nothing declares. A game
  /// without factions has none to name.
  pub(crate) fn check_characters(relations: &RelationDefinitions, characters: &Characters, issues: &mut ConfigIssues) {
    if relations.factions.is_empty() {
      return;
    }

    for character in characters.get_characters().values() {
      let problem: String = match character.get_community() {
        None => String::from("names no community, so it has only the faction that its placement or its entity gives"),
        Some(name) if Self::find_community(relations, name).is_none() => format!(
          "is of '{name}' and gets no faction: {}",
          Self::describe_undeclared(name)
        ),
        Some(_) => continue,
      };

      issues.push(ConfigIssue {
        file: String::from(character.get_logical_path()),
        section: None,
        key: None,
        message: format!("the character '{}' {problem}", character.get_id()),
        severity: Severity::Warning,
      });
    }
  }

  /// Describes the faction `name` of a character as one that nothing declares.
  pub(crate) fn describe_undeclared(name: &str) -> String {
    format!(
      "nothing declares [{}.{}]",
      FactionKind::NAME,
      SectionNames::get_name(name)
    )
  }

  /// Returns the faction that the community `name` of a character became, whose dots the import wrote as underscores.
  fn find_community(relations: &RelationDefinitions, name: &str) -> Option<FactionId> {
    relations.factions.find(&SectionNames::get_name(name))
  }
}
