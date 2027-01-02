/// Kind of content that an application sends to a scene.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RenderContentKind {
  /// Sectors, streamed a few a frame.
  Sectors,
  /// Objects and their models.
  Objects,
  Lights,
  Particles,
  Grass,
  /// Helpers of objects.
  Helpers,
  /// AI map of the debug views.
  AiMap,
}

impl RenderContentKind {
  /// Every kind, in the order of a load's report.
  pub const ALL: [Self; 7] = [
    Self::Sectors,
    Self::Objects,
    Self::Lights,
    Self::Particles,
    Self::Grass,
    Self::Helpers,
    Self::AiMap,
  ];

  /// Returns the kind's name in logs.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Sectors => "sectors",
      Self::Objects => "objects",
      Self::Lights => "lights",
      Self::Particles => "particles",
      Self::Grass => "grass",
      Self::Helpers => "helpers",
      Self::AiMap => "ai map",
    }
  }
}
