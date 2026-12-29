use std::time::{SystemTime, UNIX_EPOCH};

use xrf_collections::BTreeMap;
use xrf_game_inventory::LoadoutChoice;
use xrf_game_objects::EntityName;

use crate::spawn::new_game::new_game_options::NewGameOptions;
use crate::state::game_rules::GameRules;

/// New game with everything about it settled. The same one starts the same game, so a recording names it whole.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NewGame {
  /// Seed of every random draw.
  pub seed: u64,
  pub rules: GameRules,
  /// Entity the player plays; `None` for the actor placed.
  pub actor: Option<EntityName>,
  /// Items the player starts with; `None` for its entity's own loadout.
  pub loadout: Option<LoadoutChoice>,
  /// Values of facts by name, in place of their defaults.
  pub facts: BTreeMap<String, String>,
}

impl NewGame {
  /// Bits of a created seed: as many as every JSON number and console line holds, so one that is logged can be given
  /// again.
  const SEED_BITS: u32 = 53;

  /// Creates a seed from the wall clock's nanoseconds.
  pub fn create_seed() -> u64 {
    let nanoseconds: u64 = SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .map_or(0, |since| since.as_nanos() as u64);

    nanoseconds & ((1 << Self::SEED_BITS) - 1)
  }
}

/// Settles what `options` leave out: the usual difficulty, and a seed from the clock.
impl From<NewGameOptions> for NewGame {
  fn from(options: NewGameOptions) -> Self {
    let NewGameOptions {
      game: _,
      seed,
      difficulty,
      actor,
      loadout,
      facts,
    } = options;

    Self {
      seed: seed.unwrap_or_else(Self::create_seed),
      rules: GameRules {
        difficulty: difficulty.unwrap_or_default(),
      },
      actor,
      loadout,
      facts,
    }
  }
}

/// Chooses everything as `game` has it.
impl From<NewGame> for NewGameOptions {
  fn from(game: NewGame) -> Self {
    let NewGame {
      seed,
      rules: GameRules { difficulty },
      actor,
      loadout,
      facts,
    } = game;

    Self {
      game: None,
      seed: Some(seed),
      difficulty: Some(difficulty),
      actor,
      loadout,
      facts,
    }
  }
}
