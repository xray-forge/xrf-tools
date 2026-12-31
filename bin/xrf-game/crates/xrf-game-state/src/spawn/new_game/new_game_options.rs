use std::fmt::{Display, Formatter, Result};

use xrf_collections::BTreeMap;
use xrf_game_inventory::LoadoutChoice;
use xrf_game_objects::EntityName;

use crate::difficulty::difficulty_choice::DifficultyChoice;

/// Choices of the one who starts a new game: the menu, a console line, a script or code. The rest comes from its
/// definition.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct NewGameOptions {
  /// Name of the new game's definition; the default one when left out.
  pub game: Option<String>,
  /// Seed of every random draw; from the clock when left out.
  pub seed: Option<u64>,
  /// Choice that the game plays of each difficulty, by the difficulty's name; its default preset when nothing names
  /// one.
  pub difficulties: BTreeMap<String, DifficultyChoice>,
  /// Entity the player plays; the actor placed when nothing names one.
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
    let mut difficulties: BTreeMap<String, DifficultyChoice> = defaults.difficulties.clone();
    let mut facts: BTreeMap<String, String> = defaults.facts.clone();

    difficulties.extend(self.difficulties);
    facts.extend(self.facts);

    Self {
      game: self.game,
      seed: self.seed.or(defaults.seed),
      difficulties,
      actor: self.actor.or_else(|| defaults.actor.clone()),
      loadout: self.loadout.or_else(|| defaults.loadout.clone()),
      facts,
    }
  }
}

/// Writes what is chosen, as `a new game 'arena' with seed 7, with the difficulties gameplay = veteran`.
impl Display for NewGameOptions {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
    formatter.write_str("a new game")?;

    if let Some(game) = &self.game {
      write!(formatter, " '{game}'")?;
    }

    if let Some(seed) = self.seed {
      write!(formatter, " with seed {seed}")?;
    }

    if !self.difficulties.is_empty() {
      let difficulties: Vec<String> = self
        .difficulties
        .iter()
        .map(|(difficulty, choice)| format!("{difficulty} = {choice}"))
        .collect();

      write!(formatter, ", with the difficulties {}", difficulties.join(", "))?;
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
