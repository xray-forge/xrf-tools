use serde::Serialize;
use xray_level::LevelEnvModifier;

/// One local weather override of a level.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveLevelEnvModifier {
  /// Radius of the override in metres, at which its linear falloff ends.
  pub radius: f32,
  /// Share of the override mixed in at its centre.
  pub power: f32,
  pub far_plane: f32,
  pub fog_density: f32,
  /// Names of the values the engine mixes in. A file below version `0x0016` has no flag word, and the engine mixes in
  /// all of them (`use_flags.one()`).
  pub used_parameters: Vec<String>,
  /// Whether the file states which values to use, rather than all of them being assumed.
  pub declares_parameters: bool,
}

impl ArchiveLevelEnvModifier {
  /// Describes every override of a level, in file order.
  pub fn of_all(modifiers: &[LevelEnvModifier]) -> Vec<Self> {
    modifiers.iter().map(Self::of).collect()
  }

  /// Describes one override.
  fn of(modifier: &LevelEnvModifier) -> Self {
    Self {
      radius: modifier.radius,
      power: modifier.power,
      far_plane: modifier.far_plane,
      fog_density: modifier.fog_density,
      used_parameters: modifier
        .get_used_parameters()
        .into_iter()
        .map(ToOwned::to_owned)
        .collect(),
      declares_parameters: modifier.use_flags.is_some(),
    }
  }
}
