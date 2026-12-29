use xrf_collections::{BTreeMap, BTreeSet};
use xrf_error::{XrfError, XrfResult};
use xrf_game_contract::{CreatureType, CreatureTypes};
use xrf_game_definition::DefinitionLoader;
use xrf_game_facts::{FactDefinitions, WorldFacts};
use xrf_game_inventory::LoadoutChoice;
use xrf_game_objects::EntityName;
use xrf_text::EditDistance;

use crate::spawn::new_game::new_game::NewGame;
use crate::spawn::new_game::new_game_definition::NewGameDefinition;
use crate::spawn::new_game::new_game_options::NewGameOptions;

/// New games of a tree's definitions, by name.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct NewGameDefinitions {
  games: BTreeMap<String, NewGameOptions>,
}

impl NewGameDefinitions {
  /// Name of the definition that a start naming none uses. A tree may leave it out.
  pub const DEFAULT: &'static str = "default";

  /// Reads every new game of `loader`.
  ///
  /// It is a failure to name an entity that is no `actor` by `types`, or a value that its fact in `facts` does not
  /// take.
  pub(crate) fn read(loader: &mut DefinitionLoader, types: &CreatureTypes, facts: &FactDefinitions) -> Self {
    let definitions: BTreeMap<String, NewGameDefinition> = loader.read();
    let games: BTreeMap<String, NewGameOptions> = definitions
      .into_iter()
      .map(|(name, definition)| (name, Self::create_options(definition)))
      .collect();

    for (name, game) in &games {
      if let Some(actor) = &game.actor
        && types.get(actor) != Some(CreatureType::Actor)
      {
        loader.push_failure::<NewGameDefinition>(
          name,
          "actor",
          format!("'{actor}' is no creature of the type 'actor', so it cannot be played"),
        );
      }

      for (fact, value) in &game.facts {
        if let Err(error) = WorldFacts::default().set(facts, fact, Some(value)) {
          loader.push_definition_failure::<NewGameDefinition>(name, error.to_string());
        }
      }
    }

    Self { games }
  }

  /// Settles the new game that `options` choose, with what they leave out as the definition they name has it.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a name that no definition declares.
  pub fn resolve(&self, options: NewGameOptions) -> XrfResult<NewGame> {
    let defaults: Option<&NewGameOptions> = match &options.game {
      Some(name) => Some(self.games.get(name).ok_or_else(|| {
        let closest: String = EditDistance::find_closest(name, self.games.keys().map(String::as_str))
          .map(|closest| format!("; did you mean '{closest}'?"))
          .unwrap_or_default();

        XrfError::invalid(format!("no definition declares the new game '{name}'{closest}"))
      })?),
      None => self.games.get(Self::DEFAULT),
    };

    Ok(NewGame::from(match defaults {
      Some(defaults) => options.or(defaults),
      None => options,
    }))
  }

  /// Returns every new game by its name, as the options its definition gives.
  pub fn iter(&self) -> impl Iterator<Item = (&str, &NewGameOptions)> {
    self.games.iter().map(|(name, game)| (name.as_str(), game))
  }

  /// Lists the spawns that the new games start in, with that of a start naming none.
  pub fn list_spawns(&self) -> BTreeSet<String> {
    let default: Option<NewGameOptions> = (!self.games.contains_key(Self::DEFAULT)).then(NewGameOptions::default);

    self
      .games
      .values()
      .chain(&default)
      .map(|game| {
        game
          .spawn
          .clone()
          .unwrap_or_else(|| String::from(NewGame::DEFAULT_SPAWN))
      })
      .collect()
  }

  fn create_options(definition: NewGameDefinition) -> NewGameOptions {
    let NewGameDefinition {
      spawn,
      difficulty,
      actor,
      loadout,
      facts,
    } = definition;

    NewGameOptions {
      game: None,
      spawn,
      seed: None,
      difficulty,
      actor: actor.map(|actor| EntityName::new(actor.get_name())),
      loadout: loadout.map(|loadout| LoadoutChoice::Named(String::from(loadout.get_name()))),
      facts: facts
        .into_values()
        .map(|line| {
          (
            String::from(line.fact.get_name()),
            line.value.unwrap_or_else(|| String::from(NewGameOptions::FACT_VALUE)),
          )
        })
        .collect(),
    }
  }
}
