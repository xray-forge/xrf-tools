use serde::{Deserialize, Serialize};
use xrf_collections::BTreeMap;
use xrf_game_command::{CommandArgumentError, CommandArguments, CommandDeclaration, CommandValues, Release};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_inventory::LoadoutChoice;
use xrf_game_objects::EntityName;
use xrf_game_state::{DifficultyChoice, NewGame, NewGameOptions};

use crate::console::game_server_effect::GameServerEffect;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `start`, each of them optional: a new game's definition gives what is left out.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub struct GameStartArguments {
  /// Seed of every random draw; from the clock by default
  pub seed: Option<u64>,
  /// Definition of the new game, which gives what the line leaves out; the one named default without it
  #[argument(named)]
  pub game: Option<String>,
  /// Entity to play, a creature of the type actor
  #[argument(named)]
  pub actor: Option<String>,
  /// Loadout the player starts with, by the name of its definition
  #[argument(named)]
  pub loadout: Option<String>,
  /// Preset of a difficulty, once for each difficulty; the game's saves keep them
  #[argument(named, usage = "[difficulties=<difficulty>:<preset>...]")]
  pub difficulties: Vec<String>,
  /// Fact the game starts with, as fact or fact:value, once for each
  #[argument(named, usage = "[facts=<fact>[:<value>]...]")]
  pub facts: Vec<String>,
}

impl GameStartArguments {
  /// Sign between a fact and its value.
  const FACT_VALUE: char = ':';
}

/// Chooses what the arguments give, with a fact given alone set to true.
///
/// # Errors
///
/// Returns the reason for a word of `difficulties` that names no difficulty or no preset, or a difficulty named twice.
impl TryFrom<GameStartArguments> for NewGameOptions {
  type Error = String;

  fn try_from(arguments: GameStartArguments) -> Result<Self, String> {
    let mut difficulties: BTreeMap<String, DifficultyChoice> = BTreeMap::new();

    for word in &arguments.difficulties {
      let (difficulty, choice): (String, DifficultyChoice) = DifficultyChoice::parse(word)?;

      if difficulties.insert(difficulty.clone(), choice).is_some() {
        return Err(format!("the difficulty '{difficulty}' is given two presets"));
      }
    }

    Ok(Self {
      game: arguments.game,
      seed: arguments.seed,
      difficulties,
      actor: arguments.actor.map(|actor| EntityName::new(&actor)),
      loadout: arguments.loadout.map(LoadoutChoice::Named),
      facts: arguments
        .facts
        .iter()
        .map(|fact| {
          let (fact, value): (&str, &str) = fact
            .split_once(GameStartArguments::FACT_VALUE)
            .unwrap_or((fact, Self::FACT_VALUE));

          (String::from(fact), String::from(value))
        })
        .collect(),
    })
  }
}

/// `start [seed]`, X-Ray's `start`: requests a new game, which stops the running one, and answers
/// with what was chosen of it. Available in release runs.
///
/// The rest is given by name, as in `start actor=bandit difficulties=gameplay:veteran`, and may be any of it.
pub struct GameStartCommand;

impl GameStartCommand {
  /// Reads the values of a `start` option on the game's command line with the console's own parser, so both take the
  /// same words.
  ///
  /// # Errors
  ///
  /// Returns the console's refusal of the same words.
  pub fn read_words(words: &[&str]) -> Result<GameStartArguments, CommandArgumentError> {
    Self::read_arguments(&CommandValues::read_words(&Self::signature(), &words.join(" "))?)
  }
}

impl CommandDeclaration for GameStartCommand {
  const NAME: &'static str = "start";
  const ABOUT: &'static str = "starts a new game, on the level its actor is placed on. It stops any running game. \
    Whatever is left out comes from the new game's definition, else it is a seed from the clock, each difficulty at \
    its default preset and the actor placed";

  type Availability = Release;
  type Arguments = GameStartArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameStartCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameStartArguments) -> ConsoleReply {
    let mut options: NewGameOptions = match arguments.try_into() {
      Ok(options) => options,
      Err(reason) => return ConsoleReply::Now(ConsoleAnswer::fail(reason)),
    };

    // Settled here, so the answer names it.
    options.seed.get_or_insert_with(NewGame::create_seed);

    let answer: String = format!("Starting {options}");

    line.effects.push(GameServerEffect::Start { options });

    ConsoleReply::Now(ConsoleAnswer::succeed(vec![answer]))
  }
}
