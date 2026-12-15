use xrf_game_command::{CommandDeclaration, CommandValues};

use crate::console::commands::weapon::game_attack_command::{GameAttackArguments, GameAttackCommand};

/// The order `attack` reads from `words` for player 1, or its refusal's words.
fn read(words: &str) -> Result<xrf_game_state::GameAttackCommand, String> {
  CommandValues::read_words(&GameAttackCommand::signature(), words)
    .and_then(|values| GameAttackCommand::read_arguments(&values))
    .map_err(|refusal| refusal.to_string())
    .and_then(|arguments: GameAttackArguments| GameAttackCommand::create_order(&arguments, Some(1)))
}

#[test]
fn reads_an_attack_order_for_the_player_unless_a_target_or_off_is_named() {
  assert_eq!(
    read("12"),
    Ok(xrf_game_state::GameAttackCommand {
      attacker: 12,
      target: Some(1),
    })
  );
  assert_eq!(read("12 7").map(|command| command.target), Ok(Some(7)));
  assert_eq!(read("12 off").map(|command| command.target), Ok(None));

  for (words, refusal) in [
    ("", "attack needs its creature: attack <creature> [target|off]"),
    ("twelve", "creature is a whole number, not 'twelve'"),
    ("12 me", "'me' is no target id: give the number find shows, or off"),
    ("12 7 off", "'off' is past what attack takes"),
  ] {
    assert_eq!(read(words), Err(String::from(refusal)), "'{words}'");
  }
  assert_eq!(
    GameAttackCommand::create_order(
      &GameAttackArguments {
        creature: 12,
        target: None,
      },
      None
    ),
    Err(String::from("No game runs, so there is no player to attack"))
  );
}
