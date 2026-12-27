use xrf_game_serialization::StateSerialize;

/// Last leap of an attacker.
#[derive(Clone, Copy, Debug, PartialEq, Eq, StateSerialize)]
pub struct AttackJump {
  /// Tick of the request.
  pub tick: u64,
  /// Whether the leap can no longer strike: it struck its target, which it does once, or the attacker landed.
  pub is_over: bool,
}
