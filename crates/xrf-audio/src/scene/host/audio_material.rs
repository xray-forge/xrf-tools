/// Acoustic properties of a surface in three bands (below 800 Hz, 800 Hz to 8 kHz, above 8 kHz), as in Steam Audio's
/// materials and the game's (`SGameMtl::MtlAcoustics`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AudioMaterial {
  /// Share of sound energy lost on reflection in each band, from 0 to 1.
  pub absorption: [f32; 3],
  /// Share of reflected sound that is scattered rather than mirrored, from 0 to 1.
  pub scattering: f32,
  /// Share of sound that passes through in each band, from 0 to 1.
  pub transmission: [f32; 3],
}

impl Default for AudioMaterial {
  /// Returns Steam Audio's generic material.
  fn default() -> Self {
    Self {
      absorption: [0.10, 0.20, 0.30],
      scattering: 0.05,
      transmission: [0.100, 0.050, 0.030],
    }
  }
}
