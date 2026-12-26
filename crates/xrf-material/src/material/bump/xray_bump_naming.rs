/// Names of a bump pair, as the SDK and the renderer build them.
pub struct XrayBumpNaming;

impl XrayBumpNaming {
  /// Suffix that turns a bump's name into its companion's (`uber_deffer.cpp:82`).
  pub const COMPANION_SUFFIX: &'static str = "#";

  /// Substring `texture_load` looks for before choosing a dummy (`Texture.cpp`), and suffix of the bumps the SDK
  /// generates (`NormalMapGen.cpp:831`).
  pub const BUMP_MARKER: &'static str = "_bump";

  /// Returns the name of the bump the SDK generates for `texture`.
  pub fn bump_of(texture: &str) -> String {
    format!("{texture}{}", Self::BUMP_MARKER)
  }

  /// Returns the name of the companion the engine binds with `bump`.
  pub fn companion_of(bump: &str) -> String {
    format!("{bump}{}", Self::COMPANION_SUFFIX)
  }

  /// Returns whether a name is a companion's.
  pub fn is_companion(reference: &str) -> bool {
    reference.ends_with(Self::COMPANION_SUFFIX)
  }

  /// Returns whether a name follows the SDK's convention for a generated bump.
  pub fn is_conventional_bump(reference: &str) -> bool {
    reference.ends_with(Self::BUMP_MARKER)
  }

  /// Returns whether a name has the bump marker, so the renderer substitutes a dummy when the texture is missing.
  pub fn carries_marker(reference: &str) -> bool {
    reference.contains(Self::BUMP_MARKER)
  }
}
