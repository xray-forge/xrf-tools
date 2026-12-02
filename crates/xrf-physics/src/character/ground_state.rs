/// Ground under a character after a move, as Jolt's `CharacterBase::EGroundState` names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroundState {
  /// Walkable ground.
  OnGround,
  /// Ground too steep to stand on; the character slides down.
  OnSteepGround,
  /// No ground; the character falls.
  InAir,
}
