/// Part of a level that the world reads and streams into its scene, and that reloads, progress and load reports refer
/// to.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum LevelPart {
  /// Sectors, streamed a few a frame.
  Sectors,
  /// Spawned objects and their models, with the hemisphere cubes that light them.
  Spawn,
  Lights,
  /// Grass; reading it again makes every view plant it again.
  Grass,
  /// Level objects that have helpers.
  Helpers,
  /// Particle systems; reading them again restarts every one.
  Particles,
  /// Assets shared by the level's weathers; reading them again keeps each viewport's clock and requested weather.
  Weather,
  /// Object motions of the moving zones, each read again when next needed.
  Motions,
  /// AI map of the debug views.
  AiMap,
}

impl LevelPart {
  /// Every part, in declaration order.
  pub const ALL: [Self; 9] = [
    Self::Sectors,
    Self::Spawn,
    Self::Lights,
    Self::Grass,
    Self::Helpers,
    Self::Particles,
    Self::Weather,
    Self::Motions,
    Self::AiMap,
  ];

  /// Parts a level's load waits for beside its textures, in the order of its report.
  pub const LOADED: [Self; 5] = [Self::Sectors, Self::Spawn, Self::Lights, Self::Particles, Self::Grass];

  /// Returns the part's name in logs and reports.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Sectors => "sectors",
      Self::Spawn => "spawn",
      Self::Lights => "lights",
      Self::Grass => "grass",
      Self::Helpers => "helpers",
      Self::Particles => "particles",
      Self::Weather => "weather",
      Self::Motions => "motions",
      Self::AiMap => "ai map",
    }
  }

  /// Returns the part's bit in a set of parts.
  pub(super) fn get_bit(self) -> u16 {
    1 << self as u16
  }
}
