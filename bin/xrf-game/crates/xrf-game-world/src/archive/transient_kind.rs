/// Why a part of the game's state is transient, left out of saves and digests as Unreal's `Transient` properties are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransientKind {
  /// Read from the tree or the level's files and never written in play: configs, shapes, a level's AI map. A load
  /// reads it again.
  StaticData,
  /// The physics world, which no engine digests or saves whole; it is compared through the places of what it moves and
  /// built again from them.
  Physics,
  /// Functions at the hook points, not data.
  Hooks,
  /// What one tick's phases hand later phases, cleared at each tick's start and empty between ticks.
  Channels,
}
