use xrf_game_archive::Archived;

/// Last leap of an attacker.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Archived)]
pub struct AttackJump {
  /// Tick of the request.
  pub tick: u64,
  /// Whether the leap can no longer strike: it struck its target, which it does once, or the attacker landed.
  pub is_over: bool,
}
