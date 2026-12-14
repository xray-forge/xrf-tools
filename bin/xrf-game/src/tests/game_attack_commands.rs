use crate::console::commands::game_attack_commands::GameAttackCommands;
use crate::state::game_attack_command::GameAttackCommand;

#[test]
fn reads_an_attack_order_for_the_player_unless_a_target_or_off_is_named() {
  assert_eq!(
    GameAttackCommands::read_command("12", Some(1)),
    Ok(GameAttackCommand {
      attacker: 12,
      target: Some(1),
    })
  );
  assert_eq!(
    GameAttackCommands::read_command("12 7", Some(1)).map(|command| command.target),
    Ok(Some(7))
  );
  assert_eq!(
    GameAttackCommands::read_command("12 off", Some(1)).map(|command| command.target),
    Ok(None)
  );
  assert!(GameAttackCommands::read_command("", Some(1)).is_err());
}
