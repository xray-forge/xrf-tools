use xrf_game_archive::Archived;

/// The last leap an attacker made.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Archived)]
pub struct AttackJump {
  /// The tick it was asked for.
  pub tick: u64,
  /// Whether it can strike no more: it struck its target, which it does once, or came down.
  pub is_over: bool,
}
