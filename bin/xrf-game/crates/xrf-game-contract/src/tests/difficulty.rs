use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, CommandKind, CommandSignature, CommandValues, Release};

use crate::rules::difficulty::Difficulty;

/// A command taking the difficulty, as the game's `rules difficulty` does.
struct RulesDifficulty;

impl CommandDeclaration for RulesDifficulty {
  const NAME: &'static str = "difficulty";
  const GROUP: Option<&'static str> = Some("rules");
  const ABOUT: &'static str = "shows the game's difficulty, or sets it";

  type Availability = Release;
  type Arguments = RulesDifficultyArguments;
}

#[derive(Debug, PartialEq, Serialize, Deserialize, CommandArguments)]
struct RulesDifficultyArguments {
  /// The difficulty to play at
  #[argument(choice)]
  difficulty: Option<Difficulty>,
}

#[test]
fn is_a_command_s_choice_of_its_serde_names() {
  let signature: CommandSignature = RulesDifficulty::signature();
  let values: CommandValues = CommandValues::read_words(&signature, "veteran").unwrap();

  assert_eq!(
    signature.arguments[0].kind,
    CommandKind::Choice {
      values: &["novice", "stalker", "veteran", "master"],
    }
  );
  assert_eq!(
    signature.describe(),
    vec![
      String::from("rules difficulty [difficulty] - shows the game's difficulty, or sets it"),
      String::from("difficulty: novice, stalker, veteran, master"),
    ]
  );
  assert_eq!(
    RulesDifficulty::read_arguments(&values).unwrap(),
    RulesDifficultyArguments {
      difficulty: Some(Difficulty::Veteran),
    }
  );
  assert_eq!(
    CommandValues::read_words(&signature, "hard").map_err(|refusal| refusal.to_string()),
    Err(String::from(
      "'hard' is no difficulty: one of novice, stalker, veteran, master"
    ))
  );
}

#[test]
fn lists_every_difficulty_at_its_index_and_steps_on_to_the_hardest() {
  for (index, difficulty) in Difficulty::ALL.into_iter().enumerate() {
    assert_eq!(difficulty.get_index(), index);
  }

  assert_eq!(
    Difficulty::ALL.map(Difficulty::get_harder),
    [
      Some(Difficulty::Stalker),
      Some(Difficulty::Veteran),
      Some(Difficulty::Master),
      None
    ]
  );
}
