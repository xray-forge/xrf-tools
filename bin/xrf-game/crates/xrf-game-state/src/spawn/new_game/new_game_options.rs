use std::fmt::{Display, Formatter, Result};

use xrf_collections::BTreeMap;
use xrf_game_contract::Difficulty;
use xrf_game_definition::DefinitionChoice;
use xrf_game_inventory::LoadoutChoice;
use xrf_game_objects::EntityName;

/// What the one who starts a new game chooses of it: the menu, a console line, a script or code. The rest comes from
/// its definition.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct NewGameOptions {
  /// Name of the new game's definition; the default one when left out.
  pub game: Option<String>,
  /// Spawn in the tree's `spawns` directory.
  pub spawn: Option<String>,
  /// Seed of every random draw; from the clock when left out.
  pub seed: Option<u64>,
  pub difficulty: Option<Difficulty>,
  /// Entity the player plays; the spawn's own actor when nothing names one.
  pub actor: Option<EntityName>,
  /// Items the player starts with; its entity's own loadout when nothing names one.
  pub loadout: Option<LoadoutChoice>,
  /// Facts by name, each with its value as a definition writes it. They add to those of the definition.
  pub facts: BTreeMap<String, String>,
}

impl NewGameOptions {
  /// Value of a fact given without one.
  pub const FACT_VALUE: &'static str = "true";

  /// Fills what is left out from `defaults`, all but the definition's name.
  pub(crate) fn or(self, defaults: &Self) -> Self {
    let mut facts: BTreeMap<String, String> = defaults.facts.clone();

    facts.extend(self.facts);

    Self {
      game: self.game,
      spawn: self.spawn.or_else(|| defaults.spawn.clone()),
      seed: self.seed.or(defaults.seed),
      difficulty: self.difficulty.or(defaults.difficulty),
      actor: self.actor.or_else(|| defaults.actor.clone()),
      loadout: self.loadout.or_else(|| defaults.loadout.clone()),
      facts,
    }
  }
}

/// Writes what is chosen, as `a new game from spawn 'all' with seed 7 at difficulty veteran`.
impl Display for NewGameOptions {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
    formatter.write_str("a new game")?;

    if let Some(game) = &self.game {
      write!(formatter, " '{game}'")?;
    }

    if let Some(spawn) = &self.spawn {
      write!(formatter, " from spawn '{spawn}'")?;
    }

    if let Some(seed) = self.seed {
      write!(formatter, " with seed {seed}")?;
    }

    if let Some(difficulty) = self.difficulty {
      write!(formatter, " at difficulty {}", difficulty.get_name())?;
    }

    if let Some(actor) = &self.actor {
      write!(formatter, ", played as '{actor}'")?;
    }

    if let Some(loadout) = &self.loadout {
      write!(formatter, ", with the {loadout}")?;
    }

    if !self.facts.is_empty() {
      let facts: Vec<String> = self
        .facts
        .iter()
        .map(|(fact, value)| format!("{fact} = {value}"))
        .collect();

      write!(formatter, ", with the facts {}", facts.join(", "))?;
    }

    Ok(())
  }
}
