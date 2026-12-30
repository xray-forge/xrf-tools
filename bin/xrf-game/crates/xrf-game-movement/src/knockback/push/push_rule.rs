use xrf_game_definition::DefinitionChoice;

/// Rule of a damage type's push. The speeds that each takes are in [`HitPush`](crate::HitPush).
#[derive(Clone, Copy, Debug, DefinitionChoice, Eq, PartialEq)]
pub enum PushRule {
  /// Shoves anyone, knocks a body down from the speed its own build gives, and throws the fallen again.
  Blast,
  /// Shoves anyone and knocks anyone down.
  Blow,
  /// Shoves and knocks down creatures, never the player.
  Shot,
  /// Moves nobody.
  None,
}
