use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, CommandRefusal, CommandValues, Release};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_contract::Difficulty;
use xrf_game_inventory::LoadoutChoice;
use xrf_game_objects::EntityName;
use xrf_game_state::{NewGame, NewGameOptions};

use crate::console::game_server_effect::GameServerEffect;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `start`, each of them optional: a new game's definition gives what is left out.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub struct GameStartArguments {
  /// Seed of every random draw; from the clock by default
  pub seed: Option<u64>,
  /// Difficulty of the new game, kept in its saves
  #[argument(choice)]
  pub difficulty: Option<Difficulty>,
  /// Definition of the new game, which gives what the line leaves out; the one named default without it
  #[argument(named)]
  pub game: Option<String>,
  /// Entity to play, a creature of the type actor
  #[argument(named)]
  pub actor: Option<String>,
  /// Loadout the player starts with, by the name of its definition
  #[argument(named)]
  pub loadout: Option<String>,
  /// Fact the game starts with, as fact or fact:value, once for each
  #[argument(named, usage = "[facts=<fact>[:<value>]...]")]
  pub facts: Vec<String>,
}

impl GameStartArguments {
  /// Sign between a fact and its value.
  const FACT_VALUE: char = ':';
}

/// Chooses what the arguments give, with a fact given alone set to true.
impl From<GameStartArguments> for NewGameOptions {
  fn from(arguments: GameStartArguments) -> Self {
    Self {
      game: arguments.game,
      seed: arguments.seed,
      difficulty: arguments.difficulty,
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
    }
  }
}

/// `start [seed] [difficulty]`, X-Ray's `start`: requests a new game, which stops the running one, and answers
/// with what was chosen of it. Available in release runs.
///
/// The rest is given by name, as in `start actor=bandit loadout=rich`, and may be any of it. The seed may be left out
/// before a difficulty, as in `start veteran`.
pub struct GameStartCommand;

impl GameStartCommand {
  /// Reads the values of a `start` option on the game's command line with the console's own parser, so both take the
  /// same words.
  ///
  /// # Errors
  ///
  /// Returns the console's refusal of the same words.
  pub fn read_words(words: &[&str]) -> Result<GameStartArguments, CommandRefusal> {
    Self::read_arguments(&CommandValues::read_words(&Self::signature(), &words.join(" "))?)
  }
}

impl CommandDeclaration for GameStartCommand {
  const NAME: &'static str = "start";
  const ABOUT: &'static str = "starts a new game, on the level its actor is placed on. It stops any running game. \
    Whatever is left out comes from the new game's definition, else it is a seed from the clock, the difficulty \
    stalker and the actor placed";

  type Availability = Release;
  type Arguments = GameStartArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameStartCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameStartArguments) -> ConsoleReply {
    let mut options: NewGameOptions = arguments.into();

    // Settled here, so the answer names it.
    options.seed.get_or_insert_with(NewGame::create_seed);

    let answer: String = format!("Starting {options}");

    line.effects.push(GameServerEffect::Start { options });

    ConsoleReply::Now(ConsoleAnswer::succeed(vec![answer]))
  }
}
